// expect: E0308
#[allow(unused_imports)]
use http_controls::answer::{ApiError, Reference};
pub fn answer(e: std::io::Error) -> ApiError {
    ApiError::Internal(e.to_string())
}
fn main() {}
