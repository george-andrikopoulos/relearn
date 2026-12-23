use pyo3::prelude::*;

struct Smuggled<T>(T);

unsafe impl<T> Send for Smuggled<T> {} // HIT unsafe_code

#[pyfunction]
fn size(py: Python<'_>, o: Py<PyAny>) -> usize { // HIT binding-lint:untyped-argument
    let o = Smuggled(o);
    py.detach(move || {
        let all = &o;
        all.0.as_ptr() as usize
    })
}

#[pymodule]
mod refused_2 {
    #[pymodule_export]
    use super::size;
}
