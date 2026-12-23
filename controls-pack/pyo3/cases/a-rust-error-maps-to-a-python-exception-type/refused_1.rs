use pyo3::prelude::*;
use pyo3::exceptions::PyKeyError;

enum ConfigError {
    Missing { key: String },
    AddedLater,
}

impl From<ConfigError> for PyErr {
    fn from(e: ConfigError) -> PyErr {
        match e { // HIT E0004
            ConfigError::Missing { key } => PyKeyError::new_err(key),
        }
    }
}

#[pyfunction]
fn load(n: i64) -> PyResult<()> {
    if n > 0 { Err(ConfigError::AddedLater)? } else { Err(ConfigError::Missing { key: String::new() })? }
}

#[pymodule]
mod refused_1 {
    #[pymodule_export]
    use super::load;
}
