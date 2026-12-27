use std::net::{IpAddr, SocketAddr};

use axum::{
    extract::{ConnectInfo, Request, State},
    http::{
        HeaderMap, HeaderValue, Method, Uri,
        header::{CONTENT_SECURITY_POLICY, HOST, ORIGIN, REFERRER_POLICY, X_CONTENT_TYPE_OPTIONS},
        uri::Authority,
    },
    middleware::Next,
    response::Response,
};
use axum_extra::extract::CookieJar;

use super::{AppState, error::ApiError};
use crate::{error::AppError, net::is_local_network};

pub const SESSION_COOKIE: &str = "lft_session";

const LOCALHOST: &str = "localhost";
const CSP: &str = "default-src 'self'; img-src 'self' data:; object-src 'none'; \
                   base-uri 'none'; form-action 'self'; frame-ancestors 'none'";

/// Requires a valid session and makes the `Device` available to the handler.
pub async fn require_session(
    State(state): State<AppState>,
    cookies: CookieJar,
    mut request: Request,
    next: Next,
) -> Result<Response, ApiError> {
    let token = cookies.get(SESSION_COOKIE).ok_or(AppError::Unauthorized)?;
    let device = state.auth.authenticate(token.value())?;
    request.extensions_mut().insert(device);
    Ok(next.run(request).await)
}

/// Rejects requests from outside the local network or triggered by another website.
pub async fn guard_request(
    ConnectInfo(peer): ConnectInfo<SocketAddr>,
    request: Request,
    next: Next,
) -> Result<Response, ApiError> {
    if is_local_network(peer.ip()) && is_trusted_origin(request.method(), request.headers()) {
        Ok(next.run(request).await)
    } else {
        tracing::warn!(%peer, "rejected request from a forbidden origin");
        Err(AppError::ForbiddenOrigin.into())
    }
}

pub async fn add_response_headers(request: Request, next: Next) -> Response {
    let mut response = next.run(request).await;
    let headers = response.headers_mut();
    headers.insert(CONTENT_SECURITY_POLICY, HeaderValue::from_static(CSP));
    headers.insert(X_CONTENT_TYPE_OPTIONS, HeaderValue::from_static("nosniff"));
    headers.insert(REFERRER_POLICY, HeaderValue::from_static("no-referrer"));
    response
}

fn is_trusted_origin(method: &Method, headers: &HeaderMap) -> bool {
    let Some(host) = header_text(headers, HOST.as_str()).and_then(|host| host.parse::<Authority>().ok())
    else {
        return false;
    };
    if !is_direct_host(&host) {
        return false;
    }
    if method.is_safe() {
        return true;
    }
    // Browsers always send Origin on mutations; other clients do not carry
    // someone else's cookies, so its absence does not allow a CSRF.
    match headers.get(ORIGIN) {
        None => true,
        Some(origin) => origin
            .to_str()
            .ok()
            .and_then(|origin| origin.parse::<Uri>().ok())
            .is_some_and(|origin| origin.authority() == Some(&host)),
    }
}

/// An external domain that resolves to this IP (DNS rebinding) is not an IP literal.
fn is_direct_host(host: &Authority) -> bool {
    let name = host.host().trim_start_matches('[').trim_end_matches(']');
    name.eq_ignore_ascii_case(LOCALHOST) || name.parse::<IpAddr>().is_ok()
}

fn header_text<'a>(headers: &'a HeaderMap, name: &str) -> Option<&'a str> {
    headers.get(name)?.to_str().ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn is_trusted(method: Method, host: &str, origin: Option<&str>) -> bool {
        let mut headers = HeaderMap::new();
        headers.insert(HOST, host.parse().unwrap());
        if let Some(origin) = origin {
            headers.insert(ORIGIN, origin.parse().unwrap());
        }
        is_trusted_origin(&method, &headers)
    }

    #[test]
    fn accepts_only_direct_hosts() {
        for host in ["192.168.1.5:8787", "localhost:8787", "[::1]:8787"] {
            assert!(is_trusted(Method::GET, host, None), "{host}");
        }
        for host in ["evil.example:8787", "192.168.1.5.evil.example"] {
            assert!(!is_trusted(Method::GET, host, None), "{host}");
        }
    }

    #[test]
    fn requires_same_origin_for_mutations() {
        let host = "192.168.1.5:8787";
        assert!(is_trusted(Method::POST, host, Some("http://192.168.1.5:8787")));
        assert!(is_trusted(Method::POST, host, None));
        for origin in ["http://evil.example", "http://192.168.1.5:3000", "null"] {
            assert!(!is_trusted(Method::POST, host, Some(origin)), "{origin}");
        }
    }
}
