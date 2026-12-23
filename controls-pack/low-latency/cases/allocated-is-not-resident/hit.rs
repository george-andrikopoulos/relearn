use hot_path::usage::assert_resident;
fn main() {
    let mut ring = vec![0u8; 64 << 20]; // allocated, and not one page of it is there
    assert_resident(|| ring.iter_mut().step_by(4096).for_each(|b| *b = 1));
    std::hint::black_box(ring);
}
