

use std::path::{Path, PathBuf};
use std::ops::Deref;

pub enum ForF {
    File(PathBuf),
    Folder(PathBuf),
}

#[derive(Debug)]
pub enum FileOrFolder {
    File(&'static File),
    Folder(&'static Folder),
}

#[derive(Debug)]
#[repr(transparent)]
pub struct File(pub &'static Path);
impl File {
    pub const fn to_f_or_f(&'static self) -> FileOrFolder {
        FileOrFolder::File(self)
    }
}

#[derive(Debug)]
#[repr(transparent)]
pub struct Folder(pub &'static Path);
impl Folder {
    pub const fn to_f_or_f(&'static self) -> FileOrFolder {
        FileOrFolder::Folder(self)
    }
}


impl Deref for File {
    type Target = Path;
    fn deref(&self) -> &Self::Target { &self.0 }
}

impl Deref for Folder {
    type Target = Path;
    fn deref(&self) -> &Self::Target { &self.0 }
}

impl Deref for FileOrFolder {
    type Target = Path;
    fn deref(&self) -> &Self::Target {
        match &self {
            FileOrFolder::File(f) => f.deref(),
            FileOrFolder::Folder(f) => f.deref(),
        }
    }
}


impl AsRef<Path> for File { fn as_ref(&self) -> &Path { &self.0 } }
impl AsRef<Path> for Folder { fn as_ref(&self) -> &Path { &self.0 } }