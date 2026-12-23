pub async fn dial() -> std::io::Result<tokio::net::TcpStream> {
    tokio::net::TcpStream::connect("example.org:80").await //~ clippy::disallowed_methods
}
#[must_use]
pub fn client() -> reqwest::Client {
    reqwest::Client::new() //~ clippy::disallowed_methods
}
