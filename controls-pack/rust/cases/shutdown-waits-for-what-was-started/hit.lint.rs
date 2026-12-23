pub async fn stop() -> std::io::Result<()> {
    tokio::signal::ctrl_c().await //~ clippy::disallowed_methods
}
pub fn forgets(tasks: held::tasks::Tasks) {
    tasks.finish(std::time::Duration::from_secs(8)); //~ unused_must_use
}
