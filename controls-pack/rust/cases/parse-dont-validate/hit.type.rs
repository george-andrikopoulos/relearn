use held::shapes::Port;
#[must_use]
pub fn listen() -> u16 {
    Port(80).get() //~ E0423
}
pub fn dial(port: Port) -> u16 {
    port.get()
}
#[must_use]
pub fn unchecked() -> u16 {
    dial(80) //~ E0308
}
