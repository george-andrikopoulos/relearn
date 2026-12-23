//! R:a-last-error-is-read-at-once, R:a-panic-stops-at-a-foreign-caller, R:a-c-string-outlives-its-pointer,
//! R:a-returned-length-is-checked-against-the-buffer.
use std::{
    ffi::{CString, NulError, c_char},
    io,
    panic::{AssertUnwindSafe, catch_unwind},
};

/// What failure looks like, for one function: read its documentation.
// open: each family of C functions has its own convention
pub trait Outcome<T> {
    /// Whether this answer means failure.
    fn is_failure(&self, answer: &T) -> bool;
}
/// 0 is failure, as for most Windows functions that return a `BOOL`.
#[derive(Clone, Copy, Debug)]
pub struct ZeroFails;
/// -1 is failure, as for most Unix functions.
#[derive(Clone, Copy, Debug)]
pub struct MinusOneFails;
/// Null is failure, as for `OpenProcess`.
#[derive(Clone, Copy, Debug)]
pub struct NullFails;

macro_rules! for_integers { ($($t:ty),+) => { $(
    impl Outcome<$t> for ZeroFails { fn is_failure(&self, answer: &$t) -> bool { *answer == 0 } }
)+ } }
for_integers!(i32, u32, i64, u64, isize, usize);
macro_rules! for_signed { ($($t:ty),+) => { $(
    impl Outcome<$t> for MinusOneFails { fn is_failure(&self, answer: &$t) -> bool { *answer == -1 } }
)+ } }
for_signed!(i32, i64, isize);
impl<T> Outcome<*mut T> for NullFails {
    fn is_failure(&self, answer: &*mut T) -> bool {
        answer.is_null()
    }
}

/// Calls a foreign function and reads the last error before anything else runs, the destructors of the arguments
/// included. It takes a call and not a value, so a line cannot come between the two.
#[macro_export]
macro_rules! os_call {
    ($failure:expr, $($function:ident)::+ ( $($argument:expr),* $(,)? )) => {
        // `match` keeps the temporaries of the arguments alive to its end
        match $($function)::+ ( $($argument),* ) {
            answer if $crate::call::Outcome::is_failure(&$failure, &answer) => {
                ::core::result::Result::Err($crate::call::last_error())
            }
            answer => ::core::result::Result::Ok(answer),
        }
    };
}

/// Only for [`os_call!`].
#[doc(hidden)]
#[must_use]
pub fn last_error() -> io::Error {
    // ast-grep-ignore: last-error-by-hand
    io::Error::last_os_error()
}

/// The whole body of a function that foreign code calls. A panic becomes `on_panic`, the value that the caller
/// understands as failure.
pub fn guard<R>(on_panic: R, body: impl FnOnce() -> R) -> R {
    catch_unwind(AssertUnwindSafe(body)).unwrap_or(on_panic)
}

/// Lends `text` with a NUL behind it. The owner lives until `call` has returned, and the pointer cannot be returned
/// or stored: it is not `Send`.
///
/// # Errors
/// When there is a NUL inside the text, which would cut it short.
pub fn with_c_str<R: Send>(text: &str, call: impl FnOnce(*const c_char) -> R + Send) -> Result<R, NulError> {
    let owner = CString::new(text)?;
    #[expect(clippy::disallowed_methods, reason = "the owner is dropped below, after the call")]
    let answer = call(owner.as_ptr());
    drop(owner);
    Ok(answer)
}

/// The three things that one returned number can mean.
#[derive(Debug)]
pub enum Answer {
    /// The call failed, and this is why.
    Failed(io::Error),
    /// It wrote this many units.
    Wrote(usize),
    /// It needs room for this many units.
    Needs(usize),
}

/// Asks, makes room and asks again. The answer is cut out of the buffer with a bounds check.
///
/// # Errors
/// When the call failed, wrote more than there was room for, or kept asking for more.
pub fn ask<T: Copy + Default>(first: usize, mut call: impl FnMut(&mut [T]) -> Answer) -> io::Result<Vec<T>> {
    let mut buffer = vec![T::default(); first];
    for _ in 0..16 {
        match call(&mut buffer) {
            Answer::Failed(error) => return Err(error),
            Answer::Wrote(n) if n <= buffer.len() => {
                buffer.truncate(n);
                return Ok(buffer);
            }
            Answer::Wrote(n) => return Err(io::Error::other(format!("{n} units in a buffer of {}", buffer.len()))),
            Answer::Needs(n) => buffer.resize(n.max(buffer.len().saturating_add(1)), T::default()),
        }
    }
    Err(io::Error::other("the size changed at every call"))
}
