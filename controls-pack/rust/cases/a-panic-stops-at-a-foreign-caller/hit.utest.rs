//! fails: panic in a function that cannot unwind
extern "C" fn on_event(code: u32) -> u32 { u32::from([1_u8, 2][code as usize]) }
#[test]
fn the_host_survives() { assert_eq!(on_event(7), 99); }
