pub async fn enter() {
    let span = tracing::info_span!("a");
    let _inside = span.enter(); //~ clippy::await_holding_invalid_type
    tokio::task::yield_now().await;
}
tokio::task_local! { static USER: u8; } //~ clippy::disallowed_macros clippy::disallowed_types[for-another-rule]
