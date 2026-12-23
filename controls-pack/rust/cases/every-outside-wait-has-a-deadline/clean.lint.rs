use held::wait::{Timed, connect};
use std::time::Duration;
const LIMIT: Duration = Duration::from_secs(5);
pub async fn dial() -> std::io::Result<Timed<tokio::net::TcpStream>> {
    connect("example.org:80", LIMIT).await
}
