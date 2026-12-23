//! `[R:allocated-is-not-resident]` What the kernel did to this thread while a closure ran.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Usage {
    faults: i64,
    blocked: i64,
    preempted: i64,
}

impl Usage {
    fn now() -> Self {
        // SAFETY: `rusage` is plain integers, for which zero is a value, and getrusage writes only into it.
        let r = unsafe {
            let mut r: libc::rusage = std::mem::zeroed();
            assert!(libc::getrusage(libc::RUSAGE_THREAD, &mut r) == 0, "getrusage failed");
            r
        };
        Usage { faults: r.ru_minflt + r.ru_majflt, blocked: r.ru_nvcsw, preempted: r.ru_nivcsw }
    }
    #[must_use]
    pub fn of(f: impl FnOnce()) -> Self {
        let a = Self::now();
        f();
        let b = Self::now();
        Usage { faults: b.faults - a.faults, blocked: b.blocked - a.blocked, preempted: b.preempted - a.preempted }
    }
    #[must_use]
    pub fn faults(&self) -> i64 {
        self.faults
    }
    #[must_use]
    pub fn blocked(&self) -> i64 {
        self.blocked
    }
    /// Times another thread took this core. Report it beside a latency; do not assert on a shared machine.
    #[must_use]
    pub fn preempted(&self) -> i64 {
        self.preempted
    }
}

/// Panics if `f` touched a page for the first time, or gave up the core.
pub fn assert_resident(f: impl FnOnce()) {
    let u = Usage::of(f);
    assert!(u.faults == 0, "the path took {} page faults: write to every page at startup, on this thread", u.faults);
    assert!(u.blocked == 0, "the path blocked {} times", u.blocked);
}

/// A buffer that is resident when it exists: every page was written by the thread that made it, and is locked.
#[derive(Debug)]
pub struct Resident {
    bytes: Vec<u8>,
}

#[derive(Debug)]
pub struct NotLocked(std::io::Error);
impl std::fmt::Display for NotLocked {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "mlock failed ({}): raise RLIMIT_MEMLOCK", self.0)
    }
}
impl std::error::Error for NotLocked {}

impl Resident {
    /// Call it on the thread that will use the buffer: the first write decides the NUMA node.
    ///
    /// # Errors
    /// When the kernel will not lock that much memory.
    pub fn new(len: usize) -> Result<Self, NotLocked> {
        let mut bytes = vec![0u8; len];
        for b in bytes.iter_mut().step_by(4096) {
            // `vec![0; n]` maps zero pages, and an ordinary store of 0 could be removed.
            // SAFETY: `b` is a valid, exclusive reference.
            unsafe { std::ptr::write_volatile(b, 0) };
        }
        // SAFETY: the pointer and length describe `bytes`, which this value owns and never grows.
        if unsafe { libc::mlock(bytes.as_ptr().cast(), len) } != 0 {
            return Err(NotLocked(std::io::Error::last_os_error()));
        }
        Ok(Resident { bytes })
    }
    #[must_use]
    pub fn as_mut_slice(&mut self) -> &mut [u8] {
        &mut self.bytes
    }
}
impl Drop for Resident {
    fn drop(&mut self) {
        // SAFETY: the same range that `new` locked.
        unsafe { libc::munlock(self.bytes.as_ptr().cast(), self.bytes.len()) };
    }
}
