//! `[R:no-allocation-on-the-hot-path]` An allocator that counts while a closure is marked hot.
use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;

thread_local! {
    static HOT: Cell<bool> = const { Cell::new(false) };
    static CALLS: Cell<u64> = const { Cell::new(0) };
}

/// In the test binary: `#[global_allocator] static A: Counting = Counting;`
pub struct Counting;

fn count() {
    // A thread that is ending has no thread-locals left; it is not on the hot path either.
    let _ = HOT.try_with(|h| {
        if h.get() {
            CALLS.set(CALLS.get() + 1);
        }
    });
}

// SAFETY: every call goes unchanged to `System`, and counting does not allocate.
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        count();
        // SAFETY: the caller's contract is `System`'s.
        unsafe { System.alloc(l) }
    }
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
        count();
        // SAFETY: as above.
        unsafe { System.dealloc(p, l) }
    }
    unsafe fn realloc(&self, p: *mut u8, l: Layout, n: usize) -> *mut u8 {
        count();
        // SAFETY: as above.
        unsafe { System.realloc(p, l, n) }
    }
}

fn counted<R>(f: impl FnOnce() -> R) -> (R, u64) {
    CALLS.set(0);
    HOT.set(true);
    let r = f();
    HOT.set(false);
    (r, CALLS.get())
}

/// Runs `f` and panics if it entered the allocator, to allocate or to free.
pub fn assert_no_alloc<R>(f: impl FnOnce() -> R) -> R {
    let (_, seen) = counted(|| std::hint::black_box(Box::new(1u8)));
    assert!(seen > 0, "the Counting allocator is not the #[global_allocator] of this binary");
    let (r, calls) = counted(f);
    assert!(calls == 0, "the hot path entered the allocator {calls} times");
    r
}
