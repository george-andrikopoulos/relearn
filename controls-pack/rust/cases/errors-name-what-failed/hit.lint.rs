/// # Errors
/// Never says which.
pub fn unit() -> Result<(), ()> { //~ clippy::result_unit_err
    Err(())
}
#[non_exhaustive]
pub struct Refused;
/// # Errors
/// Forgets why.
pub fn forgets(s: &str) -> Result<u32, Refused> {
    s.parse::<u32>().map_err(|_| Refused) //~ clippy::map_err_ignore
}
