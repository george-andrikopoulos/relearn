#[allow(unused_imports)]
use iam_controls::passkey::{Proof, UserVerified};
fn administrate(_: &UserVerified) {}
pub fn handler(p: &Proof) {
    match p { Proof::Passkey(v) => administrate(v), Proof::Password | Proof::Relayable | Proof::Touch(_) => {} }
}
fn main() {}
