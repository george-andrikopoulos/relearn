//~ want: E0308
use house_types::setting::Credential;
pub struct Answer { pub mail_password: String }
pub fn answer(mail: &Credential) -> Answer { Answer { mail_password: mail.view() } }
fn main() {}
