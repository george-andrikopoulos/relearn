use std::io;
// A system call of three answers in one number: 0 failed, less than the room: written, else: needed. It also grows.
struct System { text: Vec<u16>, grows: usize }
impl System { fn get(&mut self, buffer: &mut [u16]) -> usize {
    if self.text.is_empty() { return 0; }
    if self.text.len() >= buffer.len() { let needs = self.text.len() + 1; self.text.extend(vec![7; self.grows]); self.grows = 0; return needs; }
    buffer[..self.text.len()].copy_from_slice(&self.text); self.text.len()
} }
fn read(system: &mut System, room: usize) -> io::Result<Vec<u16>> {
    held_ffi::call::ask(room, |buffer| match system.get(buffer) { 0 => held_ffi::call::Answer::Failed(io::Error::other("failed")), n if n < buffer.len() => held_ffi::call::Answer::Wrote(n), n => held_ffi::call::Answer::Needs(n) })
}
#[test]
fn every_answer_is_told_apart() {
    for len in 0..40 { for room in 0..40 { for grows in [0, 5] {
        let mut system = System { text: (1..=len).collect(), grows };
        let got = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| read(&mut system, room))).unwrap_or_else(|_| panic!("the length was not checked"));
        if len == 0 { assert!(got.is_err()); } else { assert_eq!(got.unwrap(), system.text, "the length was not checked"); }
    } } }
}
