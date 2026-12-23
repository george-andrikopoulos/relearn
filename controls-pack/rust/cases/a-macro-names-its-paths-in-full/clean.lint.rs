#[non_exhaustive]
pub struct Receipt;
#[macro_export]
macro_rules! receipt {
    () => {
        $crate::Receipt
    };
}
