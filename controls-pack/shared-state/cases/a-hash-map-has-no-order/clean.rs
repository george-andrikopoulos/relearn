use house_types::key_map::KeyMap;
fn main() {
    let mut m = KeyMap::new();
    m.insert("b", 2);
    m.insert("a", 1);
    assert_eq!(m.sorted(), [(&"a", &1), (&"b", &2)]);
}
