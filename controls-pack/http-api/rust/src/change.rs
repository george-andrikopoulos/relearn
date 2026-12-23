//! R:a-get-changes-nothing, R:a-handler-stops-when-its-client-leaves, R:a-retried-request-acts-once
use crate::{Edge, answer::{ApiError, Reference}};
use axum::extract::{FromRef, FromRequestParts};
use http::{Method, request::Parts};
use std::future::Future;
use tokio_util::task::TaskTracker;

/// The right to change something. No GET, HEAD, OPTIONS or page of another site gets one.
pub struct Change {
    tasks: TaskTracker,
}

/// Held only by work that runs in its own task. Let every function that writes take a `&Doing`: then it can be
/// called neither behind a GET nor in a handler that is dropped when its client leaves.
pub struct Doing(());

impl Change {
    /// Runs the work in a task of its own and waits for it. If the client leaves, the wait ends and the work does not.
    pub async fn run<T, F>(self, work: impl FnOnce(Doing) -> F) -> Result<T, ApiError>
    where
        T: Send + 'static,
        F: Future<Output = Result<T, ApiError>> + Send + 'static,
    {
        self.tasks.spawn(work(Doing(()))).await.map_err(|e| ApiError::Internal(Reference::log(&e)))?
    }
}

impl<S: Send + Sync> FromRequestParts<S> for Change
where
    Edge: FromRef<S>,
{
    type Rejection = ApiError;
    async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<Self, ApiError> {
        if parts.method.is_safe() || parts.method == Method::CONNECT {
            return Err(ApiError::ReadOnlyMethod);
        }
        let edge = Edge::from_ref(state);
        if edge.origins.admits(&parts.headers) { Ok(Self { tasks: edge.tasks }) } else { Err(ApiError::Foreign) }
    }
}

/// The name that the client gave to one intention. Let what charges, orders or sends take it, and store it under a
/// unique constraint in the same transaction as the effect.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct AttemptKey(String);
impl AttemptKey {
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}
impl<S: Send + Sync> FromRequestParts<S> for AttemptKey {
    type Rejection = ApiError;
    async fn from_request_parts(parts: &mut Parts, _: &S) -> Result<Self, ApiError> {
        let key = parts.headers.get("idempotency-key").and_then(|v| v.to_str().ok()).unwrap_or_default();
        if (16..=128).contains(&key.len()) { Ok(Self(key.to_owned())) } else { Err(ApiError::KeyMissing) }
    }
}
