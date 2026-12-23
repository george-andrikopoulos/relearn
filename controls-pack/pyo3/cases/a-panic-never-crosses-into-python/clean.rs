use pyo3::prelude::*;
use pyo3::exceptions::{PyIndexError, PyValueError};

#[pyfunction]
fn port(s: &str) -> PyResult<u16> {
    s.parse().map_err(|_| PyValueError::new_err("not a port"))
}

#[pyfunction]
fn at(xs: Vec<String>, i: usize) -> PyResult<String> {
    let previous = i.checked_sub(1).ok_or_else(|| PyIndexError::new_err(i))?;
    xs.get(previous).cloned().ok_or_else(|| PyIndexError::new_err(i))
}

#[pymodule]
mod clean {
    #[pymodule_export]
    use super::{at, port};
}
