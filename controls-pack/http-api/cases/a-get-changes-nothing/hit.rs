// expect: E0061
use http_controls::{answer::ApiError, change::{Change, Doing}};
async fn delete(_: &Doing) -> Result<(), ApiError> { Ok(()) }
pub async fn on_get() -> Result<(), ApiError> {
    delete().await
}
fn main() {}
