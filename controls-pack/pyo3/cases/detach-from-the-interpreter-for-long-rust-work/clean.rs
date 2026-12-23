use pyo3::prelude::*;

/// Stands for the core crate: `binding-lint --core core_crate`.
mod core_crate {
    pub fn checksum(data: &[u8]) -> u64 {
        data.iter().map(|b| u64::from(*b)).fold(0, u64::wrapping_add)
    }
}

#[pyfunction]
fn checksum(py: Python<'_>, data: &[u8]) -> u64 {
    py.detach(|| core_crate::checksum(data))
}

#[pyfunction]
fn notify() {
    std::thread::spawn(|| Python::try_attach(|_| ()));
}

#[pymodule]
mod clean {
    #[pymodule_export]
    use super::{checksum, notify};
}
