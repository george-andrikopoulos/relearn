//! R:an-iterator-drops-the-errors-it-is-told-to-skip.
use std::iter::Flatten;

/// A guard for one file: `#[allow(unused_imports, reason = "a guard")] use held::results::NoLostErrors as _;`. `flatten()` and `flat_map()` on an iterator of `Result`s then
/// have two meanings, and rustc refuses the call (E0034). On every other iterator nothing changes.
// open: the implementation below covers every iterator
pub trait NoLostErrors: Iterator + Sized {
    /// Never called: it is here to clash.
    fn flatten(self) -> Flatten<Self>
    where
        Self::Item: IntoIterator,
    {
        Iterator::flatten(self)
    }
    /// Never called: it is here to clash.
    fn flat_map(self) {}
}
impl<I> NoLostErrors for I where I: Iterator<Item: CanFail> {}

/// An item that `flatten()` would drop when it failed.
// open: an error type of your own that is iterable may join
pub trait CanFail {}
impl<T, E> CanFail for Result<T, E> {}
impl<T, E> CanFail for &Result<T, E> {}
impl<T, E> CanFail for &mut Result<T, E> {}

/// What worked and what did not. Where a bad item may be skipped, the caller still sees each one.
#[derive(Debug)]
#[must_use = "some items may have failed"]
pub struct Split<T, E> {
    done: Vec<T>,
    failed: Vec<E>,
}
impl<T, E> Split<T, E> {
    /// Both lists. There is no way to take one and not see the other.
    #[must_use]
    pub fn into_parts(self) -> (Vec<T>, Vec<E>) {
        (self.done, self.failed)
    }
}

/// Goes on after an error, and keeps it. To stop at the first, collect into a `Result`.
pub fn split<T, E>(items: impl IntoIterator<Item = Result<T, E>>) -> Split<T, E> {
    let mut all = Split { done: Vec::new(), failed: Vec::new() };
    for item in items {
        match item {
            Ok(value) => all.done.push(value),
            Err(error) => all.failed.push(error),
        }
    }
    all
}
