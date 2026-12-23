//! no: panic_bounds_check
#[unsafe(no_mangle)]
pub fn claimed(a: &[u32], b: &[u32]) -> u32 {
    a.iter().zip(b).fold(0, |sum, (a, b)| sum ^ (a & b))
}
