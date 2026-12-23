// expect: E0308
use iam_controls::ldap::BindPassword;
fn bind(_: &str, _: &BindPassword) {}
pub fn sign_in(name: &str, password: &str) {
    bind(name, password);
}
fn main() {}
