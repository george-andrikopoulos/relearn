use cap_std::{ambient_authority, fs::Dir};
fn read(workspace: &Dir, path: &str) -> std::io::Result<String> { workspace.read_to_string(path) }
fn main() -> std::io::Result<()> {
    let workspace = Dir::open_ambient_dir(".", ambient_authority())?;
    assert!(read(&workspace, "../x").is_err());
    Ok(())
}
