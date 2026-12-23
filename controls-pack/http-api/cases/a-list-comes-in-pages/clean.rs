use http_controls::answer::{Answer, Page, PageSize, View};
#[derive(serde::Serialize)]
pub struct Order { id: u64 }
impl View for Order {}
pub fn list(size: PageSize, rows: Vec<Order>) -> Option<Answer<Page<Order>>> {
    Some(Answer::personal(Page::new(size, rows, |o| o.id.to_string()).ok()?))
}
fn main() {}
