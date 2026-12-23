//! `[R:no-stall-inside-a-publication-window]` A producer that ranks below its consumer can be stopped between
//! its two stores by the consumer that then waits for it. This reads the ranks the scheduler uses.
use std::io;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Rank {
    /// 19 - nice, so that a larger number is a higher rank.
    Fair(i32),
    RealTime(i32),
}

/// # Errors
/// When the thread is gone.
pub fn rank(tid: libc::pid_t) -> io::Result<Rank> {
    // SAFETY: the calls take a thread id and a place for one integer.
    unsafe {
        let policy = libc::sched_getscheduler(tid);
        if policy < 0 {
            return Err(io::Error::last_os_error());
        }
        if matches!(policy & !libc::SCHED_RESET_ON_FORK, libc::SCHED_FIFO | libc::SCHED_RR) {
            let mut p: libc::sched_param = std::mem::zeroed();
            if libc::sched_getparam(tid, &mut p) != 0 {
                return Err(io::Error::last_os_error());
            }
            return Ok(Rank::RealTime(p.sched_priority));
        }
        Ok(Rank::Fair(19 - libc::getpriority(libc::PRIO_PROCESS, tid as libc::id_t)))
    }
}

/// Call it at startup, when every thread has its final priority.
///
/// # Panics
/// When a producer ranks below the consumer.
pub fn assert_producers_not_below(consumer: libc::pid_t, producers: &[libc::pid_t]) {
    let c = rank(consumer).expect("the consumer is running");
    for p in producers {
        let r = rank(*p).expect("the producer is running");
        assert!(r >= c, "producer {p} ranks {r:?}, below the consumer at {c:?}: it can be stopped inside a publication");
    }
}
