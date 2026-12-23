use pyo3::prelude::*;
use std::sync::atomic::{AtomicU32, Ordering};

#[pyclass(frozen, module = "m")] // allow[pyclass-without-pickle]: another rule's case
struct Pipeline {
    status: AtomicU32,
}

#[pymethods]
impl Pipeline {
    #[new]
    fn new() -> Self {
        Pipeline { status: AtomicU32::new(0) }
    }

    // allow[untyped-argument]: any callable
    fn run(&self, py: Python<'_>, on_step: Py<PyAny>) -> PyResult<()> {
        self.status.fetch_add(1, Ordering::Relaxed);
        on_step.call0(py)?;
        Ok(())
    }
}

#[pymodule]
mod clean {
    #[pymodule_export]
    use super::Pipeline;
}
