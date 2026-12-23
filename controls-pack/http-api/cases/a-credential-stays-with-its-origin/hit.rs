// expect: clippy::disallowed_methods
#[allow(unused_imports)]
use http_controls::client::Partner;
pub fn call(token: &str) -> reqwest::RequestBuilder {
    reqwest::Client::new().get("https://partner.example/").bearer_auth(token)
}
fn main() {}
