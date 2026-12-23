#[allow(unused_imports)]
use iam_controls::passkey::{Assertion, Proof, UserVerified};
fn pay(_: &UserVerified) {}
pub fn handler(a: Assertion) {
    if let Proof::Passkey(v) = a.proof() { pay(&v) }
}
fn main() {}
