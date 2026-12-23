// After sqlx 4161768c and qdrant 68355523c: a count from the message made the allocation.
use std::collections::{BinaryHeap, HashMap, HashSet, VecDeque};
#[must_use]
pub fn columns(count: usize) -> HashMap<String, usize> { HashMap::with_capacity(count) } //~ clippy::disallowed_methods
#[must_use]
pub fn points(count: usize) -> HashSet<u64> { HashSet::with_capacity(count) } //~ clippy::disallowed_methods
#[must_use]
pub fn queue(count: usize) -> VecDeque<u8> { VecDeque::with_capacity(count) } //~ clippy::disallowed_methods
#[must_use]
pub fn heap(count: usize) -> BinaryHeap<u8> { BinaryHeap::with_capacity(count) } //~ clippy::disallowed_methods
