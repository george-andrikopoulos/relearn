// expect: E0451
use iam_controls::{oauth::Exchange, secret::Secret};
pub fn exchange(nonce: Secret, code: &str) -> Exchange {
    Exchange { form: vec![("code", code.into())], nonce }
}
fn main() {}
