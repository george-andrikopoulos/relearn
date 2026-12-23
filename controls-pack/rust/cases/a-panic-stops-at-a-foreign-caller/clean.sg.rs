pub extern "C" fn on_event(code: u32) -> u32 {
    guard(FAILED, || handler().event(code).unwrap())
}
extern "C" fn version() -> u32 { 3 }
unsafe extern "C" { fn register(f: extern "C" fn(u32) -> u32); }
