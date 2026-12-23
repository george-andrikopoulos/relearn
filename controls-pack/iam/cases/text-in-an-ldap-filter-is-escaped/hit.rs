// expect: E0423
use iam_controls::ldap::Filter;
fn search(_: &Filter) {}
pub fn find(name: &str) {
    search(&Filter(format!("(uid={name})")));
}
fn main() {}
