use std::net::SocketAddr;

use axum::{
    Extension, Json,
    extract::{ConnectInfo, State, rejection::JsonRejection},
};
use axum_extra::extract::{
    CookieJar,
    cookie::{Cookie, SameSite},
};
use serde::{Deserialize, Serialize};

use crate::{
    domain::device::Device,
    http::{AppState, error::ApiError, security::SESSION_COOKIE},
};

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
pub struct LoginRequest {
    pin: String,
    device_name: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
pub struct Limits {
    max_file_size_bytes: u64,
    /// `null`: files do not expire.
    retention_days: Option<u32>,
}

#[derive(Serialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
pub struct SessionInfo {
    device: Device,
    limits: Limits,
}

impl SessionInfo {
    fn new(device: Device, state: &AppState) -> Self {
        let policy = state.files.policy();
        let limits = Limits {
            max_file_size_bytes: policy.max_file_size_bytes,
            retention_days: policy.retention_days,
        };
        Self { device, limits }
    }
}

pub async fn login(
    State(state): State<AppState>,
    ConnectInfo(peer): ConnectInfo<SocketAddr>,
    cookies: CookieJar,
    payload: Result<Json<LoginRequest>, JsonRejection>,
) -> Result<(CookieJar, Json<SessionInfo>), ApiError> {
    let Json(request) = payload?;
    let (token, device) = state.auth.login(&request.pin, &request.device_name, peer.ip())?;
    tracing::info!(device = ?device.name, ip = %peer.ip(), "Device authorized");
    // No `Secure`: the application is served over HTTP (docs/adr/0004-security-model.md).
    let cookie = Cookie::build((SESSION_COOKIE, token))
        .path("/")
        .http_only(true)
        .same_site(SameSite::Strict);
    Ok((cookies.add(cookie), Json(SessionInfo::new(device, &state))))
}

pub async fn current(
    State(state): State<AppState>,
    Extension(device): Extension<Device>,
) -> Json<SessionInfo> {
    Json(SessionInfo::new(device, &state))
}
