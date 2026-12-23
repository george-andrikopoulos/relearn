use house_types::reply::{NoAnswer, reply};
use std::time::Duration;
fn main() {
    let (to, waiter) = reply::<u8>();
    let ended = std::thread::spawn(move || {
        let job: Result<u8, ()> = Err(());
        let Ok(v) = job else { return }; // `to` goes, and that is the answer
        to.answer(v);
    });
    assert!(ended.join().is_ok());
    assert_eq!(waiter.wait(Duration::from_secs(5)), Err(NoAnswer::WorkerStopped));
}
