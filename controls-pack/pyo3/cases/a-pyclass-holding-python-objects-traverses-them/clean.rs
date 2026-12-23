use pyo3::prelude::*;
use pyo3::sync::MutexExt;
use pyo3::{PyTraverseError, PyVisit};
use std::sync::Mutex;

#[pyclass(frozen, module = "m")] // allow[pyclass-without-pickle]: another rule's case
struct Emitter {
    handlers: Mutex<Vec<Py<PyAny>>>,
}

#[pymethods]
impl Emitter {
    #[new]
    fn new() -> Self {
        Emitter { handlers: Mutex::new(Vec::new()) }
    }

    // allow[untyped-argument]: any callable
    fn on(&self, py: Python<'_>, handler: Py<PyAny>) {
        if let Ok(mut handlers) = self.handlers.lock_py_attached(py) {
            handlers.push(handler);
        }
    }

    fn __traverse__(&self, visit: PyVisit<'_>) -> Result<(), PyTraverseError> {
        if let Ok(handlers) = self.handlers.try_lock() {
            for h in handlers.iter() {
                visit.call(h)?;
            }
        }
        Ok(())
    }

    fn __clear__(&self) {
        // Drop them after the lock is free: a destructor may come back here.
        let taken = self.handlers.try_lock().map(|mut h| std::mem::take(&mut *h));
        drop(taken);
    }
}

#[pymodule]
mod clean {
    #[pymodule_export]
    use super::Emitter;
}
