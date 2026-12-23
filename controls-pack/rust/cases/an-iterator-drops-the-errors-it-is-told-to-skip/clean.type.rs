#[allow(unused_imports, reason = "it guards: flatten() on Results does not compile")]
use held::results::NoLostErrors as _;
/// # Errors
/// The first bad item.
pub fn sum(items: &[&str]) -> Result<i64, std::num::ParseIntError> {
    items.iter().map(|s| s.parse::<i64>()).sum()
}
#[must_use]
pub fn joined(lists: Vec<Vec<u8>>, maybe: Vec<Option<u8>>) -> Vec<u8> {
    lists.into_iter().flatten().chain(maybe.into_iter().flatten()).collect()
}
#[must_use]
pub fn best(items: &[&str]) -> (Vec<i64>, usize) {
    let (good, bad) = held::results::split(items.iter().map(|s| s.parse::<i64>())).into_parts();
    (good, bad.len())
}
