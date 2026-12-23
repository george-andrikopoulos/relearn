//! R:a-request-is-parsed-before-the-handler
#![allow(clippy::disallowed_types, reason = "the one place that reads a body as JSON")]
use crate::answer::ApiError;
use axum::{body::Bytes, extract::{FromRequest, Request}};
use http::header;
use serde::de::DeserializeOwned;

/// A JSON body in the shape of `T`, with every field known. Unlike `deny_unknown_fields` it cannot be left out,
/// and it looks inside nested values too.
#[derive(Debug)]
pub struct Strict<T>(pub T);

impl<S: Send + Sync, T: DeserializeOwned + NotRaw> FromRequest<S> for Strict<T> {
    type Rejection = ApiError;
    async fn from_request(request: Request, state: &S) -> Result<Self, ApiError> {
        let kind = request.headers().get(header::CONTENT_TYPE).and_then(|v| v.to_str().ok()).unwrap_or_default();
        if !kind.split(';').next().is_some_and(|k| k.trim().eq_ignore_ascii_case("application/json")) {
            return Err(ApiError::NotJson);
        }
        let body = Bytes::from_request(request, state).await.map_err(|_| ApiError::TooLarge)?;
        parse(&body).map(Self)
    }
}

pub fn parse<T: DeserializeOwned>(body: &[u8]) -> Result<T, ApiError> {
    let mut unknown = None;
    let mut read = serde_json::Deserializer::from_slice(body);
    let value = serde_ignored::deserialize(&mut read, |path| { unknown.get_or_insert_with(|| path.to_string()); })
        .map_err(|e| ApiError::Shape { problem: e.to_string() })?;
    read.end().map_err(|e| ApiError::Shape { problem: e.to_string() })?;
    match unknown {
        Some(field) => Err(ApiError::Shape { problem: format!("unknown field {field}") }),
        None => Ok(value),
    }
}

/// Implement it for each request type. `serde_json::Value`, `String` and maps have no such line, so they do not fit.
pub trait NotRaw {}
