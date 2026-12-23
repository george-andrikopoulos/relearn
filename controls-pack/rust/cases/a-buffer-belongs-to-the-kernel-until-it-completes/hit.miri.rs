//! fails: Undefined Behavior
// "The kernel" is a raw pointer that is written to later.
struct Read<'a> { buffer: &'a mut Vec<u8> }
impl Read<'_> { fn start(&mut self) -> *mut u8 { self.buffer.as_mut_ptr() } }
#[test]
fn a_dropped_read_leaves_the_kernel_nothing_to_write_to() {
    let mut buffer = vec![0; 8];
    let kernel = Read { buffer: &mut buffer }.start();
    drop(buffer);
    unsafe { kernel.write(1) };
}
