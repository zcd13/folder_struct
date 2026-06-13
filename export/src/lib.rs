#![doc = include_str!("../../README.md")]

pub use folder_struct_macros::*;
pub use folder_struct_tools::*;


#[cfg(doc)]
/// function attached to all structure! mods
pub const fn all_files() -> [&'static ::folder_struct_tools::File; 32] { panic!("Never ran") }

#[cfg(doc)]
/// function attached to all structure! mods
pub const fn all_folders() -> [&'static ::folder_struct_tools::Folder; 32] { panic!("Never ran") }

#[cfg(doc)]
/// function attached to all structure! mods, will be converted to returning a [&'static FileOrFolder] when I figure it out
pub fn all_paths() -> Vec<::folder_struct_tools::FileOrFolder> { panic!("Never ran") }