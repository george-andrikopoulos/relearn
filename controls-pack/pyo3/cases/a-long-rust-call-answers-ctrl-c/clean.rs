#[path = "../../demo/src/interruptible.rs"]
mod interruptible;

use std::ops::ControlFlow;
use std::time::Duration;

use pyo3::prelude::*;
use tokio::runtime::Runtime;

pub fn waits(py: Python<'_>, runtime: &Runtime) -> PyResult<()> {
    interruptible::wait_for(py, runtime, tokio::time::sleep(Duration::from_secs(3)))
}

pub fn counts(py: Python<'_>, n: u64) -> PyResult<u64> {
    let (mut left, mut sum) = (0..n, 0);
    interruptible::compute(py, move || match left.next() {
        Some(i) => {
            sum ^= i;
            ControlFlow::Continue(())
        }
        None => ControlFlow::Break(sum),
    })
}
