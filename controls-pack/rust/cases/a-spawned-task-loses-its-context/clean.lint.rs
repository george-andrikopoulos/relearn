use tracing::Instrument as _;
pub async fn enter() {
    tokio::task::yield_now().instrument(tracing::info_span!("a")).await;
}
