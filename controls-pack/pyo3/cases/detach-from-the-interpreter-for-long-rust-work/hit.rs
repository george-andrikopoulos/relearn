use pyo3::prelude::*;

/// Stands for the core crate: `binding-lint --core core_crate`.
mod core_crate {
    pub fn checksum(data: &[u8]) -> u64 {
        data.iter().map(|b| u64::from(*b)).fold(0, u64::wrapping_add)
    }
}

#[pyfunction]
fn checksum(data: &[u8]) -> u64 {
    core_crate::checksum(data) // HIT binding-lint:core-call-while-attached
}

#[pyfunction]
fn wait() {
    std::thread::sleep(std::time::Duration::from_millis(1)); // HIT clippy::disallowed_methods
}

#[pyfunction]
fn notify() {
    std::thread::spawn(|| Python::attach(|_| ())); // HIT clippy::disallowed_methods
}

#[pyfunction]
fn inline(data: &[u8]) -> u64 {
    data.iter().map(|b| u64::from(*b)).fold(0, u64::wrapping_add) // MISSED work written here; longest_pause finds it
}

#[pymodule]
mod hit {
    #[pymodule_export]
    use super::{checksum, inline, notify, wait};
}
