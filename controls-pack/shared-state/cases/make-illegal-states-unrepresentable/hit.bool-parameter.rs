//~ want: clippy::fn_params_excessive_bools
pub fn push(name: &str, force: bool) -> usize { name.len().saturating_add(usize::from(force)) }
fn main() {}
