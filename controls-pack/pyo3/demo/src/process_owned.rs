//! R:a-rust-thread-pool-does-not-survive-a-fork. Copy this file: it stands alone.
use std::process;

use pyo3::prelude::*;
use pyo3::sync::PyOnceLock;

/// A runtime or a thread pool in a static. It starts at the first use, so an import starts nothing, and a process that
/// did not start it gets an error: `fork` copied the pool and not its threads.
pub struct ProcessOwned<T>(PyOnceLock<(u32, T)>);

impl<T> ProcessOwned<T> {
    pub const fn new() -> Self {
        ProcessOwned(PyOnceLock::new())
    }

    /// `make` runs at the first use. `forked` turns the id of the process that owns the threads into your exception.
    pub fn get(
        &self,
        py: Python<'_>,
        make: impl FnOnce() -> PyResult<T>,
        forked: impl FnOnce(u32) -> PyErr,
    ) -> PyResult<&T> {
        let (owner, pool) = self.0.get_or_try_init(py, || Ok::<_, PyErr>((process::id(), make()?)))?;
        if *owner == process::id() { Ok(pool) } else { Err(forked(*owner)) }
    }
}
