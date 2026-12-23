//~ want: E0594
pub struct Options { pub port: Option<u16> }
pub fn connect(o: &Options) -> u16 {
    o.port = Some(443); // the caller's own object
    443
}
fn main() {}
