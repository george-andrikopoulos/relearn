#[allow(unused_imports)]
use iam_controls::passkey::{Enrolled, MayEnter, Proof, enter};
fn start_session(_: MayEnter) {}
pub fn reset_link(has: Enrolled) {
    if let Ok(may) = enter(has, &Proof::Relayable) { start_session(may) }
}
fn main() {}
