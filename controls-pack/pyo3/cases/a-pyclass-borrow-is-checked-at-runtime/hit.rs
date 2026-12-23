use pyo3::prelude::*;

#[pyclass(module = "m")] // allow[pyclass-without-pickle]: another rule's case
struct Pipeline { // HIT binding-lint:pyclass-not-frozen
    status: u32,
}

#[pymethods]
impl Pipeline {
    fn run(&mut self, py: Python<'_>, on_step: Py<PyAny>) -> PyResult<()> { // HIT binding-lint:untyped-argument
        self.status = 1;
        on_step.call0(py)?;
        Ok(())
    }
}

#[pyfunction]
fn reset(p: &Bound<'_, Pipeline>) {
    p.borrow_mut().status = 0; // HIT clippy::disallowed_methods
}

#[pyclass(frozen, unsendable, module = "m")] // allow[pyclass-without-pickle]: another rule's case
struct Around { // HIT binding-lint:pyclass-not-frozen
    status: std::cell::RefCell<u32>,
}

#[pymodule]
mod hit {
    #[pymodule_export]
    use super::{Around, Pipeline, reset};
}
