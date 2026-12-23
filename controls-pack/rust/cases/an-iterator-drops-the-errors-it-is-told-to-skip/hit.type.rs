use held::results::NoLostErrors as _;
/// # Errors
/// Not when an entry fails.
pub fn names(dir: &std::path::Path) -> std::io::Result<usize> {
    Ok(std::fs::read_dir(dir)?.flatten().count()) //~ E0034
}
#[must_use]
pub fn sum(items: &[&str]) -> i64 {
    items.iter().map(|s| s.parse::<i64>()).flatten().sum() //~ E0034
}
#[must_use]
pub fn same(items: Vec<Result<u8, String>>) -> Vec<u8> {
    items.into_iter().flat_map(|r| r).collect() //~ E0034
}
#[must_use]
pub fn lent(items: &[Result<u8, String>]) -> usize {
    items.iter().flatten().count() //~ E0034
}
