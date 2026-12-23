// The lint also sees through the types that own or share a str.
use std::{borrow::Cow, sync::Arc};
#[must_use]
pub fn boxed(line: &Box<str>) -> &str { //~ clippy::borrowed_box
    &line[..3] //~ clippy::string_slice
}
#[must_use]
pub fn cow<'a>(line: &'a Cow<'_, str>) -> &'a str { //~ clippy::ptr_arg
    &line[3..] //~ clippy::string_slice
}
#[must_use]
pub fn shared(line: &Arc<str>) -> &str {
    &line[1..=3] //~ clippy::string_slice
}
/// The operator's own function.
#[must_use]
pub fn named(line: &str, n: usize) -> &str {
    std::ops::Index::index(line, ..n) //~ clippy::disallowed_methods
}
pub fn again(line: &mut String, n: usize) {
    line.extend_from_within(..n); //~ clippy::disallowed_methods
}
