//! `[R:no-false-sharing-on-a-hot-line]` Fields that different cores write, on lines of their own.

/// 128 bytes: some processors fetch the neighbouring line as well.
#[derive(Debug, Default)]
#[repr(align(128))]
pub struct Padded<T>(T);

impl<T> Padded<T> {
    pub const fn new(value: T) -> Self {
        Padded(value)
    }
}
impl<T> std::ops::Deref for Padded<T> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.0
    }
}

/// `separate_lines!(Queue: head, tail);` does not compile if two of the fields can share a line.
#[macro_export]
macro_rules! separate_lines {
    ($t:ty: $($f:ident),+ $(,)?) => {
        const _: () = {
            let at = [$(core::mem::offset_of!($t, $f)),+];
            let mut i = 0;
            while i < at.len() {
                let mut j = i + 1;
                while j < at.len() {
                    assert!(at[i].abs_diff(at[j]) >= 128, "two hot fields can share a cache line");
                    j += 1;
                }
                i += 1;
            }
        };
    };
}
