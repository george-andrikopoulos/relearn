#![allow(dead_code, unused_imports)]
use hot_path::{lines::Padded, separate_lines};
use std::sync::atomic::AtomicUsize;
struct Ring {
    head: AtomicUsize, // the consumer writes it
    tail: AtomicUsize, // the producers write it
}
separate_lines!(Ring: head, tail);
fn main() {}
