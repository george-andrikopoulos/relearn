// expect: E0277
use http_controls::answer::{Answer, Page, PageSize, View};
#[derive(serde::Serialize)]
pub struct Order { id: u64 }
impl View for Order {}
pub async fn list(all: Vec<Order>) -> Answer<Vec<Order>> {
    Answer::personal(all)
}
fn main() {}
