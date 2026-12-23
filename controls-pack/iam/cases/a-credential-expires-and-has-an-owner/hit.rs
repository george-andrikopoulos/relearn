// expect: E0061
#[allow(unused_imports)]
use iam_controls::{access::HumanId, credential::ApiKey};
pub fn make(now: time::OffsetDateTime) -> bool {
    ApiKey::issue("backup", now).is_ok()
}
fn main() {}
