#![deny(clippy::disallowed_methods)]
use hot_path::cpu_slots::{CpuId, PerCpu, allowed};
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
fn main() {
    let table = PerCpu::new(|| AtomicU64::new(0)).expect("the list of possible CPUs");
    table[CpuId::now()].fetch_add(1, Relaxed);
    assert_eq!(table.iter().map(|n| n.load(Relaxed)).sum::<u64>(), 1);
    assert!(!allowed().expect("the mask").is_empty());
    // machines with gaps, and a text that is not a list
    for (possible, slots) in [("0,2-3", 4), ("6-7\n", 8), ("0", 1), ("0-7", 8)] {
        assert_eq!(PerCpu::for_possible(possible, || 0).expect("a list").slots(), slots);
    }
    assert!(PerCpu::for_possible("four", || 0).is_err() && PerCpu::for_possible("", || 0).is_err());
}
