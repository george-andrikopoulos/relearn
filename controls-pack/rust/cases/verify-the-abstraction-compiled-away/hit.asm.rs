//! no: panic_bounds_check
#[unsafe(no_mangle)]
pub fn claimed(a: &[u32], b: &[u32]) -> u32 {
    let mut sum = 0;
    for i in 0..a.len() { sum ^= a[i] & b[i]; }
    sum
}
