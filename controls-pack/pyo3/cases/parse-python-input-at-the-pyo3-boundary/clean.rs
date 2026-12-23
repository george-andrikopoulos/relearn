use pyo3::prelude::*;
use pyo3::exceptions::PyValueError;

struct Port(u16);

impl<'a, 'py> FromPyObject<'a, 'py> for Port {
    type Error = PyErr;

    fn extract(ob: Borrowed<'a, 'py, PyAny>) -> PyResult<Self> {
        let wide: i64 = ob.extract()?;
        u16::try_from(wide).ok().filter(|p| *p > 0).map(Port).ok_or_else(|| PyValueError::new_err(wide))
    }
}

#[derive(FromPyObject)]
#[pyo3(from_item_all)]
struct Job {
    name: String,
    port: Port,
}

#[pyfunction]
#[pyo3(signature = (job, retry=None))]
fn schedule(job: Job, retry: Option<Port>) -> (String, u16) {
    (job.name, retry.unwrap_or(job.port).0)
}

#[pymodule]
mod clean {
    #[pymodule_export]
    use super::schedule;
}
