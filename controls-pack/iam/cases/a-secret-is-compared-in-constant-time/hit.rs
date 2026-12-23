// expect: E0369
use iam_controls::secret::Secret;
pub fn same(a: &Secret, b: &Secret) -> bool {
    a == b
}
fn main() {}
