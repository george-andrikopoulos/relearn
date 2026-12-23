// expect: clippy::disallowed_methods
use http_controls::who::Origins;
pub fn layer() -> tower_http::cors::CorsLayer {
    tower_http::cors::CorsLayer::new().allow_origin(tower_http::cors::AllowOrigin::mirror_request())
}
fn main() {}
