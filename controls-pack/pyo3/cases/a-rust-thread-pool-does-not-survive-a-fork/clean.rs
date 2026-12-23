#[path = "../../demo/src/process_owned.rs"]
mod process_owned;

use process_owned::ProcessOwned;
use pyo3::exceptions::PyKeyError;
use pyo3::prelude::*;
use rayon::ThreadPool;
use rayon::prelude::*;

static POOL: ProcessOwned<ThreadPool> = ProcessOwned::new();

pub fn largest(py: Python<'_>, values: &[u64]) -> PyResult<Option<u64>> {
    let make = || rayon::ThreadPoolBuilder::new().build().map_err(|_| PyKeyError::new_err("no threads"));
    let pool = POOL.get(py, make, |_owner| PyKeyError::new_err("started before the fork"))?;
    Ok(py.detach(|| pool.install(|| values.par_iter().copied().max())))
}
