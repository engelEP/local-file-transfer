use axum::{
    Extension, Json,
    body::{Body, HttpBody},
    extract::{
        Path, Query, State,
        rejection::{PathRejection, QueryRejection},
    },
    http::{
        StatusCode,
        header::{CACHE_CONTROL, CONTENT_DISPOSITION, CONTENT_LENGTH, CONTENT_TYPE},
    },
    response::IntoResponse,
};
use percent_encoding::{AsciiSet, NON_ALPHANUMERIC, utf8_percent_encode};
use serde::Deserialize;
use uuid::Uuid;

use crate::{
    domain::{device::Device, file_name::SafeFileName, shared_file::SharedFile},
    error::AppError,
    http::{AppState, error::ApiError},
    services::files::UploadRequest,
};

/// Characters that RFC 5987 allows unencoded in `filename*`.
const HEADER_VALUE_ENCODING: &AsciiSet = &NON_ALPHANUMERIC
    .remove(b'-')
    .remove(b'.')
    .remove(b'_')
    .remove(b'~');
const NO_STORE: &str = "no-store";

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UploadParams {
    transfer_id: Uuid,
    name: String,
}

pub async fn upload(
    State(state): State<AppState>,
    Extension(sender): Extension<Device>,
    params: Result<Query<UploadParams>, QueryRejection>,
    body: Body,
) -> Result<(StatusCode, Json<SharedFile>), ApiError> {
    let Query(params) = params?;
    // Comes from Content-Length; it is unknown with `chunked` encoding.
    let request = UploadRequest {
        transfer_id: params.transfer_id,
        file_name: SafeFileName::sanitize(&params.name),
        size_bytes: body.size_hint().exact().ok_or(AppError::LengthRequired)?,
        sender,
    };
    let file = state.files.upload(request, body.into_data_stream()).await?;
    Ok((StatusCode::CREATED, Json(file)))
}

pub async fn remove(
    State(state): State<AppState>,
    id: Result<Path<Uuid>, PathRejection>,
) -> Result<StatusCode, ApiError> {
    let Path(id) = id?;
    state.files.delete(id).await?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn download(
    State(state): State<AppState>,
    Extension(recipient): Extension<Device>,
    id: Result<Path<Uuid>, PathRejection>,
) -> Result<impl IntoResponse, ApiError> {
    let Path(id) = id?;
    let download = state.files.download(id, recipient).await?;
    let content_type = mime_guess::from_path(&download.name).first_or_octet_stream();
    let headers = [
        (CONTENT_TYPE, content_type.to_string()),
        (CONTENT_LENGTH, download.size_bytes.to_string()),
        (CONTENT_DISPOSITION, attachment(&download.name)),
        (CACHE_CONTROL, NO_STORE.to_owned()),
    ];
    Ok((headers, Body::from_stream(download.content)))
}

fn attachment(name: &str) -> String {
    format!(
        "attachment; filename*=UTF-8''{}",
        utf8_percent_encode(name, HEADER_VALUE_ENCODING)
    )
}
