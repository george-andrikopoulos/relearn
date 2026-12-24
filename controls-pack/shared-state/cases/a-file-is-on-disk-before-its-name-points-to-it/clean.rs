use house_types::atomic_file::{Staged, write_marker};
use std::{io::{self, Write}, path::Path};
fn save(dir: &Path) -> io::Result<()> {
    let mut f = Staged::create(&dir.join("data"))?;
    f.write_all(b"new")?;
    let published = f.sync()?.publish()?;
    write_marker(&dir.join("CURRENT"), &published)?;
    Ok(())
}
fn main() -> io::Result<()> {
    #[expect(clippy::disallowed_methods, reason = "a scratch folder; nothing is renamed out of it")]
    let dir = std::env::temp_dir().join(format!("ht-clean-{}", std::process::id()));
    std::fs::create_dir_all(&dir)?;
    save(&dir)?;
    std::fs::remove_dir_all(&dir)
}
