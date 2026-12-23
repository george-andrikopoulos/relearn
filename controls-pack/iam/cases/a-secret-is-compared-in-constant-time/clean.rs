use iam_controls::secret::Secret;
pub fn same(a: &Secret, given: &str) -> bool {
    a.matches(given.as_bytes())
}
fn main() {}
