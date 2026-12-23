extern "C" fn on_event(code: u32) -> u32 { held_ffi::call::guard(99, || u32::from([1_u8, 2][code as usize])) }
#[test]
fn the_host_survives() { assert_eq!((on_event(1), on_event(7)), (2, 99)); }
