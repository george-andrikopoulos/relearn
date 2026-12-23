use pyo3::exceptions::{PyException, PyTypeError};
use pyo3::prelude::*;

#[pyclass(frozen, module = "m")]
struct Named {
    x: u32,
}

#[pymethods]
impl Named {
    #[new]
    fn new(x: u32) -> Self {
        Named { x }
    }

    fn __getnewargs__(&self) -> (u32,) {
        (self.x,)
    }
}

/// Python keeps the arguments of an exception and makes it again from them.
#[pyclass(frozen, module = "m", extends = PyException)]
struct Failed;

#[pymethods]
impl Failed {
    #[new]
    fn new(_text: &str) -> Self {
        Failed
    }
}

#[pymodule]
mod m {
    use super::*;

    /// A class inside the module gets the name of the module.
    #[pyclass(frozen)]
    struct Socket {}

    #[pymethods]
    impl Socket {
        fn __reduce__(&self) -> PyResult<()> {
            Err(PyTypeError::new_err("a Socket stays in its process"))
        }
    }
}
