// expect: E0004
#[allow(unused_imports)]
use iam_controls::passkey::{Proof, UserVerified};
pub fn may_administrate(p: &Proof) -> bool {
    match p { Proof::Passkey(_) => true, Proof::Password => false }
}
fn main() {}
