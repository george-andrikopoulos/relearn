//! R:a-long-rust-call-answers-ctrl-c. Copy this file: it stands alone. Both return the exception that the user's own
//! signal handler raised, usually KeyboardInterrupt, and drop the work.
use std::future::Future;
use std::ops::ControlFlow;
use std::pin::pin;
use std::time::{Duration, Instant};

use pyo3::prelude::*;
use tokio::runtime::Runtime;

/// How long the user waits after Ctrl-C.
const SLICE: Duration = Duration::from_millis(50);

/// Python has shut down when `try_attach` gives nothing: then there is nobody to ask.
fn asked_to_stop() -> PyResult<()> {
    Python::try_attach(|py| py.check_signals()).unwrap_or(Ok(()))
}

/// `runtime.block_on(job)`, detached, in slices. The runtime needs its timer (`enable_all`).
pub fn wait_for<F>(py: Python<'_>, runtime: &Runtime, job: F) -> PyResult<F::Output>
where
    F: Future + Send,
    F::Output: Send,
{
    let in_slices = async {
        let mut job = pin!(job);
        loop {
            match tokio::time::timeout(SLICE, &mut job).await {
                Ok(done) => return Ok(done),
                Err(_) => asked_to_stop()?,
            }
        }
    };
    #[expect(clippy::disallowed_methods, reason = "the one place: it looks for a signal in each slice")]
    py.detach(|| runtime.block_on(in_slices))
}

/// Calls `step` until it breaks, detached. `step` does a short piece of the work, such as one item.
pub fn compute<T: Send>(py: Python<'_>, mut step: impl FnMut() -> ControlFlow<T> + Send) -> PyResult<T> {
    py.detach(|| {
        let mut asked = Instant::now();
        loop {
            if let ControlFlow::Break(done) = step() {
                return Ok(done);
            }
            if asked.elapsed() >= SLICE {
                asked_to_stop()?;
                asked = Instant::now();
            }
        }
    })
}
