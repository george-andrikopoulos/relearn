unsafe extern "C" {
    fn is_open(h: *mut c_void) -> c_int;
}
extern "C" fn on_change(open: c_int) {}
#[repr(C)]
struct Reply { ok: u8 }
struct Inner { ok: bool }
