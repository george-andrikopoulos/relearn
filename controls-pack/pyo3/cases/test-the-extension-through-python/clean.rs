use pyo3::prelude::*;

#[pyfunction]
fn named() -> u32 {
    2
}

#[pymodule]
mod clean {
    #[pymodule_export]
    use super::named;
}
