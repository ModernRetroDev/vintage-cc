use std::env;
use std::fs;
use std::path::Path;

use crate::runconfig;

use crate::vhl::check;
use crate::vhl::errmsg::errmsg;
use crate::vhl::errmsg::errmsg_nofile;
use crate::vhl::line_part::LinePart;
use crate::vhl::methods;
use crate::vhl::methods_init;
use crate::vhl::preproc;

use crate::vhl::process__asm;

use crate::vhl::process_break;
use crate::vhl::process_continue;
use crate::vhl::process_def;
use crate::vhl::process_endblk;
use crate::vhl::process_eval_eq_rpn;
use crate::vhl::process_fn;
use crate::vhl::process_fn_call;
use crate::vhl::process_for;
use crate::vhl::process_glob;
use crate::vhl::process_global;
use crate::vhl::process_if_rpn;
use crate::vhl::process_let;
use crate::vhl::process_loop;
use crate::vhl::process_panic;
use crate::vhl::process_println;
use crate::vhl::process_return;
use crate::vhl::process_throw;
use crate::vhl::process_todo;
use crate::vhl::process_while_rpn;

use crate::vhl::errmsg::VError;
use crate::vhl::outputs;

pub fn init() {
    methods_init::init();
}

fn show_usage() {
    println!("Usage: vintagecc FILE");
    println!();
}

fn load_source_file(fpath: &str) -> Option<String> {
    if !Path::new(fpath).exists() {
        println!("ERROR: Source file `{}` does not exist.", fpath);
        return None;
    }

    if fpath.ends_with(".vnt") {
        let stop = fpath.len() - 4;
        let outpath = format!("{}.vll", &fpath[0..stop]);
        outputs::set_output_filename(&outpath);
        outputs::set_source_filename(&fpath);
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

    if s.chars().nth(0) == Some('/') && s.chars().nth(1) == Some('/') {
        return true;
    }
    return false;
}

fn line_is_continued(line: &str) -> bool {
    let s = line.trim();
    let slen = s.len();
    if slen == 0 {
        return false;
    }

    if s.chars().nth(slen - 1) == Some('\\') {
        return true;
    } else if s.chars().nth(slen - 1) == Some(',') {
        return true;
    } else if s.chars().nth(slen - 1) == Some('(') {
        return true;
    } else if s.chars().nth(slen - 1) == Some('[') {
        return true;
    } else if s.chars().nth(slen - 1) == Some('=') {
        return true;
    }
    return false;
}

fn strip_continue(line: &str) -> String {
    let s = line.trim();
    let slen = s.len();

    if s.chars().nth(slen - 1) == Some('\\') {
        return s[..slen - 1].to_string();
    }
    return s[..slen].to_string();
}

fn line_is_eval_eq_rpn(ln_no: u64, line: &str) -> bool {
    let varname: LinePart = line_get_first(ln_no, line);
    let rpn_eq = match varname.get_next() {
        Ok(res) => res,
        Err(_) => return false,
    };

    if varname.next.starts_with('(') {
        if line.contains('=') {
            // this is likely a multi-value return from a function call
            return true;
        }
    } else if varname.next.contains('(') {
        // otherwise, this is probably just a function call.
        return false;
    }

    match &rpn_eq.next[..] {
        "=" | "+=" | "-=" | "*=" | "/=" | "%=" | "&=" | "|=" | "<<=" | ">>=" => return true,
        _ => {}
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
fn process_source(srcfile: &str, s: String, debug: bool, debug_lvl: u8) -> Result<(), VError> {
    let lines = s.lines();
    let mut line: String;
    let mut next_ln_no: u64 = 0;
    let mut ln_no: u64;
    let mut next: LinePart;
    let mut statement: String = "".to_string();
    let mut statement_new: bool = true;
    let mut statement_cont: bool = false;
    let mut statement_start: u64 = 0;

    if debug_lvl > 9 {
        errmsg_nofile(&format!(
            "Debug level can only have values between 1 and 9; got `{}`",
            debug_lvl
        ));
        return Err(VError::Handled);
    }

    // record the project debug setting for traceback decisions
    outputs::set_project_debug(debug);

    // set the sourcefile name
    outputs::set_on_fail_srcfile(srcfile);

    // make sure defblock is initially inactive
    outputs::set_active_defblk("~");
    outputs::set_active_globalblk("~", 0);

    for nextline in lines {
        next_ln_no += 1;

        if line_is_blank(&nextline) {
            continue;
        }
        if line_is_comment(&nextline) {
            continue;
        }

        // println!("{}: `{}`", next_ln_no, &nextline);

        match line_is_continued(&nextline) {
            true => {
                if !statement_cont {
                    statement_start = next_ln_no;
                    statement = strip_continue(&nextline);
                } else {
                    statement.push(' ');
                    statement.push_str(&strip_continue(&nextline));
                }
                statement_new = false;
                statement_cont = true;
                continue;
            }
            false => {
                if !statement_new {
                    ln_no = statement_start;
                    statement.push(' ');
                    statement.push_str(&nextline.trim());
                    line = statement.clone();
                } else {
                    ln_no = next_ln_no;
                    line = nextline.to_string();
                }
                statement_new = true;
                statement_cont = false;
            }
        };

        outputs::handle_terminate_on_fail(debug, debug_lvl, "");
        outputs::unset_on_fail_terminate();
        outputs::set_on_fail_ln_no(ln_no);

        let res_line = preproc::resolve_line(ln_no, &line)?;

        if outputs::defblk_is_active() {
            next = line_get_first(ln_no, &line);
            if next.is_endblk() {
                process_endblk::now(next, &line)?;
                continue;
            }

            preproc::load_def(ln_no, &line)?;
            continue;
        } else if outputs::globalblk_is_active() {
            next = line_get_first(ln_no, &line);
            if next.is_endblk() {
                process_endblk::now(next, &line)?;
                continue;
            }

            let res_line = preproc::resolve_line(ln_no, &line)?;
            if next.is_let() {
                process_let::now(next, &res_line, true)?;
                continue;
            } else {
                return errmsg(
                    ln_no,
                    &format!("Only let statements are allowed within global blocks.",),
                );
            }
        }

        next = line_get_first(ln_no, &res_line);

        if next.is_showbindhistory() {
            check::within_fn_block(ln_no)?;
            outputs::show_binding_histories(&res_line);
            continue;
        }

        if next.is__asm() {
            check::within_fn_block(ln_no)?;
            outputs::set_fn_nondef_lns_started_in_active_fn();
            process__asm::now(next, &res_line)?;
            continue;
        }

        if next.is_break() {
            check::within_fn_block(ln_no)?;
            outputs::set_fn_nondef_lns_started_in_active_fn();
            process_break::now(next, &res_line)?;
            continue;
        }
        if next.is_def() {
            check::within_def_block(ln_no)?;
            process_def::now(next, &res_line)?;
            continue;
        }
        if next.is_glob() {
            check::within_fn_block(ln_no)?;
            process_glob::now(next, &res_line)?;
            continue;
        }
        if next.is_global() {
            check::top_level_code(ln_no)?;
            process_global::now(next, &res_line)?;
            continue;
        }
        if next.is_continue() {
            check::within_fn_block(ln_no)?;
            outputs::set_fn_nondef_lns_started_in_active_fn();
            process_continue::now(next)?;
            continue;
        }
        if line_is_eval_eq_rpn(ln_no, &res_line) {
            check::within_fn_block(ln_no)?;
            outputs::set_fn_nondef_lns_started_in_active_fn();
            process_eval_eq_rpn::now(next, &res_line)?;
            continue;
        }

        if next.is_endblk() {
            process_endblk::now(next, &res_line)?;
            continue;
        }
        if next.is_let() {
            if outputs::get_active_fn() == "" && !outputs::globalblk_is_active() {
                return errmsg(
                    ln_no,
                    &format!("Let statements are allowed only within `fn` and `global` blocks.",),
                );
            }
            process_let::now(next, &res_line, false)?;
            continue;
        }
        if next.is_loop() {
            check::within_fn_block(ln_no)?;
            outputs::set_fn_nondef_lns_started_in_active_fn();
            process_loop::now(next)?;
            continue;
        }
        if next.is_fn() {
            check::top_level_code(ln_no)?;
            let active_fn = outputs::get_active_fn();
            if active_fn != "" {
                return errmsg(
                    ln_no,
                    &format!(
                        "Functions cannot be defined within `fn` blocks; currently within `{}`.",
                        active_fn
                    ),
                );
            }
            process_fn::now(next, &res_line)?;
            continue;
        }
        if next.is_for() {
            check::within_fn_block(ln_no)?;
            outputs::set_fn_nondef_lns_started_in_active_fn();
            process_for::now(next)?;
            continue;
        }
        if next.is_if_rpn() {
            check::within_fn_block(ln_no)?;
            outputs::set_fn_nondef_lns_started_in_active_fn();
            process_if_rpn::now(next, &res_line)?;
            continue;
        }
        if next.is_return() {
            check::within_fn_block(ln_no)?;
            outputs::set_fn_nondef_lns_started_in_active_fn();
            process_return::now(next, &res_line)?;
            continue;
        }
        if next.is_panic() {
            check::within_fn_block(ln_no)?;
            outputs::set_fn_nondef_lns_started_in_active_fn();
            process_panic::now(next, &res_line)?;
            continue;
        }
        if next.is_println() {
            check::within_fn_block(ln_no)?;
            outputs::set_fn_nondef_lns_started_in_active_fn();
            process_println::now(next, &res_line, None)?;
            continue;
        }
        if next.is_throw() {
            check::within_fn_block(ln_no)?;
            outputs::set_fn_nondef_lns_started_in_active_fn();
            process_throw::now(next, &res_line)?;
            continue;
        }
        if next.is_todo() {
            check::within_fn_block(ln_no)?;
            outputs::set_fn_nondef_lns_started_in_active_fn();
            process_todo::now(next, &res_line)?;
            continue;
        }
        if next.is_while() {
            check::within_fn_block(ln_no)?;
            outputs::set_fn_nondef_lns_started_in_active_fn();
            process_while_rpn::now(next, &res_line)?;
            continue;
        }

        //--------------------------------------------------------------------//
        // The following must be last as they will match built-in functions.  //
        //--------------------------------------------------------------------//
        if next.is_fn_call() {
            check::within_fn_block(ln_no)?;
            outputs::set_fn_nondef_lns_started_in_active_fn();
            process_fn_call::now(next, &res_line)?;
            continue;
        }
        if next.is_method(true) {
            check::within_fn_block(ln_no)?;
            outputs::set_fn_nondef_lns_started_in_active_fn();
            let suppress_echo: bool = false;

            let trimmed: String = line.trim().to_string();
            outputs::lines_main_push(&format!("    # {}", trimmed));

            methods::process(&next, &res_line, suppress_echo)?;
            continue;
        }

        println!("!!![UNHANDLED] {}: {}", ln_no, &res_line);
    }

    if outputs::write() {
        return Err(VError::Handled);
    }
    return Ok(());
}

pub fn process_vhl(cfg: runconfig::RunCfg) -> bool {
    let args: Vec<_> = env::args().collect();
    let source: Option<String>;
    let failed: bool;

    // reset globals in outputs to prevent duplicate items
    outputs::reset();

    if args.len() == 1 {
        show_usage();
        return false;
    }

    let platform: String = cfg.target.clone().unwrap();
    outputs::set_platform(&platform);

    let srcfile: String = cfg.srcfile.clone().unwrap();
    source = load_source_file(&srcfile);

    if source.is_none() {
        return true;
    }

    failed = match process_source(&srcfile, source.unwrap(), cfg.debug, cfg.debug_lvl) {
        Ok(()) => false,
        Err(e) => {
            match e {
                VError::Handled => {}
                _ => {
                    println!("{}", e);
                }
            }
            true
        }
    };

    return failed;
}
