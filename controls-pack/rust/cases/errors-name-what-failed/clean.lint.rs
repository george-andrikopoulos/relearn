use std::num::ParseIntError;
#[derive(Debug, thiserror::Error)]
pub enum CountError {
    #[error("{text:?} is no count")]
    NotANumber { text: String, source: ParseIntError },
}
/// # Errors
/// When it is no number: with the text and the cause.
pub fn count(text: &str) -> Result<u64, CountError> {
    text.parse::<u64>().map_err(|source| CountError::NotANumber { text: text.to_owned(), source })
}
