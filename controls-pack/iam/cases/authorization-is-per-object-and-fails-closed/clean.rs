#[allow(unused_imports)]
use iam_controls::access::{Policy, Principal, Read, Unchecked};
pub struct Doc { pub text: String }
pub fn show<P: Policy<Read, Doc>>(d: Unchecked<Doc>, policy: &P, who: &Principal) -> Option<String> {
    Some(d.check::<Read, _>(policy, who).ok()?.get().text.clone())
}
fn main() {}
