// expect: E0382
#[allow(unused_imports)]
use iam_controls::code::{Codes, Spent};
fn session(_: Spent<u64>) {}
pub fn twice(s: Spent<u64>) {
    session(s);
    session(s);
}
fn main() {}
