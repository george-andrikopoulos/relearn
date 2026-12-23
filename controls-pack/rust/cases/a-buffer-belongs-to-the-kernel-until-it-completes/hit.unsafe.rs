use held_ffi::inflight::InFlight;
pub fn still_mine(mut buffer: Vec<u8>) {
    let id = InFlight::new().submit(buffer, |_id, _address, _len| Ok(()));
    drop(id);
    buffer.clear(); //~ E0382
}
pub fn lent(ring: &mut InFlight, buffer: &mut [u8]) {
    drop(ring.submit(buffer, |_id, _address, _len| Ok(()))); //~ E0308
}
