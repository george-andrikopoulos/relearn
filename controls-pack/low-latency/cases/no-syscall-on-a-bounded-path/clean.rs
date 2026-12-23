use hot_path::syscalls::assert_no_syscalls;
fn main() {
    let mut sum = 0u64;
    assert_no_syscalls(|| {
        for i in 0..1000 {
            sum += std::hint::black_box(i);
        }
    });
}
