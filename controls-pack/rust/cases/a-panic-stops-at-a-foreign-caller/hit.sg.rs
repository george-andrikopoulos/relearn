pub extern "C" fn on_event(code: u32) -> u32 { //~ extern-fn-without-a-catch
    handler().event(code).unwrap()
}
#[unsafe(no_mangle)]
unsafe extern "system" fn first(items: *const Items) -> u32 { (*items)[0] } //~ extern-fn-without-a-catch
