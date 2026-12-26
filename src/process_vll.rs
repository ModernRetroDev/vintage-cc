use std::env;
use std::fs;
use std::path::Path;

use crate::runconfig;

use crate::vll::line_part::LinePart;

use crate::vll::builtins;
use crate::vll::outputs;

use crate::vll::errmsg::VError;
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
use crate::vll::process_concat;
use crate::vll::process_continue;
use crate::vll::process_copy;
use crate::vll::process_decrement;
use crate::vll::process_divide_equals;
use crate::vll::process_else;
use crate::vll::process_endif;
use crate::vll::process_endloop;
use crate::vll::process_equals;
use crate::vll::process_equals_not;
use crate::vll::process_eval_eq;
use crate::vll::process_eval_gt;
use crate::vll::process_eval_gteq;
use crate::vll::process_eval_logi_and;
use crate::vll::process_eval_logi_or;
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
use crate::vll::process_multiply_equals;
use crate::vll::process_open;
use crate::vll::process_panic;
use crate::vll::process_plus_equals;
use crate::vll::process_print;
use crate::vll::process_ptr;
use crate::vll::process_read;
use crate::vll::process_readchar;
use crate::vll::process_readln;
use crate::vll::process_ref;
use crate::vll::process_refi;
use crate::vll::process_return;
use crate::vll::process_rshift;
use crate::vll::process_set_length;
use crate::vll::process_setin;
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

    outputs::set_source_filename(&fpath);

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
fn process_source(s: String, is_final: bool) -> Result<(), VError> {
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
            process_append::now(next)?;
            continue;
        }
        if next.is_arr8() {
            process_arr8::now(next)?;
            continue;
        }
        if next.is_arr16() {
            process_arr16::now(next)?;
            continue;
        }
        if next.is_bitwise_and() {
            process_bitwise_and::now(next)?;
            continue;
        }
        if next.is_bitwise_or() {
            process_bitwise_or::now(next)?;
            continue;
        }
        if next.is_bitwise_xor() {
            process_bitwise_xor::now(next)?;
            continue;
        }
        if next.is_break() {
            process_break::now(next)?;
            continue;
        }
        if next.is_call() {
            process_call::now(next)?;
            continue;
        }
        if next.is_clone() {
            process_clone::now(next)?;
            continue;
        }
        if next.is_close() {
            process_close::now(next)?;
            continue;
        }
        if next.is_continue() {
            process_continue::now(next)?;
            continue;
        }
        if next.is_copy() {
            process_copy::now(next)?;
            continue;
        }
        if next.is_concat() {
            process_concat::now(next)?;
            continue;
        }
        if next.is_decrement() {
            process_decrement::now(next)?;
            continue;
        }
        if next.is_divide_equals() {
            process_divide_equals::now(next)?;
            continue;
        }
        if next.is_else() {
            process_else::now(next)?;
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
            process_endif::now(next)?;
            continue;
        }
        if next.is_endloop() {
            process_endloop::now(next)?;
            continue;
        }
        if next.is_eval_eq() {
            process_eval_eq::now(next)?;
            continue;
        }
        if next.is_eval_neq() {
            process_eval_neq::now(next)?;
            continue;
        }
        if next.is_eval_logi_and() {
            process_eval_logi_and::now(next)?;
            continue;
        }
        if next.is_eval_logi_or() {
            process_eval_logi_or::now(next)?;
            continue;
        }
        if next.is_eval_lt() {
            process_eval_lt::now(next)?;
            continue;
        }
        if next.is_eval_lteq() {
            process_eval_lteq::now(next)?;
            continue;
        }
        if next.is_eval_gteq() {
            process_eval_gteq::now(next)?;
            continue;
        }
        if next.is_eval_gt() {
            process_eval_gt::now(next)?;
            continue;
        }
        if next.is_eval_nzero() {
            process_eval_nzero::now(next)?;
            continue;
        }
        if next.is_equals() {
            process_equals::now(next)?;
            continue;
        }
        if next.is_equals_not() {
            process_equals_not::now(next)?;
            continue;
        }
        if next.is_fn() {
            process_fn::now(next)?;
            continue;
        }
        if next.is_get_alloc() {
            process_get_alloc::now(next)?;
            continue;
        }
        if next.is_get_length() {
            process_get_length::now(next)?;
            continue;
        }
        if next.is_global() {
            process_global::now(next)?;
            continue;
        }
        if next.is_goto() {
            process_goto::now(next)?;
            continue;
        }
        if next.is_if() {
            process_if::now(next)?;
            continue;
        }
        if next.is_ifnot() {
            process_ifnot::now(next)?;
            continue;
        }
        if next.is_increment() {
            process_increment::now(next)?;
            continue;
        }
        if next.is_label() {
            process_label::now(next)?;
            continue;
        }
        if next.is_lang_asm() {
            process_lang_asm::now(next)?;
            continue;
        }
        if next.is_loop() {
            process_loop::now(next)?;
            continue;
        }
        if next.is_lshift() {
            process_lshift::now(next)?;
            continue;
        }
        if next.is_minus_equals() {
            process_minus_equals::now(next)?;
            continue;
        }
        if next.is_modulus_equals() {
            process_modulus_equals::now(next)?;
            continue;
        }
        if next.is_multiply_equals() {
            process_multiply_equals::now(next)?;
            continue;
        }
        if next.is_open() {
            process_open::now(next)?;
            continue;
        }
        if next.is_panic() {
            process_panic::now(next)?;
            continue;
        }
        if next.is_plus_equals() {
            process_plus_equals::now(next)?;
            continue;
        }
        if next.is_print() {
            process_print::now(next)?;
            continue;
        }
        if next.is_ptr() {
            process_ptr::now(next)?;
            continue;
        }
        if next.is_read() {
            process_read::now(next)?;
            continue;
        }
        if next.is_readchar() {
            process_readchar::now(next)?;
            continue;
        }
        if next.is_readln() {
            process_readln::now(next)?;
            continue;
        }
        if next.is_ref() {
            process_ref::now(next)?;
            continue;
        }
        if next.is_refi() {
            process_refi::now(next)?;
            continue;
        }
        if next.is_return() {
            process_return::now(next)?;
            continue;
        }
        if next.is_rshift() {
            process_rshift::now(next)?;
            continue;
        }
        if next.is_set_length() {
            process_set_length::now(next)?;
            continue;
        }
        if next.is_setin() {
            process_setin::now(next)?;
            continue;
        }
        if next.is_setout() {
            process_setout::now(next)?;
            continue;
        }
        if next.is_setup() {
            process_setup::now(next)?;
            continue;
        }
        if next.is_shutdown() {
            process_shutdown::now(next)?;
            continue;
        }
        if next.is_slice() {
            process_slice::now(next)?;
            continue;
        }
        if next.is_traceback() {
            process_traceback::now(next)?;
            continue;
        }
        if next.is_typeconv() {
            process_typeconv::now(next)?;
            continue;
        }
        if next.is_var() {
            process_var::now(next)?;
            continue;
        }

        println!("!!![UNHANDLED] {}: {}", ln_no, line);
    }

    if is_final {
        builtins::mark_required();
        if builtins::process() {
            return Err(VError::Handled);
        }

        if outputs::process() {
            return Err(VError::Handled);
        }
        outputs::write();
    }

    return Ok(());
}

pub fn process_vll(cfg: runconfig::RunCfg, is_final: bool) -> bool {
    let args: Vec<_> = env::args().collect();
    let source: Option<String>;

    // reset globals in outputs to prevent duplicate items
    outputs::reset();

    if args.len() == 1 {
        show_usage();
        return false;
    }

    if builtins::get_builtin_path().is_none() {
        return true;
    }

    let platform: String = cfg.target.clone().unwrap();
    let arch: String = cfg.arch.clone().unwrap_or_default();
    if outputs::set_platform(&platform, &arch).is_err() {
        return true;
    }

    let srcfile: String = cfg.srcfile.clone().unwrap();
    source = load_source_file(&srcfile);
    let failed = match source {
        None => true,
        Some(source) => match process_source(source, is_final) {
            Ok(()) => false,
            Err(_) => true,
        },
    };

    return failed;
}
