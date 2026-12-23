//! fails: outside the span
use tracing::Instrument as _;
#[tokio::test]
async fn a_task_keeps_the_span() {
    let _on = tracing::subscriber::set_default(tracing_subscriber::fmt().with_writer(std::io::sink).finish());
    let span = tracing::info_span!("request");
    let id = span.id();
    let seen = async { tokio::spawn(async { tracing::Span::current().id() }).await.unwrap() }.instrument(span).await;
    assert_eq!(seen, id, "outside the span");
}
