//! Tests against a real server: they cover headers, streaming and disconnections.

#![allow(clippy::unwrap_used)]

use std::{fs, net::SocketAddr, time::Duration};

use futures_util::{StreamExt, stream};
use local_transfer_server::{
    http::{AppState, router},
    services::{files::FilePolicy, storage::Storage},
};
use reqwest::{Client, Response, StatusCode, header};
use serde_json::{Value, json};
use tempfile::TempDir;
use tokio::{
    net::TcpListener,
    time::{sleep, timeout},
};
use uuid::Uuid;

const PIN: &str = "123456";
const MAX_FILE_SIZE: u64 = 4 * 1024 * 1024;
const PAUSE_BEFORE_DISCONNECT: Duration = Duration::from_millis(200);
const WAIT_LIMIT: Duration = Duration::from_secs(5);

struct TestServer {
    base_url: String,
    directory: TempDir,
    client: Client,
}

impl TestServer {
    async fn start() -> Self {
        Self::start_in(TempDir::new().unwrap()).await
    }

    async fn start_in(directory: TempDir) -> Self {
        let storage = Storage::open(directory.path().to_owned()).unwrap();
        let policy = FilePolicy {
            max_file_size_bytes: MAX_FILE_SIZE,
            retention_days: Some(7),
        };
        let state = AppState::new(PIN.to_owned(), storage, policy);
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let base_url = format!("http://{}", listener.local_addr().unwrap());
        let service = router(state).into_make_service_with_connect_info::<SocketAddr>();
        tokio::spawn(async move { axum::serve(listener, service).await });
        let client = Client::builder().cookie_store(true).build().unwrap();
        Self {
            base_url,
            directory,
            client,
        }
    }

    async fn start_authorized() -> Self {
        let server = Self::start().await;
        assert_eq!(server.login(PIN).await.status(), StatusCode::OK);
        server
    }

    fn url(&self, path: &str) -> String {
        format!("{}{path}", self.base_url)
    }

    async fn login(&self, pin: &str) -> Response {
        let body = json!({ "pin": pin, "deviceName": "Pixel" });
        self.client
            .post(self.url("/api/session"))
            .json(&body)
            .send()
            .await
            .unwrap()
    }

    fn upload(&self, name: &str) -> reqwest::RequestBuilder {
        self.client.post(self.url("/api/files")).query(&[
            ("transferId", Uuid::new_v4().to_string().as_str()),
            ("name", name),
        ])
    }

    async fn upload_ok(&self, name: &str, content: Vec<u8>) -> Value {
        let response = self.upload(name).body(content).send().await.unwrap();
        assert_eq!(response.status(), StatusCode::CREATED);
        response.json().await.unwrap()
    }

    async fn download(&self, file: &Value) -> Response {
        let id = file["id"].as_str().unwrap();
        self.client
            .get(self.url(&format!("/api/files/{id}/content")))
            .send()
            .await
            .unwrap()
    }

    async fn snapshot(&self) -> Value {
        let response = self.client.get(self.url("/api/events")).send().await.unwrap();
        let first = response.bytes_stream().next().await.unwrap().unwrap();
        parse_event(std::str::from_utf8(&first).unwrap())
    }

    fn published_files(&self) -> Vec<String> {
        fs::read_dir(self.directory.path())
            .unwrap()
            .map(|entry| entry.unwrap().file_name().into_string().unwrap())
            .filter(|name| !name.starts_with('.'))
            .collect()
    }

    fn partial_count(&self) -> usize {
        fs::read_dir(self.directory.path().join(".partial"))
            .unwrap()
            .count()
    }
}

fn parse_event(text: &str) -> Value {
    serde_json::from_str(text.trim().strip_prefix("data: ").unwrap()).unwrap()
}

async fn error_code(response: Response) -> String {
    response.json::<Value>().await.unwrap()["code"]
        .as_str()
        .unwrap()
        .to_owned()
}

#[tokio::test]
async fn protects_every_operation_with_a_session() {
    let server = TestServer::start().await;
    for path in [
        "/api/session",
        "/api/events",
        "/api/files/00000000-0000-0000-0000-000000000000/content",
    ] {
        let response = server.client.get(server.url(path)).send().await.unwrap();
        assert_eq!(response.status(), StatusCode::UNAUTHORIZED, "{path}");
    }
    let delete = server
        .client
        .delete(server.url("/api/files/00000000-0000-0000-0000-000000000000"));
    assert_eq!(delete.send().await.unwrap().status(), StatusCode::UNAUTHORIZED);
    let upload = server.upload("a.txt").body("x").send().await.unwrap();
    assert_eq!(upload.status(), StatusCode::UNAUTHORIZED);
    assert!(server.published_files().is_empty());
}

#[tokio::test]
async fn rejects_wrong_pins_and_then_locks_out() {
    let server = TestServer::start().await;
    for _ in 0..5 {
        assert_eq!(error_code(server.login("000000").await).await, "invalidPin");
    }
    assert_eq!(server.login(PIN).await.status(), StatusCode::TOO_MANY_REQUESTS);
}

#[tokio::test]
async fn session_cookie_is_not_exposed_to_scripts_or_other_sites() {
    let server = TestServer::start().await;
    let response = server.login(PIN).await;
    let cookie = response.headers()[header::SET_COOKIE].to_str().unwrap();
    assert!(
        cookie.contains("HttpOnly") && cookie.contains("SameSite=Strict"),
        "{cookie}"
    );
}

#[tokio::test]
async fn rejects_foreign_hosts_and_origins() {
    let server = TestServer::start_authorized().await;
    let rebinding = server
        .client
        .get(server.url("/"))
        .header(header::HOST, "evil.example");
    assert_eq!(rebinding.send().await.unwrap().status(), StatusCode::FORBIDDEN);

    let forged = server
        .upload("a.txt")
        .header(header::ORIGIN, "http://127.0.0.1:1")
        .body("x");
    assert_eq!(forged.send().await.unwrap().status(), StatusCode::FORBIDDEN);
}

#[tokio::test]
async fn transfers_a_file_intact() {
    let server = TestServer::start_authorized().await;
    let content: Vec<u8> = (0..3_000_000_u32).map(|index| (index % 251) as u8).collect();
    let file = server.upload_ok("café video.mp4", content.clone()).await;

    let response = server.download(&file).await;
    let headers = response.headers().clone();
    assert_eq!(
        headers[header::CONTENT_LENGTH],
        content.len().to_string().as_str()
    );
    assert_eq!(headers[header::CONTENT_TYPE], "video/mp4");
    assert_eq!(
        headers[header::CONTENT_DISPOSITION],
        "attachment; filename*=UTF-8''caf%C3%A9%20video.mp4"
    );
    assert_eq!(headers[header::X_CONTENT_TYPE_OPTIONS], "nosniff");
    assert_eq!(response.bytes().await.unwrap(), content);

    let snapshot = server.snapshot().await;
    assert_eq!(snapshot["files"][0]["sender"]["name"], "Pixel");
    for (index, direction) in ["upload", "download"].into_iter().enumerate() {
        let transfer = &snapshot["transfers"][index];
        assert_eq!(transfer["direction"], direction);
        assert_eq!(transfer["status"]["state"], "completed");
        assert_eq!(transfer["transferredBytes"], content.len());
    }
}

#[tokio::test]
async fn handles_empty_files() {
    let server = TestServer::start_authorized().await;
    let file = server.upload_ok("empty.txt", Vec::new()).await;
    let response = server.download(&file).await;
    assert_eq!(response.status(), StatusCode::OK);
    assert!(response.bytes().await.unwrap().is_empty());
    assert_eq!(
        server.snapshot().await["transfers"][1]["status"]["state"],
        "completed"
    );
}

#[tokio::test]
async fn confines_hostile_names_and_never_overwrites() {
    let server = TestServer::start_authorized().await;
    let first = server.upload_ok("../../escape.txt", b"1".to_vec()).await;
    let second = server.upload_ok("escape.txt", b"2".to_vec()).await;
    assert_eq!(first["name"], "escape.txt");
    assert_eq!(second["name"], "escape (1).txt");
    assert_eq!(server.download(&first).await.bytes().await.unwrap(), "1");
    assert_eq!(server.published_files().len(), 2);
}

#[tokio::test]
async fn rejects_invalid_uploads() {
    let server = TestServer::start_authorized().await;
    let oversized = server
        .upload("a.bin")
        .header(header::CONTENT_LENGTH, MAX_FILE_SIZE + 1);
    let oversized = oversized.body(vec![0; MAX_FILE_SIZE as usize + 1]).send().await;
    // The server may close the connection before the client finishes sending.
    if let Ok(response) = oversized {
        assert_eq!(response.status(), StatusCode::PAYLOAD_TOO_LARGE);
    }

    let chunks = stream::iter([Ok::<_, std::io::Error>("x")]);
    let unsized_body = server.upload("a.bin").body(reqwest::Body::wrap_stream(chunks));
    assert_eq!(
        error_code(unsized_body.send().await.unwrap()).await,
        "lengthRequired"
    );

    let no_params = server
        .client
        .post(server.url("/api/files"))
        .body("x")
        .send()
        .await
        .unwrap();
    assert_eq!(error_code(no_params).await, "invalidRequest");
    assert!(server.published_files().is_empty());
}

#[tokio::test]
async fn cleans_up_and_reports_interrupted_uploads() {
    let server = TestServer::start_authorized().await;
    let mut events = server
        .client
        .get(server.url("/api/events"))
        .send()
        .await
        .unwrap()
        .bytes_stream();

    // The pause guarantees that the server receives the beginning before the cut.
    let chunks = stream::iter([Ok("partial data")]).chain(stream::once(async {
        sleep(PAUSE_BEFORE_DISCONNECT).await;
        Err(std::io::Error::other("connection lost"))
    }));
    let upload = server
        .upload("cut.bin")
        .header(header::CONTENT_LENGTH, 1000)
        .body(reqwest::Body::wrap_stream(chunks));
    assert!(upload.send().await.is_err());

    let failure = timeout(WAIT_LIMIT, async {
        let mut received = String::new();
        while let Some(chunk) = events.next().await {
            received.push_str(std::str::from_utf8(&chunk.unwrap()).unwrap());
            if received.contains(r#""state":"failed""#) {
                return received;
            }
        }
        received
    })
    .await
    .unwrap();
    assert!(failure.contains(r#""reason":"interrupted""#), "{failure}");
    assert_eq!(server.partial_count(), 0);
    assert!(server.published_files().is_empty());
}

#[tokio::test]
async fn reports_files_removed_from_disk() {
    let server = TestServer::start_authorized().await;
    let file = server.upload_ok("removed.txt", b"x".to_vec()).await;
    fs::remove_file(server.directory.path().join("removed.txt")).unwrap();
    assert_eq!(server.download(&file).await.status(), StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn unknown_api_routes_return_json_errors() {
    let server = TestServer::start().await;
    let response = server
        .client
        .get(server.url("/api/unknown"))
        .send()
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::NOT_FOUND);
    assert_eq!(error_code(response).await, "notFound");
}

#[tokio::test]
async fn deletes_a_file_for_everyone() {
    let server = TestServer::start_authorized().await;
    let doomed = server.upload_ok("doomed.txt", b"1".to_vec()).await;
    server.upload_ok("kept.txt", b"2".to_vec()).await;
    let url = server.url(&format!("/api/files/{}", doomed["id"].as_str().unwrap()));

    let forged = server
        .client
        .delete(&url)
        .header(header::ORIGIN, "http://evil.example");
    assert_eq!(forged.send().await.unwrap().status(), StatusCode::FORBIDDEN);
    assert_eq!(
        server.client.delete(&url).send().await.unwrap().status(),
        StatusCode::NO_CONTENT
    );

    assert_eq!(server.published_files(), ["kept.txt"]);
    let files = server.snapshot().await["files"].clone();
    assert_eq!(files.as_array().unwrap().len(), 1);
    assert_eq!(files[0]["name"], "kept.txt");
    assert_eq!(
        server.client.delete(&url).send().await.unwrap().status(),
        StatusCode::NOT_FOUND
    );
}

#[tokio::test]
async fn keeps_sharing_received_files_after_a_restart() {
    let server = TestServer::start_authorized().await;
    server.upload_ok("persistent.txt", b"hello".to_vec()).await;
    fs::write(server.directory.path().join("personal.txt"), "private").unwrap();

    let restarted = TestServer::start_in(server.directory).await;
    restarted.login(PIN).await;
    let files = restarted.snapshot().await["files"].clone();
    assert_eq!(files.as_array().unwrap().len(), 1);
    assert_eq!(files[0]["sender"]["name"], "Pixel");
    assert_eq!(
        restarted.download(&files[0]).await.bytes().await.unwrap(),
        "hello"
    );
}

#[tokio::test]
async fn lists_devices_while_they_are_connected() {
    let server = TestServer::start_authorized().await;
    let tablet = Client::builder().cookie_store(true).build().unwrap();
    let login = json!({ "pin": PIN, "deviceName": "Tablet" });
    tablet
        .post(server.url("/api/session"))
        .json(&login)
        .send()
        .await
        .unwrap();

    let mut events = server
        .client
        .get(server.url("/api/events"))
        .send()
        .await
        .unwrap()
        .bytes_stream();
    let tablet_events = tablet.get(server.url("/api/events")).send().await.unwrap();
    wait_for_devices(&mut events, &["Pixel", "Tablet"]).await;
    drop(tablet_events);
    wait_for_devices(&mut events, &["Pixel"]).await;
}

async fn wait_for_devices<S>(events: &mut S, expected: &[&str])
where
    S: futures_util::Stream<Item = reqwest::Result<bytes::Bytes>> + Unpin,
{
    let expected: Vec<Value> = expected.iter().map(|name| json!(name)).collect();
    let search = async {
        while let Some(chunk) = events.next().await {
            let chunk = chunk.unwrap();
            for message in std::str::from_utf8(&chunk).unwrap().split_terminator("\n\n") {
                let event = parse_event(message);
                let devices = event["devices"].as_array().cloned().unwrap_or_default();
                if event["type"] == "devicesChanged"
                    && devices
                        .iter()
                        .map(|device| device["name"].clone())
                        .eq(expected.iter().cloned())
                {
                    return;
                }
            }
        }
        panic!("the stream ended");
    };
    timeout(WAIT_LIMIT, search).await.unwrap();
}
