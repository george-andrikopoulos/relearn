#[must_use]
pub fn sum(items: &[&str]) -> i64 {
    items.iter().flat_map(|s| s.parse::<i64>()).sum() //~ clippy::disallowed_methods
}
pub fn lines(r: impl std::io::BufRead) -> Vec<String> {
    r.lines().filter_map(Result::ok).collect() //~ clippy::lines_filter_map_ok
}
