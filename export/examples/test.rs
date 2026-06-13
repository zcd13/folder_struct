use folder_struct::*;

structure!(pub mod test {
    ROOT = ".test";
    NEST = ROOT + "this";
    file: CAP = NEST + "and_then";
    A = ROOT + B;
    B = "Rest";
    ECT = "ect";
    RECURSIVE = "bloop"+NEST+A+B+ECT+NEST+A+B+ECT;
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


fn main() {
    // let z = test::NEST;

    // let mut a: Vec<FileOrFolder> = test::all_files().into_iter().map(|f| f.to_f_or_f()).collect::<Vec<::folder_struct_tools::FileOrFolder>>();
    // let b: Vec<FileOrFolder> = test::all_folders().into_iter().map(|f| f.to_f_or_f()).collect::<Vec<::folder_struct_tools::FileOrFolder>>();
    // a.extend(b);

    for p in test::all_paths() {
        let p = p.path();
        println!("{:?}", p);
    }
}