use std::path::{Path, PathBuf};
use folder_struct::{structure};
use folder_struct_tools::*;

structure!(pub mod test {
    ROOT = "";
    NEST = ROOT + "this";
    file: CAP = NEST + "and_then";
    A = ROOT + B;
    B = "Rest";
    ECT = "ect";
});


structure!(pub mod git {
    ROOT = ".git";
    HOOKS = ROOT+"hooks";
    INFO = ROOT+"info";

    LOGS = ROOT+"logs";
    LOG_REFS = LOGS+"refs";
    file: LOG_HEAD = LOGS+"HEAD";
});

structure!(pub mod git_refs {
    HEADS = "heads";
    file: HEADS_MASTER = HEADS+"master";
    file: HEADS_SUBTREE = HEADS+"subtree-";

    REMOTES = "remotes";
    TAGS = "tags";
});


// make_answer!(const BAT: &str = "3";);

// static C: &'static Path = Path::new("test/beans/them");

fn main() {
    let z = test::NEST;

    let mut a: Vec<FileOrFolder> = test::all_files().into_iter().map(|f| f.to_f_or_f()).collect::<Vec<::folder_struct_tools::FileOrFolder>>();
    let b: Vec<FileOrFolder> = test::all_folders().into_iter().map(|f| f.to_f_or_f()).collect::<Vec<::folder_struct_tools::FileOrFolder>>();
    a.extend(b);

    for p in a {
        let p: &Path = p.as_ref();
        println!("{:?}", p);
    }

    // let b = PathBuf::from("b");
    //
    // for path in test::all_paths().iter().chain(git::all_paths().iter()).chain(git_refs::all_paths().iter()) {
    //     println!("{:?}", path);
    // }
}