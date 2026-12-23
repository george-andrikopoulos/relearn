pub struct Miles(f64, u8);
#[must_use]
pub fn read(m: &Miles) -> f64 { m.0.max(f64::from(m.1)) }
const _: () = assert!(size_of::<Miles>() == size_of::<f64>()); //~ E0080
