use std::env;
use std::fs;
use std::path::Path;

use crate::runconfig;

use crate::vll::line_part::LinePart;

use crate::vll::builtins;
use crate::vll::outputs;
use crate::vll::process_append;
use crate::vll::process_arr16;
use crate::vll::process_arr8;
use crate::vll::process_bitwise_and;
use crate::vll::process_bitwise_or;
use crate::vll::process_bitwise_xor;
use crate::vll::process_break;
use crate::vll::process_call;
use crate::vll::process_clone;
use crate::vll::process_close;
use crate::vll::process_continue;
use crate::vll::process_copy;
use crate::vll::process_decrement;
use crate::vll::process_else;
use crate::vll::process_endif;
use crate::vll::process_endloop;
use crate::vll::process_equals;
use crate::vll::process_equals_not;
use crate::vll::process_eval_eq;
use crate::vll::process_eval_gt;
use crate::vll::process_eval_gteq;
use crate::vll::process_eval_logi_and;
use crate::vll::process_eval_lt;
use crate::vll::process_eval_lteq;
use crate::vll::process_eval_neq;
use crate::vll::process_eval_nzero;
use crate::vll::process_fn;
use crate::vll::process_get_alloc;
use crate::vll::process_get_length;
use crate::vll::process_global;
use crate::vll::process_goto;
use crate::vll::process_if;
use crate::vll::process_ifnot;
use crate::vll::process_increment;
use crate::vll::process_label;
use crate::vll::process_lang_asm;
use crate::vll::process_loop;
use crate::vll::process_lshift;
use crate::vll::process_minus_equals;
use crate::vll::process_modulus_equals;
use crate::vll::process_open;
use crate::vll::process_panic;
use crate::vll::process_plus_equals;
use crate::vll::process_print;
use crate::vll::process_ptr;
use crate::vll::process_ref;
use crate::vll::process_return;
use crate::vll::process_rshift;
use crate::vll::process_set_length;
use crate::vll::process_setout;
use crate::vll::process_setup;
use crate::vll::process_shutdown;
use crate::vll::process_slice;
use crate::vll::process_traceback;
use crate::vll::process_typeconv;
use crate::vll::process_var;

fn show_usage() {
    println!("Usage: vintagecc [--target=] FILE");
    println!();
}

fn load_source_file(fpath: &str) -> Option<String> {
    if !Path::new(fpath).exists() {
        println!("ERROR: Source file `{}` does not exist.", fpath);
        return None;
    }

    if fpath.ends_with(".vll") {
        let stop = fpath.len() - 4;
        let outpath = format!("{}.s", &fpath[0..stop]);
        outputs::set_output_filename(&outpath);
    }

    let contents = fs::read_to_string(&fpath).unwrap();

    return Some(contents);
}

fn line_is_blank(line: &str) -> bool {
    if line.trim().len() == 0 {
        return true;
    }
    return false;
}

fn line_is_comment(line: &str) -> bool {
    let s = line.trim();
    if s.len() == 0 {
        return false;
    }

    if s.chars().nth(0) == Some('#') {
        return true;
    }
    return false;
}

fn line_get_first(ln_no: u64, line: &str) -> LinePart {
    let mut next: String = "".to_string();
    let mut rem: String = "".to_string();
    let mut first: bool = true;
    let mut leading: bool = true;
    let part: LinePart;

    let trimmed = line.trim();

    for c in trimmed.chars() {
        if first {
            // read in first word of line; stop on whitespace
            if c == ' ' || c == '\t' {
                first = false;
                continue;
            }
            next = format!("{}{}", next, c);
        } else if leading {
            // skip over whitespace between next and remainder
            if c == ' ' || c == '\t' {
                continue;
            }
            rem = format!("{}", c);
            leading = false
        } else {
            rem = format!("{}{}", rem, c);
        }
    }

    part = LinePart { ln_no, next, rem };
    return part;
}

// returns true if it exits for an abnormal reason
fn process_source(s: String, is_final: bool) -> bool {
    let lines = s.lines();
    let mut ln_no: u64 = 0;
    let mut next: LinePart;

    for line in lines {
        ln_no += 1;

        // println!("[{}]: `{}`", ln_no, &line);

        if line_is_blank(&line) {
            continue;
        }
        if line_is_comment(&line) {
            continue;
        }

        next = line_get_first(ln_no, line);

        if next.is_append() {
            if process_append::now(next) {
                return true;
            }
            continue;
        }
        if next.is_arr8() {
            if process_arr8::now(next) {
                return true;
            }
            continue;
        }
        if next.is_arr16() {
            if process_arr16::now(next) {
                return true;
            }
            continue;
        }
        if next.is_bitwise_and() {
            if process_bitwise_and::now(next) {
                return true;
            }
            continue;
        }
        if next.is_bitwise_or() {
            if process_bitwise_or::now(next) {
                return true;
            }
            continue;
        }
        if next.is_bitwise_xor() {
            if process_bitwise_xor::now(next) {
                return true;
            }
            continue;
        }
        if next.is_break() {
            if process_break::now(next) {
                return true;
            }
            continue;
        }
        if next.is_call() {
            if process_call::now(next) {
                return true;
            }
            continue;
        }
        if next.is_clone() {
            if process_clone::now(next) {
                return true;
            }
            continue;
        }
        if next.is_close() {
            if process_close::now(next) {
                return true;
            }
            continue;
        }
        if next.is_continue() {
            if process_continue::now(next) {
                return true;
            }
            continue;
        }
        if next.is_copy() {
            if process_copy::now(next) {
                return true;
            }
            continue;
        }
        if next.is_decrement() {
            if process_decrement::now(next) {
                return true;
            }
            continue;
        }
        if next.is_else() {
            if process_else::now(next) {
                return true;
            }
            continue;
        }
        if next.is_endfn() {
            outputs::set_active_fn("");
            // println!("  ^^^^^ endfn");
            continue;
        }
        if next.is_endglobal() {
            outputs::set_active_global_blk("");
            continue;
        }
        if next.is_endif() {
            if process_endif::now(next) {
                return true;
            }
            continue;
        }
        if next.is_endloop() {
            if process_endloop::now(next) {
                return true;
            }
            continue;
        }
        if next.is_eval_eq() {
            if process_eval_eq::now(next) {
                return true;
            }
            continue;
        }
        if next.is_eval_neq() {
            if process_eval_neq::now(next) {
                return true;
            }
            continue;
        }
        if next.is_eval_logi_and() {
            if process_eval_logi_and::now(next) {
                return true;
            }
            continue;
        }
        if next.is_eval_lt() {
            if process_eval_lt::now(next) {
                return true;
            }
            continue;
        }
        if next.is_eval_lteq() {
            if process_eval_lteq::now(next) {
                return true;
            }
            continue;
        }
        if next.is_eval_gteq() {
            if process_eval_gteq::now(next) {
                return true;
            }
            continue;
        }
        if next.is_eval_gt() {
            if process_eval_gt::now(next) {
                return true;
            }
            continue;
        }
        if next.is_eval_nzero() {
            if process_eval_nzero::now(next) {
                return true;
            }
            continue;
        }
        if next.is_equals() {
            if process_equals::now(next) {
                return true;
            }
            continue;
        }
        if next.is_equals_not() {
            if process_equals_not::now(next) {
                return true;
            }
            continue;
        }
        if next.is_fn() {
            if process_fn::now(next) {
                return true;
            }
            continue;
        }
        if next.is_get_alloc() {
            if process_get_alloc::now(next) {
                return true;
            }
            continue;
        }
        if next.is_get_length() {
            if process_get_length::now(next) {
                return true;
            }
            continue;
        }
        if next.is_global() {
            if process_global::now(next) {
                return true;
            }
            continue;
        }
        if next.is_goto() {
            if process_goto::now(next) {
                return true;
            }
            continue;
        }
        if next.is_if() {
            if process_if::now(next) {
                return true;
            }
            continue;
        }
        if next.is_ifnot() {
            if process_ifnot::now(next) {
                return true;
            }
            continue;
        }
        if next.is_increment() {
            if process_increment::now(next) {
                return true;
            }
            continue;
        }
        if next.is_label() {
            if process_label::now(next) {
                return true;
            }
            continue;
        }
        if next.is_lang_asm() {
            if process_lang_asm::now(next) {
                return true;
            }
            continue;
        }
        if next.is_loop() {
            if process_loop::now(next) {
                return true;
            }
            continue;
        }
        if next.is_lshift() {
            if process_lshift::now(next) {
                return true;
            }
            continue;
        }
        if next.is_minus_equals() {
            if process_minus_equals::now(next) {
                return true;
            }
            continue;
        }
        if next.is_modulus_equals() {
            if process_modulus_equals::now(next) {
                return true;
            }
            continue;
        }
        if next.is_open() {
            if process_open::now(next) {
                return true;
            }
            continue;
        }
        if next.is_panic() {
            if process_panic::now(next) {
                return true;
            }
            continue;
        }
        if next.is_plus_equals() {
            if process_plus_equals::now(next) {
                return true;
            }
            continue;
        }
        if next.is_print() {
            if process_print::now(next) {
                return true;
            }
            continue;
        }
        if next.is_ptr() {
            if process_ptr::now(next) {
                return true;
            }
            continue;
        }
        if next.is_ref() {
            if process_ref::now(next) {
                return true;
            }
            continue;
        }
        if next.is_return() {
            if process_return::now(next) {
                return true;
            }
            continue;
        }
        if next.is_rshift() {
            if process_rshift::now(next) {
                return true;
            }
            continue;
        }
        if next.is_set_length() {
            if process_set_length::now(next) {
                return true;
            }
            continue;
        }
        if next.is_setout() {
            if process_setout::now(next) {
                return true;
            }
            continue;
        }
        if next.is_setup() {
            if process_setup::now(next) {
                return true;
            }
            continue;
        }
        if next.is_shutdown() {
            if process_shutdown::now(next) {
                return true;
            }
            continue;
        }
        if next.is_slice() {
            if process_slice::now(next) {
                return true;
            }
            continue;
        }
        if next.is_traceback() {
            if process_traceback::now(next) {
                return true;
            }
            continue;
        }
        if next.is_typeconv() {
            if process_typeconv::now(next) {
                return true;
            }
            continue;
        }
        if next.is_var() {
            if process_var::now(next) {
                return true;
            }
            continue;
        }

        println!("!!![UNHANDLED] {}: {}", ln_no, line);
    }

    if is_final {
        builtins::mark_required();
        if builtins::process() {
            return true;
        }

        if outputs::process() {
            return true;
        }
        outputs::write();
    }

    return false;
}

pub fn process_vll(cfg: runconfig::RunCfg, is_final: bool) -> bool {
    let args: Vec<_> = env::args().collect();
    let source: Option<String>;

    if args.len() == 1 {
        show_usage();
        return false;
    }

    if builtins::get_builtin_path().is_none() {
        return true;
    }

    let platform: String = cfg.target.clone().unwrap();
    outputs::set_platform(&platform);

    let srcfile: String = cfg.srcfile.clone().unwrap();
    source = load_source_file(&srcfile);
    let failed = match source {
        None => true,
        Some(source) => process_source(source, is_final),
    };

    return failed;
}
