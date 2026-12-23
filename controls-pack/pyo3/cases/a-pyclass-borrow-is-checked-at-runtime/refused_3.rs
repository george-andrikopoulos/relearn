use pyo3::prelude::*;

#[pyclass(frozen)]
struct Pipeline { // HIT E0277
    status: std::cell::RefCell<u32>,
}

#[pymodule]
mod refused_3 {
    #[pymodule_export]
    use super::Pipeline;
}
