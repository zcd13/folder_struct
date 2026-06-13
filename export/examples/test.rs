use std::{env, fs};
use folder_struct::*;

structure!(pub mod test {
    ROOT = ".test";
    NEST = ROOT / "this";
    file: CAP = NEST / "and_then";
    A = ROOT / B;
    B = "Rest";
    ECT = "ect";
    RECURSIVE = "bloop"/NEST/A/B/ECT/NEST/A/B/ECT;
});


structure!(pub mod git {
    ROOT = ".git";
    HOOKS = ROOT/"hooks";
    INFO = HOOKS/"info";
    BOOKS = HOOKS/"beans/tents/fen";

    LOGS = ROOT/"logs";
    LOG_REFS = LOGS/"refs";
    file: LOG_HEAD = LOGS/"HEAD";
});

structure!(pub mod git_refs {
    HEADS = "heads";
    SUB_HEADS = HEADS/"test/other";
    file: HEADS_MASTER = SUB_HEADS/"master";
    file: HEADS_SUBTREE = SUB_HEADS/"subtree-";

    REMOTES = SUB_HEADS/"remotes";
    TAGS = "tags";
});


fn main() {
    for p in test::all_paths() {
        let p = p.path();
        println!("{:?}", p);
    }
    for p in git::all_folders() {
        let p = p.path();
        println!("{:?}", p);
    }
    for p in git_refs::all_files() {
        let p = p.path();
        println!("{:?}", p);
    }


    {
        use git_refs::*;

        let root = env::temp_dir().join("folder_struct_test");
        println!("{:#?}", REMOTES.absolute(&root));

        // create dir if !exist
        let _ = REMOTES.dir(&root).unwrap();

        // create path up to HEADS_MASTER and create / overwrite
        fs::write(HEADS_MASTER.file_path(&root).unwrap(), b"bogus contents").unwrap();

        fs::remove_dir_all(&root).unwrap();

        println!("Finished");
    }
}