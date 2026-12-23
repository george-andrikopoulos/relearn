//! `[R:answer-the-requirement-at-its-layer]` "Nothing else runs on this core" is a claim about affinity masks,
//! so this reads the masks, whatever library was chosen.
use std::{fs, io};

/// The kernel's list form, such as `2-3,8`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Cores(Vec<usize>);
#[derive(Debug, PartialEq, Eq)]
pub struct NotACoreList;
impl Cores {
    /// # Errors
    /// When the text is not a list of cores.
    pub fn parse(s: &str) -> Result<Self, NotACoreList> {
        let mut v = Vec::new();
        for part in s.trim().split(',').filter(|p| !p.is_empty()) {
            let (a, b) = part.split_once('-').unwrap_or((part, part));
            let (a, b): (usize, usize) = (a.parse().map_err(|_| NotACoreList)?, b.parse().map_err(|_| NotACoreList)?);
            v.extend(a..=b);
        }
        Ok(Cores(v))
    }
    #[must_use]
    pub fn contains(&self, core: usize) -> bool {
        self.0.contains(&core)
    }
}

/// Another thread of this process that the scheduler may put on a protected core.
#[derive(Debug, PartialEq, Eq)]
pub struct Intruder {
    thread: String,
    core: usize,
}

/// Lists every thread of this process, except `owner`, whose mask holds a protected core. Call it after every
/// library has started its threads: an `io_uring` worker or a runtime's pool inherits the mask of its creator.
///
/// # Errors
/// When /proc cannot be read, which is never an empty list.
pub fn intruders(protected: &Cores, owner: libc::pid_t) -> io::Result<Vec<Intruder>> {
    let mut found = Vec::new();
    for task in fs::read_dir("/proc/self/task")? {
        let dir = task?.path();
        if dir.file_name().and_then(|n| n.to_str()).and_then(|n| n.parse().ok()) == Some(owner) {
            continue;
        }
        // A thread can end between the two reads.
        let Ok(status) = fs::read_to_string(dir.join("status")) else { continue };
        let field = |k: &str| status.lines().find_map(|l| l.strip_prefix(k)).map(str::trim);
        let mask = field("Cpus_allowed_list:").and_then(|m| Cores::parse(m).ok());
        let mask = mask.ok_or_else(|| io::Error::other("no Cpus_allowed_list in status"))?;
        let name = field("Name:").unwrap_or("?");
        found.extend(protected.0.iter().filter(|c| mask.contains(**c)).map(|c| Intruder { thread: name.to_owned(), core: *c }));
    }
    Ok(found)
}

/// # Panics
/// When a thread other than `owner` may run on a protected core.
pub fn assert_cores_owned(protected: &Cores, owner: libc::pid_t) {
    let found = intruders(protected, owner).expect("/proc/self/task must be readable");
    assert!(found.is_empty(), "threads that may run on a protected core: {found:?}");
}

/// The calling thread's id.
#[must_use]
pub fn this_thread() -> libc::pid_t {
    // SAFETY: gettid has no arguments and cannot fail.
    unsafe { libc::gettid() }
}

/// Pins the calling thread to one list of cores. A thread started later inherits it.
///
/// # Errors
/// When the kernel refuses the mask.
pub fn pin_to(cores: &Cores) -> io::Result<()> {
    // SAFETY: a zeroed cpu_set_t is the empty set, and the call only reads it.
    let r = unsafe {
        let mut set: libc::cpu_set_t = std::mem::zeroed();
        for c in cores.0.iter().filter(|c| **c < libc::CPU_SETSIZE as usize) {
            libc::CPU_SET(*c, &mut set);
        }
        libc::sched_setaffinity(0, size_of::<libc::cpu_set_t>(), &set)
    };
    if r == 0 { Ok(()) } else { Err(io::Error::last_os_error()) }
}
