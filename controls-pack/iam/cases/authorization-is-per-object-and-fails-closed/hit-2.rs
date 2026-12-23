// expect: E0308
use iam_controls::access::{Allowed, Change, Read};
pub struct Doc;
fn delete(_: &Allowed<Change, Doc>) {}
pub fn handler(d: &Allowed<Read, Doc>) {
    delete(d);
}
fn main() {}
