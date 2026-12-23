unsafe extern "C" {
    fn is_open(h: *mut c_void) -> bool; //~ bool-from-c
}
extern "C" fn on_change(open: bool) {} //~ bool-from-c
#[repr(C)]
struct Reply { ok: bool } //~ bool-from-c
