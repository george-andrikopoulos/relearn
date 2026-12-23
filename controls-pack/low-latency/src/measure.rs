//! `[R:a-measurement-matches-the-regime-it-reports]` A warm figure and a cold figure are two types.
use crate::machine::Ready;
use std::{marker::PhantomData, time::Instant};

mod private {
    pub trait Sealed {}
}
pub trait Regime: private::Sealed {}
#[derive(Debug)]
pub enum Warm {}
#[derive(Debug)]
pub enum Cold {}
impl private::Sealed for Warm {}
impl private::Sealed for Cold {}
impl Regime for Warm {}
impl Regime for Cold {}

/// Sorted nanoseconds, all from one regime.
#[derive(Debug)]
pub struct Measured<R: Regime> {
    nanos: Vec<u64>,
    _r: PhantomData<R>,
}
impl<R: Regime> Measured<R> {
    fn of(mut nanos: Vec<u64>) -> Self {
        nanos.sort_unstable();
        Measured { nanos, _r: PhantomData }
    }
    /// The sample that `per_mille` thousandths of the samples do not exceed.
    #[must_use]
    pub fn at(&self, per_mille: usize) -> u64 {
        self.nanos[(self.nanos.len() * per_mille.min(1000)).div_ceil(1000).max(1) - 1]
    }
}

/// What production promises, in the regime production runs in.
#[derive(Debug)]
pub struct Budget<R: Regime> {
    per_mille: usize,
    nanos: u64,
    _r: PhantomData<R>,
}
impl<R: Regime> Budget<R> {
    #[must_use]
    pub fn new(per_mille: usize, nanos: u64) -> Self {
        Budget { per_mille, nanos, _r: PhantomData }
    }
    /// Only a measurement from the same regime can answer.
    #[must_use]
    pub fn met_by(&self, m: &Measured<R>) -> bool {
        m.at(self.per_mille) <= self.nanos
    }
}

#[derive(Debug, PartialEq, Eq)]
pub struct NeverSteady;

#[expect(clippy::disallowed_methods, reason = "one call is timed, and no request waits behind it")]
fn time(f: &mut impl FnMut()) -> u64 {
    let t = Instant::now();
    f();
    u64::try_from(t.elapsed().as_nanos()).unwrap_or(u64::MAX)
}

/// Runs windows of `n` until two medians in a row are within a tenth, and keeps the last window.
///
/// # Errors
/// When 100 windows never settle: there is no warm figure to report.
pub fn warm(_on: &Ready, n: usize, mut f: impl FnMut()) -> Result<Measured<Warm>, NeverSteady> {
    let mut before: Option<u64> = None;
    for _ in 0..100 {
        let m = Measured::of((0..n.max(1)).map(|_| time(&mut f)).collect());
        let mid = m.at(500);
        if before.is_some_and(|b| mid.abs_diff(b) <= b / 10) {
            return Ok(m);
        }
        before = Some(mid);
    }
    Err(NeverSteady)
}

/// One sample for each run, with `chill` before it: evict the caches, or start a fresh process.
pub fn cold(_on: &Ready, n: usize, mut chill: impl FnMut(), mut f: impl FnMut()) -> Measured<Cold> {
    let one = |_| {
        chill();
        time(&mut f)
    };
    Measured::of((0..n.max(1)).map(one).collect())
}
