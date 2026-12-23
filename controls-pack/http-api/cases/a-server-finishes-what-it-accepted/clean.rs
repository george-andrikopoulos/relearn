#[allow(unused_imports)]
use {http_controls::server::{Ended, Limits, serve}, std::time::Duration, tokio_util::{sync::CancellationToken, task::TaskTracker}};
pub async fn run(on: tokio::net::TcpListener, app: axum::Router, stop: CancellationToken, tasks: TaskTracker) -> std::io::Result<Ended> {
    let limits = Limits { body_bytes: 1 << 20, request_time: Duration::from_secs(10), at_once: 200, grace: Duration::from_secs(20) };
    serve(on, app, limits, stop, tasks).await
}
fn main() {}
