use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
fn main() {
    let cpus = std::thread::available_parallelism().expect("a count").get();
    let table: Vec<AtomicU64> = (0..cpus).map(|_| AtomicU64::new(0)).collect();
    // SAFETY: sched_getcpu has no arguments.
    #[deny(clippy::disallowed_methods)]
    let cpu = unsafe { libc::sched_getcpu() };
    table[cpu as usize].fetch_add(1, Relaxed);
}
