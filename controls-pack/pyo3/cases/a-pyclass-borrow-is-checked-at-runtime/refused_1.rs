use pyo3::prelude::*;

#[pyclass(frozen, module = "m")] // allow[pyclass-without-pickle]: another rule's case
struct Pipeline {
    status: u32,
}

#[pymethods] // HIT E0271
impl Pipeline {
    fn bump(&mut self) {
        self.status = 1;
    }
}

#[pymodule]
mod refused_1 {
    #[pymodule_export]
    use super::Pipeline;
}
