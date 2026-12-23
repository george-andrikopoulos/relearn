use http_controls::change::AttemptKey;
fn charge(_: &AttemptKey, _: u32) {}
pub async fn pay(key: AttemptKey) {
    charge(&key, 5);
}
fn main() {}
