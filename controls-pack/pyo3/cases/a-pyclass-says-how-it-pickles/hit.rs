use pyo3::prelude::*;

#[pyclass(frozen)]
struct Plain { // HIT binding-lint:pyclass-without-module binding-lint:pyclass-without-pickle
    x: u32,
}

#[pyclass(frozen, module = "m")]
struct OnlyNamed { // HIT binding-lint:pyclass-without-pickle
    x: u32,
}

#[pyclass(frozen)]
struct OnlyArguments { // HIT binding-lint:pyclass-without-module
    x: u32,
}

#[pymethods]
impl OnlyArguments {
    #[new]
    fn new(x: u32) -> Self {
        OnlyArguments { x }
    }

    fn __getnewargs__(&self) -> (u32,) {
        (self.x,)
    }
}

pyo3::create_exception!(wrong_name, Lost, pyo3::exceptions::PyException); // MISSED the name; travels() finds it
