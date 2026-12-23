// expect: E0382
#[allow(unused_imports)]
use iam_controls::session::{Anonymous, SessionId, Sessions};
pub fn sign_in(all: &Sessions, before: Anonymous) {
    if all.sign_in(before, 1).is_ok() {
        all.save(&before);
    }
}
fn main() {}
