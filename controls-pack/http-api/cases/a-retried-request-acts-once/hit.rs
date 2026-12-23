// expect: E0061
use http_controls::change::AttemptKey;
fn charge(_: &AttemptKey, _: u32) {}
pub async fn pay() {
    charge(5);
}
fn main() {}
