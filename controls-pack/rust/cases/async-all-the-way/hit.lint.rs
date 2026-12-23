use std::{fs, time::Duration};
pub async fn nap() {
    std::thread::sleep(Duration::from_secs(1)); //~ clippy::disallowed_methods
    tokio::task::yield_now().await;
}
pub async fn config() -> std::io::Result<String> {
    tokio::task::yield_now().await;
    fs::read_to_string("x") //~ clippy::disallowed_methods
}
pub fn inside(rt: &tokio::runtime::Handle) {
    rt.block_on(async {}); //~ clippy::disallowed_methods
}
pub fn no_check() {
    futures::executor::block_on(async {}); //~ clippy::disallowed_methods
}
pub fn dial() -> std::io::Result<std::net::TcpStream> {
    std::net::TcpStream::connect("localhost:1") //~ clippy::disallowed_methods
}
