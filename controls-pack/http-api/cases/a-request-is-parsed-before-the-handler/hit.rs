// expect: E0277
#[allow(unused_imports)]
use http_controls::strict::{NotRaw, Strict};
pub async fn make(Strict(_): Strict<serde_json::Value>) {}
pub fn route() -> axum::Router {
    axum::Router::new().route("/", axum::routing::post(make))
}
fn main() {}
