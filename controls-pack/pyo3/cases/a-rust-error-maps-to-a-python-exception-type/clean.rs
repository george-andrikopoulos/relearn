use pyo3::prelude::*;
use pyo3::exceptions::PyException;

pyo3::create_exception!(clean, ConfigFailed, PyException);
pyo3::create_exception!(clean, PortOutOfRange, ConfigFailed);

enum ConfigError {
    Port { port: i64 },
    Io(std::io::Error),
}

impl From<ConfigError> for PyErr {
    fn from(e: ConfigError) -> PyErr {
        match e {
            ConfigError::Port { port } => PortOutOfRange::new_err(port),
            ConfigError::Io(err) => err.into(),
        }
    }
}

fn read(port: i64) -> Result<Vec<u8>, ConfigError> {
    if port > 65_535 {
        return Err(ConfigError::Port { port });
    }
    std::fs::read("config").map_err(ConfigError::Io)
}

#[pyfunction]
fn load(port: i64) -> PyResult<usize> {
    Ok(read(port)?.len())
}

#[pymodule]
mod clean {
    #[pymodule_export]
    use super::{ConfigFailed, PortOutOfRange, load};
}
