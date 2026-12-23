use std::rc::Rc;
pub struct Shared<T>(Rc<T>, *const T);
// SAFETY: wrong, two threads would change one count.
unsafe impl<T: Send> Send for Shared<T> {} //~ clippy::non_send_fields_in_send_ty
