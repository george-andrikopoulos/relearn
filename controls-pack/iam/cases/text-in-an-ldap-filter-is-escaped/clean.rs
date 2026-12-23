use iam_controls::ldap::Filter;
fn search(_: &Filter) {}
pub fn find(name: &str) {
    search(&Filter::equals("uid", name));
}
fn main() {}
