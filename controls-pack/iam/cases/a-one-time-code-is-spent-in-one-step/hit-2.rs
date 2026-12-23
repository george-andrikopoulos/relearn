// expect: E0423
use iam_controls::code::Spent;
fn session(_: Spent<u64>) {}
pub fn checked_elsewhere(valid: bool) {
    if valid { session(Spent(7)) }
}
fn main() {}
