//! `[R:a-cpu-number-is-not-below-the-cpu-count]` CPU numbers have gaps, so a table indexed by CPU has one slot for each
//! number that is possible, and a number read from the kernel is a type that indexes nothing else.
use std::{fs, io, ops::Index};

/// A CPU number that the kernel gave. It is not a `usize`, so it cannot index a table sized by a count.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct CpuId(usize);
impl CpuId {
    /// The CPU this thread ran on a moment ago. The thread may have moved since, so a slot found with it is shared.
    ///
    /// # Panics
    /// When the kernel has no `getcpu`, which no supported Linux lacks.
    #[must_use]
    #[allow(clippy::disallowed_methods, reason = "this is the type that the lint asks for")]
    pub fn now() -> Self {
        // SAFETY: sched_getcpu has no arguments.
        let n = unsafe { libc::sched_getcpu() };
        CpuId(usize::try_from(n).expect("the kernel gives the CPU number"))
    }
    /// The number, to print or to pin with.
    #[must_use]
    pub fn number(self) -> usize {
        self.0
    }
}

/// The kernel's list form, such as `0,2-3`: every number in it.
fn numbers(list: &str) -> io::Result<Vec<usize>> {
    let bad = || io::Error::new(io::ErrorKind::InvalidData, format!("not a CPU list: {list:?}"));
    let mut v = Vec::new();
    for part in list.trim().split(',') {
        let (a, b) = part.split_once('-').unwrap_or((part, part));
        let (a, b): (usize, usize) = (a.parse().map_err(|_| bad())?, b.parse().map_err(|_| bad())?);
        v.extend(a..=b);
    }
    if v.is_empty() { Err(bad()) } else { Ok(v) }
}

/// The CPUs this process may run on. Take the number of threads, and the CPUs to pin to, from here.
///
/// # Errors
/// When /proc cannot be read.
pub fn allowed() -> io::Result<Vec<CpuId>> {
    let status = fs::read_to_string("/proc/self/status")?;
    let list = status.lines().find_map(|l| l.strip_prefix("Cpus_allowed_list:"));
    let list = list.ok_or_else(|| io::Error::other("no Cpus_allowed_list in status"))?;
    Ok(numbers(list)?.into_iter().map(CpuId).collect())
}

/// One slot for each CPU number that this machine can have, online or not.
#[derive(Debug)]
pub struct PerCpu<T>(Box<[T]>);
impl<T> PerCpu<T> {
    /// # Errors
    /// When the list of possible CPUs cannot be read.
    pub fn new(slot: impl FnMut() -> T) -> io::Result<Self> {
        Self::for_possible(&fs::read_to_string("/sys/devices/system/cpu/possible")?, slot)
    }
    /// From the text of a `possible` file, so that a test can describe a machine with gaps.
    ///
    /// # Errors
    /// When the text is not a list of CPUs.
    pub fn for_possible(list: &str, mut slot: impl FnMut() -> T) -> io::Result<Self> {
        let last = numbers(list)?.into_iter().max().unwrap_or(0);
        Ok(PerCpu((0..=last).map(|_| slot()).collect()))
    }
    pub fn iter(&self) -> std::slice::Iter<'_, T> {
        self.0.iter()
    }
    #[must_use]
    pub fn slots(&self) -> usize {
        self.0.len()
    }
}
impl<T> Index<CpuId> for PerCpu<T> {
    type Output = T;
    fn index(&self, cpu: CpuId) -> &T {
        &self.0[cpu.0]
    }
}
impl<'a, T> IntoIterator for &'a PerCpu<T> {
    type Item = &'a T;
    type IntoIter = std::slice::Iter<'a, T>;
    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}
