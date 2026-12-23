use std::cell::RefCell; //~ clippy::disallowed_types
pub struct Handlers(RefCell<Vec<fn()>>); //~ clippy::disallowed_types
impl Handlers {
    pub fn run(&self) {
        for f in self.0.borrow().iter() {
            f();
        }
    }
}
thread_local! { static SEEN: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) }; } //~ clippy::disallowed_types
