//~ conf: money
use house_types::money::{Money, MoneyError};
use std::num::NonZeroU32;
fn main() -> Result<(), MoneyError> {
    let total: Money = "10.00".parse()?;
    let parts = total.split(NonZeroU32::MIN.saturating_add(2));
    assert_eq!(parts.iter().map(ToString::to_string).collect::<Vec<_>>(), ["3.34", "3.33", "3.33"]);
    Ok(())
}
