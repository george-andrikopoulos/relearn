#[allow(unused_imports)]
use http_controls::strict::{NotRaw, Strict};
#[derive(serde::Deserialize)]
pub struct Make { pub n: std::num::NonZeroU32 }
impl NotRaw for Make {}
pub async fn make(Strict(m): Strict<Make>) -> String { m.n.to_string() }
pub fn route() -> axum::Router {
    axum::Router::new().route("/", axum::routing::post(make))
}
fn main() {}
