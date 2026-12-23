use pyo3::prelude::*;

#[pyfunction]
fn total(xs: Vec<f64>) -> f64 { // HIT binding-lint:copied-buffer
    xs.iter().sum()
}

#[pyfunction]
fn joined(xs: Vec<String>) -> String { // MISSED each string is copied, and there is no view to ask for
    xs.concat()
}

#[pymodule]
mod hit {
    #[pymodule_export]
    use super::{joined, total};
}
