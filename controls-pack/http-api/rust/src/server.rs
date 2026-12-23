//! R:every-request-has-a-limit, R:a-server-finishes-what-it-accepted
#![allow(clippy::disallowed_methods, reason = "the one call of axum::serve")]
use crate::answer::ApiError;
use axum::{Router, error_handling::HandleErrorLayer, response::IntoResponse};
use http::StatusCode;
use std::{future::IntoFuture, net::SocketAddr, time::Duration};
use tokio::net::TcpListener;
use tokio_util::{sync::CancellationToken, task::TaskTracker};
use tower::{ServiceBuilder, limit::GlobalConcurrencyLimitLayer};
use tower_http::{catch_panic::CatchPanicLayer, limit::RequestBodyLimitLayer, timeout::TimeoutLayer};

/// No `Default`: each number is a decision about this service.
#[derive(Debug, Clone, Copy)]
pub struct Limits {
    pub body_bytes: usize,
    pub request_time: Duration,
    pub at_once: usize,
    /// How long the requests in progress have after the stop signal.
    pub grace: Duration,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Ended {
    /// Every request and every task was finished.
    Finished,
    /// Something was still open when the grace was over.
    CutOff,
}

pub fn limited(app: Router, limits: Limits) -> Router {
    app.layer(
        ServiceBuilder::new()
            .layer(HandleErrorLayer::new(|_| async { ApiError::Busy { retry_after: 1 } }))
            .load_shed()
            .layer(GlobalConcurrencyLimitLayer::new(limits.at_once)),
    )
    .layer(TimeoutLayer::with_status_code(StatusCode::SERVICE_UNAVAILABLE, limits.request_time))
    .layer(RequestBodyLimitLayer::new(limits.body_bytes))
    .layer(CatchPanicLayer::custom(|_| ApiError::Internal(crate::answer::Reference::new()).into_response()))
}

/// The only way to serve: `axum::serve` is banned in clippy.toml. Give streams a child of `stop` as well.
pub async fn serve(listener: TcpListener, app: Router, limits: Limits, stop: CancellationToken, tasks: TaskTracker) -> std::io::Result<Ended> {
    let make = limited(app, limits).into_make_service_with_connect_info::<SocketAddr>();
    let run = axum::serve(listener, make).with_graceful_shutdown(stop.child_token().cancelled_owned());
    let all = async {
        run.into_future().await?;
        tasks.close();
        tasks.wait().await;
        Ok(Ended::Finished)
    };
    tokio::select! {
        ended = all => ended,
        () = async { stop.cancelled().await; tokio::time::sleep(limits.grace).await } => Ok(Ended::CutOff),
    }
}
