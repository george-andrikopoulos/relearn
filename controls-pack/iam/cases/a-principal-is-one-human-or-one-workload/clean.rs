#[allow(unused_imports)]
use iam_controls::access::{HumanId, Principal, WorkloadId};
pub fn approve(_: &HumanId) {}
pub fn from(who: &Principal) {
    match who { Principal::Human(h) => approve(h), Principal::Workload(_) => {} }
}
fn main() {}
