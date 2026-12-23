use held::bytes::{Reader, Short};
use std::num::NonZeroUsize;
/// # Errors
/// When the message is shorter than it says.
pub fn rows(message: &[u8]) -> Result<Vec<u32>, Short> {
    let mut reader = Reader::new(message);
    let count = usize::from(reader.u16()?);
    let mut rows = reader.room_for(count, NonZeroUsize::MIN.saturating_add(3))?;
    for _ in 0..count {
        rows.push(reader.u32()?);
    }
    Ok(rows)
}
