//~ want: E0308
use {house_types::parts::Key, std::collections::BTreeMap};
pub fn find(checks: &BTreeMap<Key, bool>, password: &str, hash: &str) -> Option<bool> {
    checks.get(&format!("{password}{hash}")).copied()
}
fn main() {}
