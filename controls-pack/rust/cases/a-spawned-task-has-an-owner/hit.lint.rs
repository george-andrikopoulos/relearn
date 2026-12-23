pub fn start() {
    tokio::spawn(async {}); //~ clippy::disallowed_methods unused_results
}
pub fn hidden() {
    let _ = tokio::spawn(async {}); //~ clippy::disallowed_methods clippy::let_underscore_future clippy::let_underscore_untyped
}
pub fn by_handle(rt: &tokio::runtime::Handle) {
    drop(rt.spawn(async {})); //~ clippy::disallowed_methods
}
