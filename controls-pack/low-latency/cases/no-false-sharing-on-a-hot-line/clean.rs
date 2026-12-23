#![allow(dead_code, unused_imports)]
use hot_path::{lines::Padded, separate_lines};
use std::sync::atomic::AtomicUsize;
struct Ring {
    head: Padded<AtomicUsize>, // the consumer writes it
    tail: Padded<AtomicUsize>, // the producers write it
}
separate_lines!(Ring: head, tail);
fn main() {}
