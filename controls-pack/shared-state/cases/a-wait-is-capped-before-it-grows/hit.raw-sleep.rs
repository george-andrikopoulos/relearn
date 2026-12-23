//~ want: clippy::disallowed_methods
use std::time::Duration;
fn main() {
    std::thread::sleep(Duration::from_millis(1));
}
