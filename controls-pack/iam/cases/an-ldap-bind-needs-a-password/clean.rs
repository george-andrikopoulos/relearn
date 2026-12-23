use iam_controls::ldap::BindPassword;
fn bind(_: &str, _: &BindPassword) {}
pub fn sign_in(name: &str, password: String) {
    if let Ok(p) = BindPassword::parse(password) { bind(name, &p) }
}
fn main() {}
