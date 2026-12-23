pub struct Options { pub port: Option<u16> }
pub fn connect(o: &Options) -> u16 {
    o.port.unwrap_or(443)
}
fn main() {
    let o = Options { port: None };
    assert_eq!((connect(&o), o.port), (443, None));
}
