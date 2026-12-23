use hot_path::syscalls::assert_no_syscalls;
fn main() {
    let mut sum = 0u64;
    assert_no_syscalls(|| {
        sum += 1;
        eprintln!("filled {sum}");
    });
}
