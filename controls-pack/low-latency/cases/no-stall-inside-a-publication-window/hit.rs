use hot_path::{cores::this_thread, publication::assert_producers_not_below};
use std::{sync::mpsc, thread};
fn main() {
    let (tell, told) = mpsc::sync_channel(0);
    let (stop, wait) = mpsc::sync_channel::<()>(0);
    let producer = thread::spawn(move || {
        // SAFETY: it changes this thread's own nice value.
        unsafe { libc::setpriority(libc::PRIO_PROCESS, 0, 10) };
        let _ = tell.send(this_thread());
        let _ = wait.recv();
    });
    assert_producers_not_below(this_thread(), &[told.recv().expect("the producer reports its id")]);
    drop(stop);
    let _ = producer.join();
}
