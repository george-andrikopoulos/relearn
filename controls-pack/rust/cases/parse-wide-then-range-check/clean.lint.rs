use held::numbers::{NumberError, parse_in};
/// # Errors
/// Says whether it is no number, or no port.
pub fn port(text: &str) -> Result<u16, NumberError> {
    parse_in(text, &(1..=u16::MAX))
}
