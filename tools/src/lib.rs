use std::{fs};
use std::path::{Path, PathBuf};
use std::ops::Deref;
use anyhow::{anyhow};

#[derive(Debug)]
pub enum FileOrFolder {
    File(&'static File),
    Folder(&'static Folder),
}
impl FileOrFolder {
    pub const fn path(&self) -> &'static Path {
        match self {
            FileOrFolder::File(s) => { s.path() }
            FileOrFolder::Folder(s) => { s.path() }
        }
    }
}

#[derive(Debug)]
#[repr(transparent)]
pub struct File(pub &'static Path);
impl File {
    pub const fn to_f_or_f(&'static self) -> FileOrFolder {
        FileOrFolder::File(self)
    }

    pub const fn path(&self) -> &'static Path { self.0 }

    /// returns the path to the file, creating any dirs required above it
    pub fn file_path(&self, root: impl AsRef<Path>) -> anyhow::Result<PathBuf> {
        let p = root.as_ref().join(self.as_ref());
        let upper = p.parent().ok_or(anyhow!("at root dir?"))?;
        if !upper.exists() { fs::create_dir_all(upper)?; }
        Ok(p)
    }
}

#[derive(Debug)]
#[repr(transparent)]
pub struct Folder(pub &'static Path);
impl Folder {
    pub const fn to_f_or_f(&'static self) -> FileOrFolder {
        FileOrFolder::Folder(self)
    }

    pub const fn path(&self) -> &'static Path { self.0 }

    /// returns dir relative to root, creating it if it's not there
    pub fn dir(&self, root: impl AsRef<Path>) -> std::io::Result<PathBuf> {
        let d = self.with_root(root);
        if !d.exists() {
            fs::create_dir_all(&d)?;
        }
        Ok(d)
    }
}

impl JointOps for File {}
impl JointOps for Folder {}

pub trait JointOps: AsRef<Path> {
    /// path relative to root, doesn't check if its valid
    fn with_root(&self, root: impl AsRef<Path>) -> PathBuf { root.as_ref().join(self.as_ref()) }

    /// return absolute path from root ie, root="test" path="yes/no returns C://system/test/yes/no, or unix variant
    /// uses 'dunce::canonicalize' to strip bloat at the same time
    /// creates the path if it doesn't exist
    fn absolute(&self, root: impl AsRef<Path>) -> anyhow::Result<PathBuf> {
        let p = root.as_ref().join(self.as_ref());
        if !p.exists() {
            fs::create_dir_all(&p)?;
        }
        Ok(dunce::canonicalize(p)?)
    }
}


impl Deref for File {
    type Target = Path;
    fn deref(&self) -> &Self::Target { self.0 }
}

impl Deref for Folder {
    type Target = Path;
    fn deref(&self) -> &Self::Target { self.0 }
}

impl Deref for FileOrFolder {
    type Target = Path;
    fn deref(&self) -> &Self::Target {
        self.path()
    }
}


impl AsRef<Path> for File { fn as_ref(&self) -> &Path { self.0 } }
impl AsRef<Path> for Folder { fn as_ref(&self) -> &Path { self.0 } }