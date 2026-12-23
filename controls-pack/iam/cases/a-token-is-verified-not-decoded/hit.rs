// expect: E0599
#[allow(unused_imports)]
use iam_controls::token::{RawToken, Verifier};
pub fn who(t: &RawToken) -> String {
    t.identity().subject().to_owned()
}
fn main() {}
