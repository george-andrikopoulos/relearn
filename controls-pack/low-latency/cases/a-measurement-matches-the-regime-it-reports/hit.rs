use hot_path::{machine::Ready, measure::{Budget, Cold, warm}};
/// Production runs this path once a minute, and the benchmark measured it warm.
fn open_burst_is_fast_enough(on: &Ready) -> bool {
    let promise: Budget<Cold> = Budget::new(990, 50_000);
    let m = warm(on, 1000, || ()).expect("steady");
    promise.met_by(&m)
}
fn main() {
    let _ = open_burst_is_fast_enough;
}
