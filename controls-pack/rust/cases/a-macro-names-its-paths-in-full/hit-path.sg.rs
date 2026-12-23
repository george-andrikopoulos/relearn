// After iced c0ca180, RustPython daaeb788, ndarray 82f5cb7 and ratatui 2e54d5e.
#[macro_export]
macro_rules! color {
    ($r:expr) => {{
        let picked = Color::from_rgb8($r, helper!($r)); //~ bare-name-in-a-macro
        log::trace!("{}", picked); //~ bare-name-in-a-macro
        picked
    }};
}
#[macro_export]
macro_rules! wait {
    ($e:expr) => { match $e { Poll::Ready(v) => v, Pending => return Pending } }; //~ bare-name-in-a-macro
}
