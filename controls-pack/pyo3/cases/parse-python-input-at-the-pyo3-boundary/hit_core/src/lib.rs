pub fn size(o: &pyo3::Bound<'_, pyo3::PyAny>) -> usize { // HIT binding-lint:core-knows-python
    o.as_ptr() as usize
}
