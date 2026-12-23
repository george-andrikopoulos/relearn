// expect: clippy::disallowed_methods
#[derive(serde::Deserialize)]
pub struct C { pub sub: String }
pub fn who(t: &str) -> Option<String> {
    Some(jsonwebtoken::dangerous::insecure_decode::<C>(t).ok()?.claims.sub)
}
fn main() {}
