#[must_use]
pub fn short(line: &str) -> &str {
    held::text::cut(line, 80)
}
#[must_use]
pub fn halves(line: &str, at: usize) -> Option<(&str, &str)> {
    line.split_at_checked(at)
}
