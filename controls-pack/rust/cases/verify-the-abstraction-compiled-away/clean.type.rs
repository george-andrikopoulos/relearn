pub struct Miles(f64);
#[must_use]
pub const fn read(m: &Miles) -> f64 { m.0 }
const _: () = assert!(size_of::<Miles>() == size_of::<f64>());
