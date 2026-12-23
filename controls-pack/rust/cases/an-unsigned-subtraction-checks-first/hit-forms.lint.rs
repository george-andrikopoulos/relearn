// Behind a reference, in a closure, in a loop, and behind a macro.
macro_rules! left { ($a:expr, $b:expr) => { $a - $b }; } //~ clippy::arithmetic_side_effects
#[must_use]
pub fn by_reference(width: &u64, used: &u64) -> u64 {
    width - used //~ clippy::arithmetic_side_effects
}
#[must_use]
pub fn each(rows: &[usize]) -> Vec<usize> {
    rows.iter().map(|r| r - 1).collect() //~ clippy::arithmetic_side_effects
}
#[must_use]
pub fn by_macro(a: usize, b: usize) -> usize {
    left!(a, b)
}
#[must_use]
pub fn as_function(rows: &[usize], all: usize) -> usize {
    rows.iter().copied().fold(all, std::ops::Sub::sub) //~ clippy::disallowed_methods
}
