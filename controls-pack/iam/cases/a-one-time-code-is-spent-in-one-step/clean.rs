#[allow(unused_imports)]
use iam_controls::code::{Codes, Spent};
fn session(_: Spent<u64>) {}
pub fn once(all: &Codes<u64>, code: &str, now: time::OffsetDateTime) {
    if let Some(s) = all.spend(code, now) { session(s) }
}
fn main() {}
