#[macro_export]
macro_rules! color {
    ($c:ident, $r:expr) => {{
        use ::core::task::{Poll, Context};
        let picked = $crate::Color::from_rgb8($r, $crate::helper!($r));
        $crate::log::trace!("{}", picked);
        let top = u8::MAX;
        $c::pick(picked, top)
    }};
}
// not exported: it runs in this crate only
macro_rules! local { ($r:expr) => { Color::from_rgb8($r, helper!($r)) }; }
