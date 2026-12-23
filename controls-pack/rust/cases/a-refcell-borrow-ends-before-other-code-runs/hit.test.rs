//! fails: already
use std::cell::RefCell;
#[test]
fn a_handler_may_add_a_handler() {
    let list = RefCell::new(vec![1]);
    for _ in list.borrow().iter() { list.borrow_mut().push(2); }
}
