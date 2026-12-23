use pyo3::prelude::*;

#[pyfunction]
fn port(s: &str) -> u16 {
    s.parse().unwrap() // HIT clippy::unwrap_used
}

#[pyfunction]
fn at(xs: Vec<String>, i: usize) -> PyResult<String> {
    assert!(i > 0); // HIT clippy::disallowed_macros
    let previous = i - 1; // HIT clippy::arithmetic_side_effects
    if previous > 9 {
        panic!("too far"); // HIT clippy::panic
    }
    Ok(xs[i].clone()) // HIT clippy::indexing_slicing
}

#[pyfunction]
fn head(s: &str, n: usize) -> String {
    let all = s.split_at(n).0; // HIT clippy::disallowed_methods
    let first = &s[..1]; // HIT clippy::string_slice
    let seconds = std::time::Duration::from_secs_f64(-1.0); // HIT clippy::disallowed_methods
    format!("{all}{first}{seconds:?}")
}

#[pyfunction]
fn later() {
    let hidden = std::panic::catch_unwind(|| 1); // HIT clippy::disallowed_methods
    drop(hidden.expect("one")); // HIT clippy::expect_used
    todo!() // HIT clippy::todo
}

#[pyfunction]
fn inside(n: usize) -> String {
    "ab".repeat(n) // MISSED no lint knows that std or a dependency can panic here; never_panics finds it
}

#[pymodule]
mod hit {
    #[pymodule_export]
    use super::{at, head, inside, later, port};
}
