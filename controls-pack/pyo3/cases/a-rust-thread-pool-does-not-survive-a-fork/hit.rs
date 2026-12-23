use pyo3::sync::PyOnceLock;
use rayon::prelude::*;
use tokio::runtime::Runtime;

static RUNTIME: PyOnceLock<Runtime> = PyOnceLock::new(); // HIT binding-lint:static-thread-pool
static POOL: PyOnceLock<rayon::ThreadPool> = PyOnceLock::new(); // HIT binding-lint:static-thread-pool

struct Engine {
    runtime: Runtime,
}
static ENGINE: PyOnceLock<Engine> = PyOnceLock::new(); // HIT binding-lint:static-thread-pool

pub fn largest(values: &[u64]) -> Option<u64> {
    values.par_iter().copied().max() // HIT binding-lint:global-thread-pool
}

pub fn both() -> (u8, u8) {
    rayon::join(|| 1, || 2) // HIT binding-lint:global-thread-pool
}

pub fn elsewhere(values: &mut [u64]) {
    sort(values); // MISSED a core function that uses rayon; child_answers finds it
}
fn sort(_: &mut [u64]) {}
