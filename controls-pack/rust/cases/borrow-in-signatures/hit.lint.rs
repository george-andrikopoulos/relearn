use std::path::PathBuf;
#[must_use]
pub fn greet(name: String) -> usize { //~ clippy::needless_pass_by_value
    name.len()
}
#[must_use]
pub fn total(prices: Vec<u32>) -> u32 { //~ clippy::needless_pass_by_value
    prices.iter().copied().max().unwrap_or(0)
}
#[must_use]
pub fn by_reference(name: &String, at: &PathBuf) -> bool { //~ clippy::ptr_arg
    name.is_empty() && at.is_absolute()
}
