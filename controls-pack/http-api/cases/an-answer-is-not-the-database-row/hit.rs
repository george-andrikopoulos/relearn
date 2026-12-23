// expect: E0277
#[allow(unused_imports)]
use http_controls::answer::{Answer, View};
#[derive(serde::Serialize)]
pub struct UserRow { pub name: String, pub password_hash: String }
pub async fn me(row: UserRow) -> Answer<UserRow> {
    Answer::personal(row)
}
fn main() {}
