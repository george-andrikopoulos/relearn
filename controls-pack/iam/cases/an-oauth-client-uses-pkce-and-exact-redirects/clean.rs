use iam_controls::oauth::{Exchange, Pending};
pub fn exchange(p: Pending, state: &str, code: &str) -> Option<Exchange> {
    p.answered(state, code).ok()
}
fn main() {}
