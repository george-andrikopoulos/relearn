#[must_use]
pub fn first(o: Option<u8>) -> u8 {
    o.unwrap() //~ clippy::unwrap_used clippy::disallowed_methods
}
#[must_use]
pub fn quiet(o: Option<u8>) -> u8 {
    o.expect("") //~ clippy::expect_used
}
#[must_use]
pub fn all(v: Vec<Option<u8>>) -> Vec<u8> {
    v.into_iter().map(Option::unwrap).collect() //~ clippy::disallowed_methods
}
