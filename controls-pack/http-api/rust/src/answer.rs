//! R:an-answer-is-not-the-database-row, R:a-list-comes-in-pages, R:a-status-says-who-must-act,
//! R:an-error-answer-hides-the-cause, R:a-shared-cache-keys-on-all-that-shaped-the-answer
use axum::response::{IntoResponse, Response};
use http::{HeaderName, HeaderValue, StatusCode, header};
use serde::{Deserialize, Serialize};

/// A type made to be sent. A row, a domain type, a `Vec` and a `serde_json::Value` have no such line.
pub trait View: Serialize {}

enum Cache {
    Personal,
    Shared { seconds: u32, vary: Vec<HeaderName> },
}

/// The only JSON answer: `axum::Json` is banned in clippy.toml. It is personal unless you say what shaped it.
pub struct Answer<T> {
    status: StatusCode,
    cache: Cache,
    body: T,
}

impl<T: View> Answer<T> {
    #[must_use]
    pub fn personal(body: T) -> Self {
        Self { status: StatusCode::OK, cache: Cache::Personal, body }
    }
    /// The same for everybody. Name each request header that you read to build it.
    #[must_use]
    pub fn shared(body: T, seconds: u32, read: &[HeaderName]) -> Self {
        Self { status: StatusCode::OK, cache: Cache::Shared { seconds, vary: read.to_vec() }, body }
    }
    #[must_use]
    pub fn created(mut self) -> Self {
        self.status = StatusCode::CREATED;
        self
    }
}

impl<T: View> IntoResponse for Answer<T> {
    fn into_response(self) -> Response {
        let Ok(body) = serde_json::to_vec(&self.body) else { return ApiError::Internal(Reference::new()).into_response() };
        let mut out = (self.status, [(header::CONTENT_TYPE, "application/json")], body).into_response();
        let control = match &self.cache {
            Cache::Personal => "private, no-store".to_owned(),
            Cache::Shared { seconds, .. } => format!("public, max-age={seconds}"),
        };
        out.headers_mut().insert(header::CACHE_CONTROL, HeaderValue::from_str(&control).expect("ASCII"));
        if let Cache::Shared { vary, .. } = self.cache {
            for name in vary {
                out.headers_mut().append(header::VARY, name.into());
            }
        }
        out
    }
}

/// `?limit=`, which cannot hold more than MAX.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(try_from = "u32")]
pub struct PageSize(u32);
impl PageSize {
    pub const MAX: u32 = 100;
    #[must_use]
    pub fn get(self) -> u32 {
        self.0
    }
}
impl TryFrom<u32> for PageSize {
    type Error = String;
    fn try_from(n: u32) -> Result<Self, String> {
        if (1..=Self::MAX).contains(&n) { Ok(Self(n)) } else { Err(format!("limit is from 1 to {}", Self::MAX)) }
    }
}
impl Default for PageSize {
    fn default() -> Self {
        Self(50)
    }
}

/// The only list that can be sent. `next` is absent at the end.
#[derive(Debug, Serialize)]
pub struct Page<T> {
    items: Vec<T>,
    #[serde(skip_serializing_if = "Option::is_none")]
    next: Option<String>,
}
impl<T: View> View for Page<T> {}

#[derive(Debug, thiserror::Error)]
#[error("a page of {got} was asked for {limit}")]
pub struct TooMany {
    got: usize,
    limit: u32,
}
impl<T: View> Page<T> {
    /// Read `size + 1` rows: the one too many says that there is more. `cursor` makes the opaque key of a row.
    pub fn new(size: PageSize, mut rows: Vec<T>, cursor: impl Fn(&T) -> String) -> Result<Self, TooMany> {
        let limit = size.0 as usize;
        if rows.len() > limit + 1 {
            return Err(TooMany { got: rows.len(), limit: size.0 });
        }
        let more = rows.len() > limit;
        rows.truncate(limit);
        let next = if more { rows.last().map(cursor) } else { None };
        Ok(Self { items: rows, next })
    }
}

/// Finds the cause in the log. The client gets this and nothing of the cause.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Reference(u64);
impl Reference {
    #[must_use]
    #[allow(clippy::new_without_default, reason = "each one is another")]
    pub fn new() -> Self {
        use std::hash::{BuildHasher, RandomState};
        Self(RandomState::new().hash_one(std::time::SystemTime::now()))
    }
    /// Logs the cause under a new reference.
    pub fn log(cause: &(dyn std::error::Error + 'static)) -> Self {
        let r = Self::new();
        eprintln!("error {:016x}: {cause}", r.0);
        r
    }
}

/// Every error the service can answer. `parts` matches them all with no `_`, so a new one has to choose its status.
/// `Internal` has no room for the text of a library.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ApiError {
    NotJson,
    TooLarge,
    Shape { problem: String },
    NotSignedIn,
    Foreign,
    ReadOnlyMethod,
    NotFound,
    Conflict { code: &'static str },
    KeyReused,
    KeyMissing,
    Busy { retry_after: u16 },
    Internal(Reference),
}

impl ApiError {
    #[must_use]
    pub fn parts(&self) -> (StatusCode, &'static str) {
        match self {
            Self::NotJson => (StatusCode::UNSUPPORTED_MEDIA_TYPE, "not_json"),
            Self::TooLarge => (StatusCode::PAYLOAD_TOO_LARGE, "too_large"),
            Self::Shape { .. } => (StatusCode::UNPROCESSABLE_ENTITY, "shape"),
            Self::NotSignedIn => (StatusCode::UNAUTHORIZED, "not_signed_in"),
            Self::Foreign => (StatusCode::FORBIDDEN, "foreign_origin"),
            Self::ReadOnlyMethod => (StatusCode::METHOD_NOT_ALLOWED, "read_only_method"),
            Self::NotFound => (StatusCode::NOT_FOUND, "not_found"),
            Self::Conflict { code } => (StatusCode::CONFLICT, code),
            Self::KeyReused => (StatusCode::UNPROCESSABLE_ENTITY, "key_reused"),
            Self::KeyMissing => (StatusCode::BAD_REQUEST, "idempotency_key_missing"),
            Self::Busy { .. } => (StatusCode::SERVICE_UNAVAILABLE, "busy"),
            Self::Internal(_) => (StatusCode::INTERNAL_SERVER_ERROR, "internal"),
        }
    }
}

#[derive(Serialize)]
struct Problem<'a> {
    status: u16,
    code: &'a str,
    #[serde(skip_serializing_if = "Option::is_none")]
    detail: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    reference: Option<String>,
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let (status, code) = self.parts();
        let detail = if let Self::Shape { problem } = &self { Some(problem.as_str()) } else { None };
        let reference = if let Self::Internal(r) = self { Some(format!("{:016x}", r.0)) } else { None };
        let body = serde_json::to_vec(&Problem { status: status.as_u16(), code, detail, reference }).unwrap_or_default();
        let mut out = (status, [(header::CONTENT_TYPE, "application/problem+json"), (header::CACHE_CONTROL, "no-store")], body).into_response();
        if let Self::Busy { retry_after } = self {
            out.headers_mut().insert(header::RETRY_AFTER, retry_after.into());
        }
        out
    }
}
