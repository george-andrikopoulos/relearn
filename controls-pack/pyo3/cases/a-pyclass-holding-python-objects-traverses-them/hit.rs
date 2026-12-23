use pyo3::prelude::*;
use pyo3::types::PyBytes;
use pyo3::{PyTraverseError, PyVisit};

struct Handlers {
    all: Vec<Py<PyAny>>,
}

#[pyclass(frozen, module = "m")] // allow[pyclass-without-pickle]: another rule's case
struct Leaky {
    handlers: Handlers, // HIT binding-lint:python-field-untraversed
}

#[pyclass(frozen, module = "m")] // allow[pyclass-without-pickle]: another rule's case
struct OnlyTraverse {
    one: Py<PyAny>, // HIT binding-lint:python-field-untraversed
    name: Py<PyBytes>,
}

#[pymethods]
impl OnlyTraverse {
    fn __traverse__(&self, visit: PyVisit<'_>) -> Result<(), PyTraverseError> {
        visit.call(&self.one)
    }
}

#[pyclass(frozen, module = "m")] // allow[pyclass-without-pickle]: another rule's case
struct Boxed {
    call: Box<dyn Fn() + Send + Sync>, // HIT binding-lint:python-field-untraversed
}

#[pyclass(frozen, module = "m")] // allow[pyclass-without-pickle]: another rule's case
struct Elsewhere {
    foreign: std::sync::Arc<other_crate::Holder>, // MISSED a type of another crate; is_collected finds it
}

mod other_crate {
    pub use std::string::String as Holder;
}

#[pymodule]
mod hit {
    #[pymodule_export]
    use super::{Boxed, Elsewhere, Leaky, OnlyTraverse};
}
