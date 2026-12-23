use http_controls::who::ClientAddr;
pub fn limit(_by: ClientAddr) {}
pub async fn handler(from: ClientAddr) {
    limit(from);
}
fn main() {}
