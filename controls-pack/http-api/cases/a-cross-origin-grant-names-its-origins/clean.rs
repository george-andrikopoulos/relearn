use http_controls::who::Origins;
pub fn layer() -> Option<tower_http::cors::CorsLayer> {
    Some(Origins::parse(&["https://app.own.example"]).ok()?.layer())
}
fn main() {}
