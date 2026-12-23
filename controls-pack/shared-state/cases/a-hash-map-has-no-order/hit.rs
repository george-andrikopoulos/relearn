//~ want: E0599
use house_types::key_map::KeyMap;
fn main() {
    let mut m = KeyMap::new();
    m.insert("a", 1);
    for (k, v) in m.iter() { println!("{k} {v}"); }
}
