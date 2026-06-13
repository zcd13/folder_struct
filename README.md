rust crate for defining file structures at compiletime with macros


```
structure!(pub mod git {
    ROOT = ".git";
    HOOKS = ROOT+"hooks";
    INFO = ROOT+"info";

    LOGS = ROOT+"logs";
    LOG_REFS = LOGS+"refs";
    file: LOG_HEAD = LOGS+"HEAD";
});

structure!(pub mod test {
    ROOT = ".test";
    NEST = ROOT + "this";
    file: CAP = NEST + "and_then";
    A = ROOT + B;
    B = "Rest";
    ECT = "ect";
    RECURSIVE = "bloop"+NEST+A+B+ECT+NEST+A+B+ECT;
});


returns 

".test"
".test\\this"
".test\\this\\and_then"
".test\\Rest"
"Rest"
"ect"
"bloop\\.test\\this\\.test\\Rest\\Rest\\ect\\.test\\this\\.test\\Rest\\Rest\\ect"
```
the created consts are &'static File or &'static Folder,
these types are transparent for Path and deref to Path so can be used 
interchangeably for most cases,

you can use `file.path()` or `folder.path()` to strip the information,
returns &'static Path 

each structure! also has the methods `all_paths()` and `all_folders()` and `all_files()`,