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
    INFO = HOOKS+"info";
    BOOKS = HOOKS+"beans/tents/fen";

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
}