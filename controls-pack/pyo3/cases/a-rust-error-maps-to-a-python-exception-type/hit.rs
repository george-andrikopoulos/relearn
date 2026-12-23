use pyo3::prelude::*;
use pyo3::exceptions::{PyKeyError, PyOSError, PyRuntimeError, PyValueError};

enum ConfigError {
    Port { port: i64 },
    Name { name: String },
    Missing { key: String },
    Late,
}

impl From<ConfigError> for PyErr {
    fn from(e: ConfigError) -> PyErr {
        match e {
            ConfigError::Port { port } => PyValueError::new_err(port),
            ConfigError::Name { name } => PyValueError::new_err(name), // HIT binding-lint:variants-share-an-exception
            ConfigError::Missing { key } => PyKeyError::new_err(key),
            _ => PyOSError::new_err(1), // HIT clippy::match_wildcard_for_single_variants
        }
    }
}

#[pyfunction]
fn load(n: i64) -> PyResult<()> {
    match n {
        0 => Err(ConfigError::Port { port: n })?,
        1 => Err(ConfigError::Name { name: String::new() })?,
        2 => Err(ConfigError::Missing { key: String::new() })?,
        3 => Err(ConfigError::Late)?,
        4 => Err(PyRuntimeError::new_err("closed")), // HIT binding-lint:error-as-text
        5 => Err(PyValueError::new_err(format!("bad: {n}"))), // HIT binding-lint:error-as-text
        6 => Err(PyErr::new::<PyRuntimeError, _>("full")), // HIT binding-lint:error-as-text
        _ => Err(PyKeyError::new_err(format!("no {n}"))), // MISSED a builtin with its own meaning, given a sentence
    }
}

#[pymodule]
mod hit {
    #[pymodule_export]
    use super::load;
}
