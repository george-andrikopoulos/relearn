#[allow(unused_imports)]
use iam_controls::token::{Identity, ReportedEmail, Verified};
use std::collections::HashMap;
pub fn account(all: &HashMap<Identity, u64>, who: &Verified) -> Option<u64> {
    all.get(who.identity()).copied()
}
fn main() {}
