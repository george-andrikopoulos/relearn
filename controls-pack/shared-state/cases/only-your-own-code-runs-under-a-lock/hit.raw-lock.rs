//~ want: clippy::disallowed_types
pub fn tell(state: &std::sync::RwLock<u32>, call: impl Fn(u32)) {
    if let Ok(s) = state.read() { call(*s); }
}
fn main() {}
