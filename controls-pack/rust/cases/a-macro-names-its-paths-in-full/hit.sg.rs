#[macro_export]
macro_rules! checked {
    ($e:expr) => {
        match $e {
            Ok(v) => v, //~ bare-name-in-a-macro
            Err(e) => return Err($crate::Error::from(e)), //~ bare-name-in-a-macro
        }
    };
}
