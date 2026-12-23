use pyo3::prelude::*;

#[pyfunction]
fn forgotten() -> u32 { // HIT binding-lint:not-exported
    1
}

#[pyfunction]
fn named() -> u32 {
    2
}

#[pymodule]
mod hit {
    #[pymodule_export]
    use super::named;
}
