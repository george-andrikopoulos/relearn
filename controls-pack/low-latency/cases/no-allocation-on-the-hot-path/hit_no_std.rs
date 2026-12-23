#![no_std]
#![forbid(unsafe_code)]
//! The hot path in a crate of its own, with no allocator to call.
pub fn encode(price: u64) -> Vec<u8> {
    price.to_le_bytes().to_vec()
}
