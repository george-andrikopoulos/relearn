use http_controls::{answer::ApiError, change::{Change, Doing}};
async fn delete(_: &Doing) -> Result<(), ApiError> { Ok(()) }
pub async fn on_post(change: Change) -> Result<(), ApiError> {
    change.run(|doing| async move { delete(&doing).await }).await
}
fn main() {}
