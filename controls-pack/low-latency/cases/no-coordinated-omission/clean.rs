#![deny(clippy::disallowed_methods)]
use hot_path::open_loop::{Recorder, Schedule};
use std::{num::NonZeroU32, thread::sleep, time::Duration};
/// One stall of 100 ms at 1000 requests a second is late for about 100 of them, not for one.
fn main() {
    let (mut s, mut r) = (Schedule::at(NonZeroU32::new(1000).expect("not zero")), Recorder::default());
    for i in 0..200 {
        let due = s.wait();
        if i == 20 {
            sleep(Duration::from_millis(100));
        }
        r.answered(due);
    }
    let (late, all) = r.over(Duration::from_millis(20));
    assert!((60..=130).contains(&late) && all == 200, "{late} of {all}");
}
