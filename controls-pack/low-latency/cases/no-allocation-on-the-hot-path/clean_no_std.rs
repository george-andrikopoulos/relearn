#![no_std]
#![forbid(unsafe_code)]
pub fn encode(price: u64, out: &mut [u8; 8]) {
    out.copy_from_slice(&price.to_le_bytes());
}
