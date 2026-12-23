//! `[R:no-syscall-on-a-bounded-path]` Runs a closure in a child that dies on its first system call.

const LOAD: u16 = (libc::BPF_LD | libc::BPF_W | libc::BPF_ABS) as u16;
const JEQ: u16 = (libc::BPF_JMP | libc::BPF_JEQ | libc::BPF_K) as u16;
/// `AUDIT_ARCH_*`: a number means another call in another ABI, so the filter tests this first.
#[cfg(target_arch = "x86_64")]
const ARCH: u32 = 0xC000_003E;
#[cfg(target_arch = "aarch64")]
const ARCH: u32 = 0xC000_00B7;
const RET: u16 = (libc::BPF_RET | libc::BPF_K) as u16;

/// Panics if `f` entered the kernel. A clock read through the vDSO does not; a page fault is not seen
/// (`usage::assert_resident` sees it). `f` runs in a forked child, so its effects do not come back.
/// Prepare everything `f` needs before the call. Run `strace -f` to learn which call it was.
pub fn assert_no_syscalls(f: impl FnOnce()) {
    let one = |code, jt, jf, k| libc::sock_filter { code, jt, jf, k };
    let mut prog = [
        one(LOAD, 0, 0, 4), // seccomp_data.arch
        one(JEQ, 0, 2, ARCH),
        one(LOAD, 0, 0, 0), // seccomp_data.nr
        one(JEQ, 1, 0, libc::SYS_exit_group as u32),
        one(RET, 0, 0, libc::SECCOMP_RET_KILL_PROCESS),
        one(RET, 0, 0, libc::SECCOMP_RET_ALLOW),
    ];
    let filter = libc::sock_fprog { len: prog.len() as u16, filter: prog.as_mut_ptr() };
    // SAFETY: the child runs only prctl, `f` and exit_group on its one thread; the filter outlives the call.
    let pid = unsafe { libc::fork() };
    assert!(pid >= 0, "fork failed");
    if pid == 0 {
        // SAFETY: as above.
        unsafe {
            if libc::prctl(libc::PR_SET_NO_NEW_PRIVS, 1, 0, 0, 0) != 0
                || libc::prctl(libc::PR_SET_SECCOMP, libc::SECCOMP_MODE_FILTER, &filter) != 0
            {
                libc::_exit(97);
            }
        }
        f();
        // SAFETY: exit_group is the one call the filter allows, and it does not return.
        unsafe { libc::syscall(libc::SYS_exit_group, 0) };
    }
    let mut status = 0;
    // SAFETY: `pid` is this process's child, and `status` is a valid place for the result.
    assert!(unsafe { libc::waitpid(pid, &mut status, 0) } == pid, "waitpid failed");
    assert!(!(libc::WIFEXITED(status) && libc::WEXITSTATUS(status) == 97), "seccomp is not available here");
    assert!(!(libc::WIFSIGNALED(status) && libc::WTERMSIG(status) == libc::SIGSYS), "the bounded path made a system call");
    assert!(libc::WIFEXITED(status) && libc::WEXITSTATUS(status) == 0, "the bounded path ended with status {status:#x}");
}
