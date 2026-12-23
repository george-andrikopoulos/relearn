// expect: E0423
#[allow(unused_imports)]
use iam_controls::passkey::{Enrolled, MayEnter, Proof, enter};
fn start_session(_: MayEnter) {}
pub fn reset_link() {
    start_session(MayEnter(()));
}
fn main() {}
