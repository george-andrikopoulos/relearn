use pyo3::prelude::*;
use pyo3::types::PyDict;

#[pyfunction]
fn schedule(job: &Bound<'_, PyDict>) -> PyResult<u16> { // HIT binding-lint:untyped-argument
    job.as_any().get_item("port")?.extract()
}

#[pyfunction]
fn size(o: Bound<'_, PyAny>) -> PyResult<usize> { // HIT binding-lint:untyped-argument
    o.len()
}

#[pyfunction]
#[pyo3(signature = (name, port=0))] // HIT binding-lint:sentinel-default
fn start(name: &str, port: u16) -> String {
    format!("{name}{port}")
}

#[pyfunction]
fn open(port: u16) -> u16 { // MISSED a raw number that the body still has to check
    port.wrapping_add(1)
}

#[pymodule]
mod hit {
    #[pymodule_export]
    use super::{open, schedule, size, start};
}
