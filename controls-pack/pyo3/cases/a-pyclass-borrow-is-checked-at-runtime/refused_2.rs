use pyo3::prelude::*;

#[pyclass(frozen, module = "m")] // allow[pyclass-without-pickle]: another rule's case
struct Pipeline {
    status: u32,
}

#[pyfunction]
fn reset(p: Bound<'_, Pipeline>) {
    if let Ok(mut held) = p.try_borrow_mut() { // HIT E0271
        held.status = 0; // HIT E0609
    }
}

#[pymodule]
mod refused_2 {
    #[pymodule_export]
    use super::{Pipeline, reset};
}
