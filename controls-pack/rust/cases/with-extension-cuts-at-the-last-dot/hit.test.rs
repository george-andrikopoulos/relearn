//! fails: one path
use std::path::Path;
#[test]
fn two_versions_have_two_paths() { assert_ne!(Path::new("foo-1.2.1").with_extension("json"), Path::new("foo-1.2.2").with_extension("json"), "one path"); }
