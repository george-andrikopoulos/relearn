//! Test templates. R:a-dropped-future-stops-at-its-await, R:a-poll-keeps-the-latest-waker, R:a-comparator-is-a-total-order.
use std::{
    cmp::Ordering::{self, Equal, Greater},
    future::Future,
    pin::pin,
    sync::{
        Arc,
        atomic::{AtomicUsize, Ordering::SeqCst},
    },
    task::{Context, Wake, Waker},
};

/// Drops a fresh future after 0, 1, 2 .. polls and calls `check` each time, so that every `.await` is once the last
/// line that ran. Ends when the future finishes.
pub async fn cancel_everywhere<S, F: Future>(setup: impl Fn() -> S, run: impl Fn(&S) -> F, check: impl Fn(&S, usize)) {
    for polls in 0..usize::MAX {
        let state = setup();
        let mut future = Box::pin(run(&state));
        let mut finished = false;
        for _ in 0..polls {
            if futures::poll!(future.as_mut()).is_ready() {
                finished = true;
                break;
            }
            tokio::task::yield_now().await;
        }
        drop(future);
        check(&state, polls);
        if finished {
            return;
        }
    }
}

struct Count(AtomicUsize);
impl Wake for Count {
    fn wake(self: Arc<Self>) {
        let _before: usize = self.0.fetch_add(1, SeqCst);
    }
}

/// Polls with one waker and then with another, causes the event, and fails unless the second one was woken.
///
/// # Panics
/// When the future is ready at once, or wakes only the task that polled first.
pub fn wakes_the_last_waker<F: Future>(future: F, event: impl FnOnce()) {
    let mut future = pin!(future);
    let (first, last) = (Arc::new(Count(AtomicUsize::new(0))), Arc::new(Count(AtomicUsize::new(0))));
    for count in [&first, &last] {
        let waker = Waker::from(Arc::clone(count));
        assert!(future.as_mut().poll(&mut Context::from_waker(&waker)).is_pending(), "ready before the event");
    }
    event();
    assert!(last.0.load(SeqCst) > 0, "the task that polled last was not woken");
}

/// The law that every comparator must keep: give it three generated values.
#[must_use]
pub fn is_an_order<T>(cmp: impl Fn(&T, &T) -> Ordering, [a, b, c]: [&T; 3]) -> bool {
    let (ab, bc, ac) = (cmp(a, b), cmp(b, c), cmp(a, c));
    let both_ways = ab == cmp(b, a).reverse();
    let goes_on = ab == Greater || bc == Greater || ac != Greater;
    let equal_means_equal = ab != Equal || ac == bc;
    both_ways && goes_on && equal_means_equal
}
