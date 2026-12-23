use hot_path::cores::{Cores, assert_cores_owned, pin_to, this_thread};
use std::{sync::mpsc, thread};
fn main() {
    // "an asynchronous library, so the hot core is not disturbed": its worker inherits this mask
    pin_to(&Cores::parse("0-1").expect("a list")).expect("the mask is allowed");
    let (stop, wait) = mpsc::sync_channel::<()>(0);
    let worker = thread::Builder::new().name("worker".into()).spawn(move || wait.recv()).expect("a thread");
    let hot = Cores::parse("2").expect("a list");
    pin_to(&hot).expect("the mask is allowed");
    assert_cores_owned(&hot, this_thread());
    drop(stop);
    let _ = worker.join();
}
