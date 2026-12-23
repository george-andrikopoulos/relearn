use hot_path::open_loop::Recorder;
use std::time::Instant;
fn main() {
    let mut r = Recorder::default();
    for _ in 0..3 {
        let sent = Instant::now(); // the generator waited for the last answer before it looked at the clock
        r.answered(sent);
    }
}
