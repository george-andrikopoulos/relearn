//~ want: E0423
use house_types::backoff::Delay;
use std::time::Duration;
fn main() {
    let _d = Delay(Duration::from_secs(3)); // the field is private
}
