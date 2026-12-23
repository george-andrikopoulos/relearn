#[allow(unused_imports)]
use iam_controls::{access::HumanId, credential::ApiKey};
pub fn make(owner: HumanId, now: time::OffsetDateTime) -> bool {
    ApiKey::issue(owner, "backup", now, time::Duration::days(30)).is_ok()
}
fn main() {}
