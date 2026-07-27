use crate::vhl::line_part;
use crate::vhl::outputs;

use crate::vhl::errmsg::errmsg;
use crate::vhl::line_part::LinePart;

pub fn now(part: LinePart, line: &str) -> bool {
    // Check for a valid line terminator. `;`
    match line_part::get_line_terminator(line) {
        Some(ln_term) => {
            if ln_term != ";" {
                errmsg(
                    part.ln_no,
                    &format!("This statement can't fail; must use a `;` terminator."),
                );
                return true;
            }
        }
        None => {
            errmsg(
                part.ln_no,
                &format!("Statements must end with a terminator; generally a `;`."),
            );
            return true;
        }
    };

    // Make sure that the statement is within a non-main function
    let fn_name = outputs::get_active_fn();
    match &fn_name[..] {
        "" => {
            errmsg(
                part.ln_no,
                &format!("Keyword `throw` can only be used within a function."),
            );
            return true;
        }
        "main" => {
            errmsg(
                part.ln_no,
                &format!("Keyword `throw` not allowed within main function."),
            );
            return true;
        }
        _ => {}
    }

    // Make sure that function is marked as `may-fail`
    let fn_may_fail = match outputs::get_fn_may_fail(&fn_name) {
        Some(mf) => mf,
        None => {
            errmsg(
                part.ln_no,
                &format!("Unable to determine if function `may-fail`."),
            );
            return true;
        }
    };

    let fn_def_ln_no = match outputs::get_fn_def_ln_no(&fn_name) {
        Some(mf) => mf,
        None => {
            errmsg(
                part.ln_no,
                &format!("Unable to determine def line of function `{fn_name}`."),
            );
            return true;
        }
    };

    if !fn_may_fail {
        errmsg(
            fn_def_ln_no,
            &format!("Function `{fn_name}` may fail; define using `fn?` instead of `fn`."),
        );
        return true;
    }

    // mark the function as one that can fail
    outputs::set_can_fail_in_active_fn();
    outputs::set_error_in_active_fn();

    outputs::lines_main_push("    # throw");
    outputs::lines_main_push(&format!("    equals__bool_bool ._error true"));
    outputs::lines_main_push(&format!("    return"));
    outputs::lines_main_push("");

    return false;
}
