//! R:a-callers-code-can-panic-half-way. Run it under Miri: `cargo +nightly miri test`.
use std::{
    cell::Cell,
    panic::{AssertUnwindSafe, catch_unwind, resume_unwind},
    rc::Rc,
};

/// A value that panics when it is cloned for the n-th time. It owns memory, so Miri sees a drop of something that was
/// never written, or was dropped before, and a leak.
#[derive(Debug)]
pub struct Bomb(Box<u8>, Rc<Cell<usize>>);

struct Bang;

impl Clone for Bomb {
    fn clone(&self) -> Self {
        let left = self.1.get();
        if left == 0 {
            resume_unwind(Box::new(Bang)); // a panic with no message
        }
        self.1.set(left.saturating_sub(1));
        // the test is about this very copy
        Self(self.0.clone(), Rc::clone(&self.1))
    }
}

/// Calls `run` with `len` values, once for every clone that can panic, and once where none does.
pub fn panic_everywhere(len: u8, run: impl Fn(&[Bomb])) {
    for fuse in 0..=usize::from(len) {
        let clones = Rc::new(Cell::new(fuse));
        let source: Vec<Bomb> = (0..len).map(|i| Bomb(Box::new(i), Rc::clone(&clones))).collect();
        if let Err(other) = catch_unwind(AssertUnwindSafe(|| run(&source)))
            && !other.is::<Bang>()
        {
            resume_unwind(other);
        }
    }
}
