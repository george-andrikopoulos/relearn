// A synthetic test file. Never compiled.

#[test]
fn runs_by_default() {}

#[test]
#[ignore]
fn ignored_by_default() {}

fn not_a_test() {}

// fn only_in_a_comment() {}

// Declares the nested module, so tests/nested/ is compiled into this crate.
mod nested;
