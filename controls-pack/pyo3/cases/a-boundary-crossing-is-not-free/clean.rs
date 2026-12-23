use pyo3::prelude::*;

#[pyfunction]
fn size(data: &[u8]) -> usize {
    data.len()
}

#[pymodule]
mod clean {
    #[pymodule_export]
    use super::size;
}
