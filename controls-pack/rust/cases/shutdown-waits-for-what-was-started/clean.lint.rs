use held::tasks::{LeftOver, Tasks};
/// # Errors
/// When work was cut off.
pub async fn stop(tasks: Tasks) -> Result<(), LeftOver> {
    if held::wait::stop_requested().await.is_err() {
        eprintln!("no signal handler: stopping at once");
    }
    tasks.finish(std::time::Duration::from_secs(8)).await
}
