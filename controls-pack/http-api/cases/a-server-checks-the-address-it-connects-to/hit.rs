// expect: clippy::disallowed_methods
#[allow(unused_imports)]
use http_controls::client::Outside;
pub async fn preview(url: url::Url) -> Option<reqwest::Response> {
    reqwest::get(url).await.ok()
}
fn main() {}
