//! A small extension: what the tests of this pack run against. `--features hit` adds the mistakes.
use std::sync::Mutex;

use pyo3::exceptions::{PyException, PyValueError};
use pyo3::prelude::*;
use pyo3::sync::MutexExt;
use pyo3::types::PyTuple;
use pyo3::{PyTraverseError, PyVisit};

/// `create_exception!` leaves its name out of the generated stub, so each exception is a class.
#[pyclass(frozen, extends = PyException, subclass)]
struct DemoError;

#[pymethods]
impl DemoError {
    #[new]
    #[pyo3(signature = (*_args))]
    fn new(_args: &Bound<'_, PyTuple>) -> Self {
        DemoError
    }
}

#[pyclass(frozen, extends = DemoError)]
struct PortOutOfRange;

#[pymethods]
impl PortOutOfRange {
    #[new]
    #[pyo3(signature = (*args))]
    fn new(args: &Bound<'_, PyTuple>) -> PyClassInitializer<Self> {
        PyClassInitializer::from(DemoError::new(args)).add_subclass(PortOutOfRange)
    }
}

fn out_of_range(text: &str) -> PyErr {
    PyErr::new::<PortOutOfRange, _>((text.to_owned(),))
}

/// A port from its text.
#[pyfunction]
fn parse_port(text: &str) -> PyResult<u16> {
    text.parse().map_err(|_| out_of_range(text))
}

#[pyfunction]
#[pyo3(signature = (name, port=None))]
fn schedule(name: &str, port: Option<u16>) -> String {
    format!("{name}{port:?}")
}

fn spin(ms: u64) -> u64 {
    let start = std::time::Instant::now();
    let mut x = 1u64;
    while start.elapsed().as_millis() < u128::from(ms) {
        x = x.wrapping_mul(31).wrapping_add(7);
    }
    x
}

#[pyfunction]
fn busy(py: Python<'_>, ms: u8) -> u64 {
    py.detach(|| spin(ms.into()))
}

#[pyclass(frozen, weakref)]
struct Emitter {
    handlers: Mutex<Vec<Py<PyAny>>>,
}

#[pymethods]
impl Emitter {
    #[new]
    fn new() -> Self {
        Emitter { handlers: Mutex::new(Vec::new()) }
    }

    fn on(&self, py: Python<'_>, handler: Py<PyAny>) -> PyResult<()> {
        let mut handlers = self.handlers.lock_py_attached(py).map_err(|_| PyValueError::new_err("poisoned"))?;
        handlers.push(handler);
        Ok(())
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
        let taken = self.handlers.try_lock().map(|mut h| std::mem::take(&mut *h));
        drop(taken);
    }
}

#[cfg(feature = "hit")]
mod hit {
    use super::*;

    #[pyfunction]
    pub fn unwraps(text: &str) -> u16 {
        text.parse().unwrap()
    }

    #[pyfunction]
    pub fn busy_attached(ms: u8) -> u64 {
        spin(ms.into())
    }

    #[pyfunction]
    pub fn says_int(text: &str) -> String {
        text.to_owned()
    }

    #[pyclass(weakref)]
    pub struct Leaky {
        handlers: Vec<Py<PyAny>>,
        status: u32,
    }

    #[pymethods]
    impl Leaky {
        #[new]
        fn new() -> Self {
            Leaky { handlers: Vec::new(), status: 0 }
        }

        #[getter]
        fn status(&self) -> u32 {
            self.status
        }

        fn on(&mut self, handler: Py<PyAny>) {
            self.handlers.push(handler);
        }

        fn run(&mut self, py: Python<'_>, step: Py<PyAny>) -> PyResult<()> {
            self.status += 1;
            step.call0(py)?;
            Ok(())
        }
    }
}

#[pymodule]
mod demo {
    #[pymodule_export]
    use super::{DemoError, Emitter, PortOutOfRange, busy, parse_port, schedule};

    #[cfg(feature = "hit")]
    #[pymodule_export]
    use super::hit::{Leaky, busy_attached, says_int, unwraps};
}
