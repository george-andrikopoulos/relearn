// expect: E0451
use http_controls::who::SignedIn;
pub fn orders(me: &SignedIn) -> String { me.subject().to_owned() }
pub async fn handler() -> String {
    orders(&SignedIn { subject: "admin".into() })
}
fn main() {}
