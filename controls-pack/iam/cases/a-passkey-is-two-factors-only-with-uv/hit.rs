// expect: E0308
#[allow(unused_imports)]
use iam_controls::passkey::{Assertion, Proof, UserVerified};
fn pay(_: &UserVerified) {}
pub fn handler(touch: &Assertion) {
    pay(touch);
}
fn main() {}
