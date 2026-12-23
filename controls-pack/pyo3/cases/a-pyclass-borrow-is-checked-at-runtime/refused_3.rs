use pyo3::prelude::*;

#[pyclass(frozen, module = "m")] // allow[pyclass-without-pickle]: another rule's case
struct Pipeline { // HIT E0277
    status: std::cell::RefCell<u32>,
}

#[pymodule]
mod refused_3 {
    #[pymodule_export]
    use super::Pipeline;
}
