#![allow(static_mut_refs)]

use crate::vhl::outputs;

use std::env;
use std::fs;
use std::path::Path;

static mut USED_BUILTIN_FNS: Vec<String> = Vec::new();

pub fn get_builtin_path() -> Option<String> {
    let builtin_path: String;

    match env::var("VINTAGECC_BUILTINS_PATH") {
        Ok(bpath) => {
            builtin_path = bpath.to_string();
        }
        Err(_) => {
            builtin_path = "builtin".to_string();
        }
    }

    if !Path::new(&builtin_path).exists() {
        println!(
            "ERROR: Built-in source path `{}` does not exist.",
            builtin_path
        );
        println!(" ... Consider setting envvar `VINTAGECC_BUILTINS_PATH`.");
        return None;
    }

    return Some(builtin_path);
}

fn get_fn_lines(fnname: &str) -> Option<Vec<String>> {
    //------------------------------------------------------------------------//
    // Get list of other built-in functions required for this one.            //
    //------------------------------------------------------------------------//
    let mut fn_lines: Vec<String> = Vec::new();
    let fpath: String;

    match get_builtin_path() {
        Some(bpath) => {
            fpath = format!("{}/vll/{}.vll", bpath, fnname);
        }
        None => {
            return None;
        }
    }

    if !Path::new(&fpath).exists() {
        println!("ERROR: Built-in source file `{}` does not exist.", fpath);
        return None;
    }

    let contents = fs::read_to_string(&fpath).unwrap();
    let lines = contents.lines();

    for line in lines {
        fn_lines.push(line.to_string());
    }

    return Some(fn_lines);
}

pub fn mark_as_used(fnname: &str) {
    let fnname_cpy: String = fnname.to_string();

    unsafe {
        if !USED_BUILTIN_FNS.contains(&fnname_cpy) {
            USED_BUILTIN_FNS.push(fnname_cpy);
        }
    }
}

pub fn process() -> bool {
    unsafe {
        USED_BUILTIN_FNS.sort();

        for fn_name in USED_BUILTIN_FNS.iter() {
            match get_fn_lines(&fn_name) {
                Some(lines) => {
                    for ln in lines {
                        outputs::lines_builtin_push(&ln);
                    }
                    outputs::lines_builtin_push("");
                }
                None => {
                    // error case...
                    return true;
                }
            }
        }
    }
    return false;
}
