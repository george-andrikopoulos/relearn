use held::{numbers::NumberError, shapes::Port};
#[must_use]
pub const fn dial(port: Port) -> u16 {
    port.get()
}
/// # Errors
/// When the text is no port.
pub fn start(text: &str) -> Result<u16, NumberError> {
    Port::parse(text).map(dial)
}
