use http_controls::{answer::ApiError, change::{Change, Doing}};
async fn charge(_: &Doing) -> Result<(), ApiError> { Ok(()) }
pub async fn pay(change: Change) -> Result<(), ApiError> {
    change.run(|doing| async move { charge(&doing).await }).await
}
fn main() {}
