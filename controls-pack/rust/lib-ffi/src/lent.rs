//! R:a-returned-length-is-checked-against-the-buffer: a slice of memory that foreign code owns.

/// Null with length 0 is a normal answer of C and becomes the empty slice. `None` for null with a length, for a pointer
/// that is not aligned for `T`, and for a length that no slice can have.
///
/// # Safety
/// When `pointer` is not null, `len` values of `T` are initialised there, and nothing writes to them during `'a`.
#[must_use]
pub unsafe fn lent<'a, T>(pointer: *const T, len: usize) -> Option<&'a [T]> {
    if len == 0 {
        return Some(&[]);
    }
    let bytes = len.checked_mul(size_of::<T>())?;
    if pointer.is_null() || !pointer.is_aligned() || isize::try_from(bytes).is_err() {
        return None;
    }
    // SAFETY: not null, aligned and not too long, as checked above; the caller promises the rest.
    // ast-grep-ignore: slice-from-a-foreign-pointer
    Some(unsafe { std::slice::from_raw_parts(pointer, len) })
}
