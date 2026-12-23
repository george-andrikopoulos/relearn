//~ want: clippy::disallowed_types
pub fn lines(m: &std::collections::HashMap<String, u32>) -> Vec<String> {
    m.iter().map(|(k, v)| format!("{k}={v}")).collect() // another order in the next run
}
fn main() {}
