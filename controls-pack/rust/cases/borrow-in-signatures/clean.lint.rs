use std::path::Path;
#[must_use]
pub const fn greet(name: &str) -> usize {
    name.len()
}
#[must_use]
pub fn total(prices: &[u32]) -> u32 {
    prices.iter().copied().max().unwrap_or(0)
}
#[must_use]
pub fn is_root(at: &Path) -> bool {
    at.is_absolute()
}
pub struct Named(String);
#[must_use]
pub const fn keep(name: String) -> Named {
    Named(name)
}
