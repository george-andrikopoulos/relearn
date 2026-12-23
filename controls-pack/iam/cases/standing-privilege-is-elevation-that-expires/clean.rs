use iam_controls::access::{Elevated, Elevation};
fn drop_tenant(_: &Elevated<'_>) {}
pub fn admin(e: &Elevation, now: time::OffsetDateTime) {
    if let Some(now) = e.at(now) { drop_tenant(&now) }
}
fn main() {}
