//! `[R:a-measurement-matches-the-regime-it-reports]` A benchmark that will not run on a machine set up wrongly.
use crate::cores::Cores;
use std::{fs, path::Path};

/// Why this machine cannot produce the number. Each is a setting to change, or a host to leave.
#[derive(Debug, PartialEq, Eq)]
pub enum Unfit {
    DebugBuild,
    Governor(String),
    TurboOn,
    ClockSource(String),
    NotIsolated(usize),
    TickNotStopped(usize),
    SwapOn,
    ThpAlways,
    VirtualMachine,
    /// A file this check needs is not there: unknown is not fit.
    Unknown(&'static str),
}

/// Proof that `Ready::check` passed. `measure` asks for it, so no benchmark runs without the check.
#[derive(Debug)]
pub struct Ready {
    core: usize,
}

impl Ready {
    /// `root` is `/` in use, and a directory of samples in a test.
    ///
    /// # Errors
    /// Every setting that would make the number another machine's.
    pub fn check(root: &Path, core: usize) -> Result<Ready, Vec<Unfit>> {
        let mut bad = settings(root, core);
        if cfg!(debug_assertions) {
            bad.push(Unfit::DebugBuild);
        }
        if bad.is_empty() { Ok(Ready { core }) } else { Err(bad) }
    }
    #[must_use]
    pub fn core(&self) -> usize {
        self.core
    }
}

/// What is wrong with the machine. `Ready::check` adds the build.
#[must_use]
pub fn settings(root: &Path, core: usize) -> Vec<Unfit> {
    let read = |p: &str| fs::read_to_string(root.join(p)).ok().map(|s| s.trim().to_owned());
    let cpu = "sys/devices/system/cpu";
    let mut bad = Vec::new();
    match read(&format!("{cpu}/cpu{core}/cpufreq/scaling_governor")) {
        Some(g) if g == "performance" => {}
        Some(g) => bad.push(Unfit::Governor(g)),
        None => bad.push(Unfit::Unknown("scaling_governor")),
    }
    match (read(&format!("{cpu}/intel_pstate/no_turbo")), read(&format!("{cpu}/cpufreq/boost"))) {
        (Some(n), _) if n == "1" => {}
        (None, Some(b)) if b == "0" => {}
        (None, None) => bad.push(Unfit::Unknown("no_turbo or boost")),
        _ => bad.push(Unfit::TurboOn),
    }
    match read("sys/devices/system/clocksource/clocksource0/current_clocksource") {
        Some(c) if c == "tsc" || c == "arch_sys_counter" => {}
        Some(c) => bad.push(Unfit::ClockSource(c)),
        None => bad.push(Unfit::Unknown("current_clocksource")),
    }
    let has = |f: &str| read(&format!("{cpu}/{f}")).and_then(|s| Cores::parse(&s).ok()).is_some_and(|c| c.contains(core));
    if !has("isolated") {
        bad.push(Unfit::NotIsolated(core));
    }
    if !has("nohz_full") {
        bad.push(Unfit::TickNotStopped(core));
    }
    match read("proc/swaps") {
        Some(s) if s.lines().count() <= 1 => {}
        Some(_) => bad.push(Unfit::SwapOn),
        None => bad.push(Unfit::Unknown("/proc/swaps")),
    }
    if read("sys/kernel/mm/transparent_hugepage/enabled").is_some_and(|s| s.contains("[always]")) {
        bad.push(Unfit::ThpAlways);
    }
    match read("proc/cpuinfo") {
        Some(c) if c.contains(" hypervisor") => bad.push(Unfit::VirtualMachine),
        Some(_) => {}
        None => bad.push(Unfit::Unknown("/proc/cpuinfo")),
    }
    bad
}
