use pyo3::prelude::*;

#[pyfunction]
fn size(py: Python<'_>, o: Bound<'_, PyAny>) -> usize { // HIT binding-lint:untyped-argument
    py.detach(|| o.as_ptr() as usize) // HIT E0277
}

#[pymodule]
mod refused_1 {
    #[pymodule_export]
    use super::size;
}
