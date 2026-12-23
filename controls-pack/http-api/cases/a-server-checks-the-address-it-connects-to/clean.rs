#[allow(unused_imports)]
use http_controls::client::Outside;
pub async fn preview(outside: &Outside, url: url::Url) -> Option<reqwest::Response> {
    outside.get(url).await.ok()
}
fn main() {}
