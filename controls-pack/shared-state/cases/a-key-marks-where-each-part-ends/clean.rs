use {house_types::parts::Key, std::collections::BTreeMap};
fn main() {
    let mut checks = BTreeMap::new();
    checks.insert(Key::of(["ab", "c"]), 1);
    assert_eq!(checks.get(&Key::of(["a", "bc"])), None);
}
