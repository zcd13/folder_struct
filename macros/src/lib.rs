#![allow(warnings)]

extern crate proc_macro;

use proc_macro::TokenStream;
use proc_macro2::TokenStream as TokenStream2;
use proc_macro2::TokenTree;
use quote::{format_ident, quote, ToTokens};
use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use syn::parse::{Parse, ParseStream};
use syn::token::Token;
use syn::{parse2, Ident, ItemMod, LitStr, Token, Visibility};


enum IdentOrStr {
    Ident(Ident),
    Str(LitStr),
}
impl Parse for IdentOrStr {
    fn parse(input: ParseStream) -> Result<Self, syn::Error> {
        if input.peek(Ident) {
            let ident: Ident = input.parse()?;
            Ok(IdentOrStr::Ident(ident))
        } else if input.peek(LitStr) {
            let lit_str: LitStr = input.parse()?;
            Ok(IdentOrStr::Str(lit_str))
        } else {
            Err(input.error("Invalid syntax"))
        }
    }
}

enum FileFolder {
    File,
    Folder,
}

struct ModTents {
    file_folder: FileFolder,
    name: Ident,
    values: Vec<IdentOrStr>,
}
impl Parse for ModTents {
    fn parse(input: ParseStream) -> Result<Self, syn::Error> {
        let (file_folder, name): (FileFolder, Ident) = {
            if input.peek2(Token![:]) {
                let ty: Ident = input.parse()?;
                let _: Token![:] = input.parse()?;
                let name: Ident = input.parse()?;
                let _eq: Token![=] = input.parse()?;

                let file_folder = if ty == "file" {
                    FileFolder::File
                } else if ty == "folder" {
                    FileFolder::Folder
                } else {
                    return Err(input.error("Invalid type: can be file or folder"));
                };

                (file_folder, name)
            } else {
                let name: Ident = input.parse()?;
                let _eq: Token![=] = input.parse()?;
                (FileFolder::Folder, name)
            }
        };

        let mut values: Vec<IdentOrStr> = vec![];

        while !input.is_empty() {
            values.push(input.parse().expect("Failed to pass Ident or Str"));
            if input.peek(Token![+]) {
                let _: Token![+] = input.parse().expect("at +");
            }
        }

        Ok(Self {
            file_folder,
            name,
            values,
        })
    }
}


struct Lines {
    contents: Vec<proc_macro2::TokenStream>,
}
impl Parse for Lines {
    fn parse(input: ParseStream) -> Result<Self, syn::Error> {
        let mut out: Vec<Vec<TokenTree>> = vec![];
        while !input.is_empty() {
            let mut col = vec![];

            loop {
                if input.peek(Token![;]) {
                    let _: Token![;] = input.parse()?;
                    break;
                } else {
                    col.push(input.parse().expect("Missing semicolon ';'  "))
                }
            }

            out.push(col);
        }

        let mut true_out = vec![];
        for sub in out {
            true_out.push(quote! {
                #(#sub)*
            })
        }

        Ok(Self { contents: true_out })
    }
}

fn get_mod_content_stream(item_mod: &ItemMod) -> Option<TokenStream2> {
    if let Some((_brace, items)) = &item_mod.content {
        let mut stream = TokenStream2::new();
        for item in items {
            item.to_tokens(&mut stream);
        }
        Some(stream)
    } else {
        None
    }
}

#[proc_macro]
pub fn structure(item: TokenStream) -> TokenStream {
    let item = TokenStream2::from(item);

    struct ModDef {
        vis: Visibility,
        name: Ident,
        content: TokenStream2,
    }
    impl Parse for ModDef {
        fn parse(input: ParseStream) -> syn::Result<Self> {
            let vis: Visibility = input.parse()?;
            let _: Token![mod] = input.parse()?;
            let name: Ident = input.parse()?;

            let content;
            syn::braced!(content in input);

            let content_stream = content.parse::<TokenStream2>()?;

            Ok(Self {
                vis,
                name,
                content: content_stream,
            })
        }
    }

    let mod_def: ModDef = parse2(item).unwrap();

    let contents = mod_def.content;
    let vis = mod_def.vis;
    let name = mod_def.name;

    let lines: Lines = parse2(contents).unwrap();

    let mut mod_tents: Vec<ModTents> = vec![];

    for line in lines.contents {
        mod_tents.push(parse2(line).expect("Mod tents"))
    }

    fn inc_or_ins(hash: &mut HashMap<Ident, PathBuf>, id: &Ident, pth: &std::path::Path) {
        if let Some(v) = hash.get_mut(id) {
            v.push(pth);
        } else {
            hash.insert(id.clone(), pth.to_path_buf());
        }
    }
    let mut known: HashMap<Ident, PathBuf> = HashMap::new();

    let mut resolved_indices: HashSet<Ident> = HashSet::new();
    let upper_limit: usize = 1_000;
    let mut counter = 0;
    let len = mod_tents.len();

    loop {
        counter += 1;
        if counter >= upper_limit {
            panic!("Exceeded limit")
        };
        let mut prog = false;

        for t in mod_tents.iter_mut() {
            if resolved_indices.contains(&t.name) {
                continue;
            }

            if !t.values.is_empty() {
                if let IdentOrStr::Ident(i) = &t.values[0] {
                    if resolved_indices.contains(i) {
                        if let Some(path) = known.get(i) {
                            let p = path.clone();
                            inc_or_ins(&mut known, &t.name, &p);
                            t.values.remove(0);
                            prog = true;
                        }
                    }
                } else if let IdentOrStr::Str(s) = &t.values[0] {
                    inc_or_ins(&mut known, &t.name, &PathBuf::from(s.value()));
                    t.values.remove(0);
                    prog = true;
                }
            } else {
                // resolved
                if !known.contains_key(&t.name) {
                    known.insert(t.name.clone(), PathBuf::from(""));
                }
                resolved_indices.insert(t.name.clone());
                prog = true;
            }
        }

        if resolved_indices.len() == len {
            break;
        }
        if !prog {
            panic!("File structure is invalid and cannot be solved, make sure naming is correct and there are no circular dependency's")
        }
    }

    // normalize for os
    for path in known.values_mut() {
        *path = path.components().collect();
    }

    let reinit = known.into_iter()
        .map(|(ident, pth)| {
            match mod_tents.iter().find(|f| f.name == ident).unwrap().file_folder {
                FileFolder::File => (ident, ForF::File(pth)),
                FileFolder::Folder => (ident, ForF::Folder(pth)),
            }
        })
        .collect::<Vec<(Ident, ForF)>>();


    let mut folders: Vec<TokenStream2> = vec![];
    let mut folder_idents = vec![];
    let mut files: Vec<TokenStream2> = vec![];
    let mut file_idents = vec![];

    reinit
        .into_iter()
        .for_each(|(ident, p)| {
            match p {
                ForF::File(p) => {
                    let path = p.as_path();
                    let bytes: &[u8] = unsafe { std::mem::transmute(path) };
                    let byte_tokens = bytes.iter().map(|&b| quote!(#b));
                    let cnt = format_ident!("{ident}_TEMP_BYTES");
                    let r = quote! {
                        const #cnt: &'static [u8] = &[#(#byte_tokens),*];
                        #vis const #ident: &'static ::folder_struct_tools::File = unsafe {
                            & ::folder_struct_tools::File(&*(#cnt as *const [u8] as *const std::path::Path))
                        };
                    };

                    files.push(r);
                    file_idents.push(ident);
                    // (r, ident)
                },
                ForF::Folder(p) => {
                    let path = p.as_path();
                    let bytes: &[u8] = unsafe { std::mem::transmute(path) };
                    let byte_tokens = bytes.iter().map(|&b| quote!(#b));
                    let cnt = format_ident!("{ident}_TEMP_BYTES");
                    let r = quote! {
                        const #cnt: &'static [u8] = &[#(#byte_tokens),*];
                        #vis const #ident: &'static ::folder_struct_tools::Folder = unsafe {
                            & ::folder_struct_tools::Folder(&*(#cnt as *const [u8] as *const std::path::Path))
                        };
                    };

                    folders.push(r);
                    folder_idents.push(ident);
                    // (r, ident)
                }
            }
        });

    let folder_count = folders.len();
    let file_count = files.len();

    // todo make all_paths with 'static
    // let _ = folder_count + file_count;

    quote! {
        #vis mod #name {
            #(#folders)*
            #(#files)*

            #vis const fn all_files() -> [&'static ::folder_struct_tools::File; #file_count] { [#(#file_idents , )*] }
            #vis const fn all_folders() -> [&'static ::folder_struct_tools::Folder; #folder_count] { [#(#folder_idents , )*] }

            /// function is not &'static
            #vis fn all_paths() -> Vec<::folder_struct_tools::FileOrFolder> {
                let mut a = all_files().into_iter().map(|f| f.to_f_or_f()).collect::<Vec<::folder_struct_tools::FileOrFolder>>();
                let b = all_folders().into_iter().map(|f| f.to_f_or_f()).collect::<Vec<::folder_struct_tools::FileOrFolder>>();
                a.extend(b);
                a
            }
        }
    }
    .into()
}

enum ForF {
    File(PathBuf),
    Folder(PathBuf),
}
