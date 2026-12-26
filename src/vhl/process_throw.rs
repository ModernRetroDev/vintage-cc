use crate::vhl::check;
use crate::vhl::outputs;

use crate::vhl::errmsg::errmsg;
use crate::vhl::errmsg::VError;
use crate::vhl::line_part::LinePart;

pub fn now(part: LinePart, line: &str) -> Result<(), VError> {
    // Check for a valid line terminator. `;`
    check::line_termination(false, line, part.ln_no)?;

    match part.get_next_str() {
        Ok(s) => {
            if s.next != "" {
                return errmsg(
                    part.ln_no,
                    &format!("Keyword `throw` cannot take any arguments."),
                );
            }
        }
        Err(_) => {}
    }
    match part.get_next() {
        Ok(s) => {
            if s.next != "" {
                return errmsg(
                    part.ln_no,
                    &format!("Keyword `throw` cannot take any arguments."),
                );
            }
        }
        Err(_) => {}
    }

    // Make sure that the statement is within a non-main function
    let fn_name = outputs::get_active_fn();
    match &fn_name[..] {
        "" => {
            return errmsg(
                part.ln_no,
                &format!("Keyword `throw` can only be used within a function."),
            );
        }
        "main" => {
            return errmsg(
                part.ln_no,
                &format!("Keyword `throw` not allowed within main function."),
            );
        }
        _ => {}
    }

    // Make sure that function is marked as `may-fail`
    let fn_may_fail = match outputs::get_fn_may_fail(&fn_name) {
        Some(mf) => mf,
        None => {
            return errmsg(
                part.ln_no,
                &format!("Unable to determine if function `may-fail`."),
            );
        }
    };

    let fn_def_ln_no = match outputs::get_fn_def_ln_no(&fn_name) {
        Some(mf) => mf,
        None => {
            return errmsg(
                part.ln_no,
                &format!("Unable to determine def line of function `{fn_name}`."),
            );
        }
    };

    if !fn_may_fail {
        return errmsg(
            fn_def_ln_no,
            &format!("Function `{fn_name}` may fail; define using `fn?` instead of `fn`."),
        );
    }

    // mark the function as one that can fail
    outputs::set_can_fail_in_active_fn();
    outputs::set_error_in_active_fn();

    outputs::lines_main_push("    # throw");
    outputs::lines_main_push(&format!("    equals__bool_bool ._error true"));
    outputs::lines_main_push(&format!("    return"));
    outputs::lines_main_push("");

    return Ok(());
}
