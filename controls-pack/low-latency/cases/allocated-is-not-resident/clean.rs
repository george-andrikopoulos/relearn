use hot_path::usage::{Resident, assert_resident};
fn main() {
    let mut ring = Resident::new(1 << 20).expect("RLIMIT_MEMLOCK allows a megabyte");
    assert_resident(|| ring.as_mut_slice().iter_mut().step_by(4096).for_each(|b| *b = 1));
}
