use std::time::Duration;

use pyo3::prelude::*;
use tokio::runtime::{Handle, Runtime};

pub fn waits(py: Python<'_>, runtime: &Runtime) {
    py.detach(|| runtime.block_on(tokio::time::sleep(Duration::from_secs(3)))); // HIT clippy::disallowed_methods
}

pub fn by_handle(py: Python<'_>, handle: &Handle) {
    py.detach(|| handle.block_on(tokio::time::sleep(Duration::from_secs(3)))); // HIT clippy::disallowed_methods
}

pub fn counts(py: Python<'_>, n: u64) -> u64 {
    py.detach(|| (0..n).fold(0, |a, b| a ^ b)) // MISSED a long loop; seconds_to_stop finds it where the test lists it
}
