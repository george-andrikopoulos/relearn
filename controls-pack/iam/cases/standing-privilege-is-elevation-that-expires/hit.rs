// expect: E0308
use iam_controls::access::{Elevated, Elevation};
fn drop_tenant(_: &Elevated<'_>) {}
pub fn admin(e: &Elevation) {
    drop_tenant(e);
}
fn main() {}
