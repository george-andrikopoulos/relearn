use {house_types::atomic_file::Staged, std::{io::Write, path::Path}};
pub fn save(target: &Path, text: &str) -> std::io::Result<()> {
    let mut f = Staged::create(target)?; // beside the target
    f.write_all(text.as_bytes())?;
    f.sync()?.publish().map(drop)
}
fn main() {}
