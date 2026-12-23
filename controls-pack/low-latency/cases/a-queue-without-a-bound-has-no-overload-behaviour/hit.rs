use hot_path::queue::bounded;
use std::num::NonZeroUsize;
fn main() {
    let _q = bounded::<u8>(NonZeroUsize::MIN); // what does it do when it is full?
}
