#[allow(unused_imports)]
use http_controls::answer::{Answer, View};
#[derive(serde::Serialize)]
pub struct UserView { name: String }
impl View for UserView {}
pub struct UserRow { pub name: String, pub password_hash: String }
pub fn me(row: UserRow) -> Answer<UserView> {
    Answer::personal(UserView { name: row.name })
}
fn main() {}
