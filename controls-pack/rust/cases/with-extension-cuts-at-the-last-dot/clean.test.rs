use std::path::Path;
#[test]
fn two_versions_have_two_paths() { assert_ne!(Path::new("foo-1.2.1").with_added_extension("json"), Path::new("foo-1.2.2").with_added_extension("json")); }
