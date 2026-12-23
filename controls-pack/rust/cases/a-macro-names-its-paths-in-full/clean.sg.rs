#[macro_export]
macro_rules! checked {
    ($e:expr) => {
        match $e {
            ::core::result::Result::Ok(v) => v,
            ::core::result::Result::Err(e) => return ::core::result::Result::Err($crate::Error::from(e)),
        }
    };
}
// not exported: it runs in this crate only
macro_rules! local { ($e:expr) => { Some($e) }; }
