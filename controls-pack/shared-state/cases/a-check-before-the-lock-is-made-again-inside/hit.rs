//~ want: E0599
use house_types::once_map::OnceMap;
fn main() {
    let sessions = OnceMap::new();
    if sessions.get(&"k").is_none() {
        sessions.insert("k", 1); // another thread may have made it since the check
    }
}
