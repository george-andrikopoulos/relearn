// expect: E0308
#[allow(unused_imports)]
use iam_controls::access::{HumanId, Principal, WorkloadId};
pub fn approve(_: &HumanId) {}
pub fn from_ci(who: &WorkloadId) {
    approve(who);
}
fn main() {}
