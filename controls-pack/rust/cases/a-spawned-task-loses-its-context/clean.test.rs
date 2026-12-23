use held::{locked::Locked, tasks::Tasks};
use std::{convert::Infallible, num::NonZeroUsize, sync::Arc, time::Duration};
use tracing::Instrument as _;
#[tokio::test]
async fn a_task_keeps_the_span() {
    let _on = tracing::subscriber::set_default(tracing_subscriber::fmt().with_writer(std::io::sink).finish());
    let span = tracing::info_span!("request");
    let id = span.id();
    let seen = Arc::new(Locked::new(None));
    async {
        let mut tasks = Tasks::new(NonZeroUsize::MIN, |_, _| ());
        let to = Arc::clone(&seen);
        tasks.spawn("one", |_| async move { to.with(|s| *s = tracing::Span::current().id()); Ok::<(), Infallible>(()) }).await;
        tasks.finish(Duration::from_secs(5)).await.unwrap();
    }.instrument(span).await;
    assert!(id.is_some());
    assert_eq!(seen.with(|s| s.take()), id, "outside the span");
}
