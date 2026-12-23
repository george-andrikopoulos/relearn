// expect: E0423
use http_controls::{answer::ApiError, change::{Change, Doing}};
async fn charge(_: &Doing) -> Result<(), ApiError> { Ok(()) }
pub async fn pay() -> Result<(), ApiError> {
    charge(&Doing(())).await
}
fn main() {}
