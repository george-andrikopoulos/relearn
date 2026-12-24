//~ want: clippy::disallowed_methods
fn read(root: &std::path::Path, path: &str) -> std::io::Result<String> {
    let full = root.join(path);
    if !full.starts_with(root) { return Err(std::io::ErrorKind::PermissionDenied.into()); }
    std::fs::read_to_string(full) // a link in `path` leads out
}
fn main() { let _ = read(".".as_ref(), "x"); }
