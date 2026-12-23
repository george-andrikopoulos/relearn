//~ want: E0599
use house_types::atomic_file::Staged;
use std::{io::{self, Write}, path::Path};
fn main() -> io::Result<()> {
    let mut f = Staged::create(Path::new("data"))?;
    f.write_all(b"new")?;
    f.publish()?; // no sync, so no such method
    Ok(())
}
