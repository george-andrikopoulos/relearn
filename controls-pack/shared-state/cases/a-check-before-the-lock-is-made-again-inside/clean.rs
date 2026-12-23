use house_types::once_map::OnceMap;
fn main() {
    let sessions = OnceMap::new();
    let (value, _ticket) = sessions.get_or_insert_with("k", || 1);
    assert_eq!(value, 1);
}
