// expect: E0616
#[allow(unused_imports)]
use iam_controls::access::{Policy, Principal, Read, Unchecked};
pub struct Doc { pub text: String }
pub fn show(d: Unchecked<Doc>) -> String {
    d.0.text
}
fn main() {}
