#[cfg(windows)]
pub fn json() {}
#[cfg(not(windows))]
pub fn json() {}
