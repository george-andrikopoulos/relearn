#[allow(unused_imports)]
use iam_controls::token::{RawToken, Verifier};
pub fn who(v: &Verifier, t: &RawToken) -> Option<String> {
    Some(v.verify(t).ok()?.identity().subject().to_owned())
}
fn main() {}
