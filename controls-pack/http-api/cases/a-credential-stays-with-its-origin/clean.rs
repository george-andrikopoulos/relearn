#[allow(unused_imports)]
use http_controls::client::Partner;
pub fn call(partner: &Partner) -> Option<reqwest::RequestBuilder> {
    partner.request(http::Method::GET, "/orders").ok()
}
fn main() {}
