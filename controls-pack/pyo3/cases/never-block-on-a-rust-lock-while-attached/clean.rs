use pyo3::prelude::*;
use pyo3::sync::{MutexExt, OnceLockExt, PyOnceLock, RwLockExt};
use std::sync::{Mutex, OnceLock, RwLock};

static ONCE: OnceLock<u32> = OnceLock::new();
static PYTHON: PyOnceLock<u32> = PyOnceLock::new();
static STATE: Mutex<u32> = Mutex::new(0);
static TABLE: RwLock<u32> = RwLock::new(0);

#[pyfunction]
fn first(py: Python<'_>) -> u32 {
    ONCE.get_or_init_py_attached(py, || 1).wrapping_add(*PYTHON.get_or_init(py, || 1))
}

#[pyfunction]
fn state(py: Python<'_>) -> Option<u32> {
    let table = *TABLE.read_py_attached(py).ok()?;
    Some(STATE.lock_py_attached(py).ok()?.wrapping_add(table))
}

#[pymodule]
mod clean {
    #[pymodule_export]
    use super::{first, state};
}
