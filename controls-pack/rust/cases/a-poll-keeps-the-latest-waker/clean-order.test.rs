// loom runs every order of the two threads. One lock for both.
use loom::{sync::{Arc, Mutex}, thread};
#[derive(Default)] struct S { ready: bool, waiter: bool, woken: bool }
fn park(s: &Mutex<S>) -> bool { let mut s = s.lock().unwrap(); s.waiter = !s.ready; s.waiter }
#[test]
fn no_wakeup_is_lost() {
    loom::model(|| {
        let s = Arc::new(Mutex::new(S::default()));
        let event = { let s = Arc::clone(&s); thread::spawn(move || { let mut s = s.lock().unwrap(); s.ready = true; s.woken = s.waiter; }) };
        let waits = park(&s);
        event.join().unwrap();
        assert!(!waits || s.lock().unwrap().woken, "sleeps for ever");
    });
}
