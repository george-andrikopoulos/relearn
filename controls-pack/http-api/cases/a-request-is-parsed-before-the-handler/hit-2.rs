// expect: clippy::disallowed_types
pub async fn make(axum::Json(_): axum::Json<serde_json::Value>) {}
fn main() {}
