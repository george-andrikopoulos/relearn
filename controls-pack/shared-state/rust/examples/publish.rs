//! `strace -f -e trace=openat,fsync,rename target/debug/examples/publish DIR` shows the order of the calls.
use house_types::atomic_file::{Staged, write_marker};
use std::{io::Write, path::Path};

fn main() -> std::io::Result<()> {
    let dir = std::env::args()
        .nth(1)
        .ok_or(std::io::ErrorKind::InvalidInput)?;
    let mut f = Staged::create(&Path::new(&dir).join("data"))?;
    f.write_all(b"new")?;
    write_marker(&Path::new(&dir).join("CURRENT"), &f.sync()?.publish()?)?;
    Ok(())
}
