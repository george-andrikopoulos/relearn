use http_controls::who::SignedIn;
pub fn orders(me: &SignedIn) -> String { me.subject().to_owned() }
pub async fn handler(me: SignedIn) -> String {
    orders(&me)
}
fn main() {}
