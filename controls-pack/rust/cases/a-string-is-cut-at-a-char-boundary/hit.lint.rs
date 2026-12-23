#[must_use]
pub fn short(line: &str) -> &str {
    &line[..80] //~ clippy::string_slice
}
#[must_use]
pub fn of_a_string(line: &String, at: usize) -> &str { //~ clippy::ptr_arg
    &line[at..] //~ clippy::string_slice
}
pub fn type_a_letter(line: &mut String, cursor: usize) {
    line.insert(cursor, 'x'); //~ clippy::disallowed_methods
    line.truncate(80); //~ clippy::disallowed_methods
}
#[must_use]
pub fn halves(line: &str, at: usize) -> (&str, &str) {
    line.split_at(at) //~ clippy::disallowed_methods
}
