// expect: clippy::disallowed_methods
use http_controls::return_to::SafeReturn;
pub async fn back(next: String) -> axum::response::Redirect {
    axum::response::Redirect::to(&next)
}
fn main() {}
