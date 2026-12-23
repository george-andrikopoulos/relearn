//! `[R:a-file-is-on-disk-before-its-name-points-to-it]`: write, sync, rename, sync the folder.
//! The rename exists only on a synced file, and only a [`Published`] can be named by a marker.
//!
//! ```
//! use {house_types::atomic_file::{Staged, write_marker}, std::io::Write};
//! # let dir = std::env::temp_dir().join(format!("fc-doc-{}", std::process::id()));
//! # std::fs::create_dir_all(&dir)?;
//! let mut f = Staged::create(&dir.join("data"))?;
//! f.write_all(b"new")?;
//! let published = f.sync()?.publish()?;
//! write_marker(&dir.join("CURRENT"), &published)?;
//! assert_eq!(std::fs::read(dir.join("data"))?, b"new");
//! # std::fs::remove_dir_all(&dir)?;
//! # Ok::<(), std::io::Error>(())
//! ```
//! Renaming before the sync does not compile:
//! ```compile_fail,E0599
//! # use house_types::atomic_file::Staged;
//! let f = Staged::create("data".as_ref())?;
//! f.publish()?; // no such method on Staged
//! # Ok::<(), std::io::Error>(())
//! ```
//! A second try after a failed sync does not compile either, because `sync` takes the file:
//! ```compile_fail,E0382
//! # use house_types::atomic_file::Staged;
//! let f = Staged::create("data".as_ref())?;
//! if f.sync().is_err() { f.sync()?; }
//! # Ok::<(), std::io::Error>(())
//! ```
//! Nor does a marker for a file whose name is not on the disk yet:
//! ```compile_fail,E0308
//! # use house_types::atomic_file::{Staged, write_marker};
//! let synced = Staged::create("data".as_ref())?.sync()?;
//! write_marker("CURRENT".as_ref(), &synced)?; // wants &Published
//! # Ok::<(), std::io::Error>(())
//! ```
use std::{
    ffi::OsString,
    fs::{self, File, OpenOptions},
    io::{self, Write},
    path::{Path, PathBuf},
};

/// The temporary file. Removed on drop unless it was published.
struct Temp {
    path: PathBuf,
    target: PathBuf,
    armed: bool,
}

impl Drop for Temp {
    fn drop(&mut self) {
        if self.armed {
            // Nothing refers to it, and a drop has nobody to tell.
            drop(fs::remove_file(&self.path));
        }
    }
}

/// Being written. It has no way to its final name.
#[must_use]
pub struct Staged {
    file: File, // before `temp`: Windows closes the file, then removes it
    temp: Temp,
}

/// Its content is on the disk.
#[must_use]
pub struct Synced {
    temp: Temp,
}

/// Its content and its name are on the disk.
#[derive(Debug)]
pub struct Published {
    path: PathBuf,
}

impl Staged {
    /// # Errors
    /// When the path names no file, or the temporary file exists or cannot be created.
    pub fn create(target: &Path) -> io::Result<Self> {
        let mut name = OsString::from(target.file_name().ok_or(io::ErrorKind::InvalidInput)?);
        name.push(format!(".{}.tmp", std::process::id()));
        let path = target.with_file_name(name);
        #[expect(
            clippy::disallowed_methods,
            reason = "a new temporary file, never the target"
        )]
        let file = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&path)?;
        Ok(Self {
            file,
            temp: Temp {
                path,
                target: target.to_owned(),
                armed: true,
            },
        })
    }

    /// # Errors
    /// When the sync fails. The file is gone then: write it again from the start.
    pub fn sync(self) -> io::Result<Synced> {
        self.file.sync_all()?;
        Ok(Synced { temp: self.temp })
    }
}

impl Write for Staged {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        self.file.write(buf)
    }
    fn flush(&mut self) -> io::Result<()> {
        self.file.flush()
    }
}

impl Synced {
    /// # Errors
    /// When the rename or the folder sync fails. After the second, the name may or may not survive.
    #[expect(
        clippy::disallowed_methods,
        reason = "the one place, between the two syncs"
    )]
    pub fn publish(mut self) -> io::Result<Published> {
        fs::rename(&self.temp.path, &self.temp.target)?;
        self.temp.armed = false;
        sync_folder(&self.temp.target)?;
        Ok(Published {
            path: std::mem::take(&mut self.temp.target),
        })
    }
}

impl Published {
    #[must_use]
    pub fn path(&self) -> &Path {
        &self.path
    }
}

/// Writes a marker that names `published`, with the same four steps.
///
/// # Errors
/// When any step fails.
pub fn write_marker(marker: &Path, published: &Published) -> io::Result<Published> {
    let mut f = Staged::create(marker)?;
    f.write_all(published.path.as_os_str().as_encoded_bytes())?;
    f.sync()?.publish()
}

fn sync_folder(target: &Path) -> io::Result<()> {
    let folder = target
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    open_folder(folder)?.sync_all()
}

#[cfg(not(windows))]
fn open_folder(folder: &Path) -> io::Result<File> {
    File::open(folder)
}

#[cfg(windows)]
#[expect(clippy::disallowed_methods, reason = "a folder, opened to sync it")]
fn open_folder(folder: &Path) -> io::Result<File> {
    use std::os::windows::fs::OpenOptionsExt;
    const FILE_FLAG_BACKUP_SEMANTICS: u32 = 0x0200_0000; // without it Windows does not open a folder
    OpenOptions::new()
        .write(true)
        .custom_flags(FILE_FLAG_BACKUP_SEMANTICS)
        .open(folder)
}
