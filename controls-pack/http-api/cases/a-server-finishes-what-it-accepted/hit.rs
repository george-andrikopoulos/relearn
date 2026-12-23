// expect: clippy::disallowed_methods
#[allow(unused_imports)]
use {http_controls::server::{Ended, Limits, serve}, std::time::Duration, tokio_util::{sync::CancellationToken, task::TaskTracker}};
pub async fn run(on: tokio::net::TcpListener, app: axum::Router) -> std::io::Result<()> {
    axum::serve(on, app).await
}
fn main() {}
