#[allow(unused_imports)]
use iam_controls::session::{Anonymous, SessionId, Sessions};
pub fn sign_in(all: &Sessions, before: Anonymous) -> Option<SessionId> {
    all.sign_in(before, 1).ok()
}
fn main() {}
