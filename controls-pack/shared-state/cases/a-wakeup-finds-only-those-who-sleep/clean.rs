use {house_types::gate::Gate, std::{sync::Arc, thread}};
fn main() {
    let gate = Arc::new(Gate::new(false));
    let waker = { let gate = Arc::clone(&gate); thread::spawn(move || gate.change(|open| *open = true)) };
    gate.wait_for(|open| open.then_some(()));
    assert!(waker.join().is_ok());
}
