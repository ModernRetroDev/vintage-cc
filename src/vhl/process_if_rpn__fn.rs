use crate::vhl::outputs;
use crate::vhl::process_fn_call;

use crate::vhl::errmsg::errmsg;
use crate::vhl::errmsg::VError;
use crate::vhl::line_part::LinePart;

pub fn as_fn_call_return(part: &LinePart, line: &str) -> Result<(), VError> {
    let mut next: LinePart;
    let mut is_elif: bool = false;
    let ln_no: u64 = part.ln_no;
    let as_cond: bool = true;
    let mut as_not_equal: bool = false;

    next = part.clone();
    if next.next == "if" {
        outputs::blktypes_push("if");
    } else if next.next == "}" {
        next = next.get_next()?;
        next = next.get_next()?;

        outputs::blktypes_push("elif");
        is_elif = true;
    }

    if is_elif {
        outputs::push_bind_event(part.ln_no, "elif");
    } else {
        outputs::push_bind_event(part.ln_no, "if");
    }

    outputs::set_cmpres_in_active_fn();

    let trimmed: String = line.trim().to_string();
    outputs::lines_main_push(&format!("    # {}", trimmed));

    next = next.get_next()?;
    if process_fn_call::is_simple_fn_call(&next) {
        process_fn_call::as_simple_fn_call(&next, line, true, false, as_cond)?;
    } else if process_fn_call::is_fn_call_with_args(&next) {
        process_fn_call::as_fn_call_with_args(line, ln_no, true, false, as_cond)?;
    } else {
        return errmsg(ln_no, &format!("Unsupported type of function call."));
    }

    let mut fn_name: String = next.next.to_string();
    match fn_name.find("(") {
        Some(index) => {
            let stop = index;
            fn_name = (fn_name[..stop]).to_string();
        }
        None => {
            println!("Skipping!!!");
            return Err(VError::Handled);
        }
    }

    // Make sure that there are enough return values on the LHS
    match outputs::get_required_fn_rets_count(&fn_name) {
        Some(provided_rets_count) => {
            let u8_count: u8 = provided_rets_count.into();
            if u8_count != 1 {
                return errmsg(
                    part.ln_no,
                    &format!(
                        "Expecting a single return value; function `{}` returns {}.",
                        fn_name, provided_rets_count
                    ),
                );
            }
        }
        None => {
            return errmsg(
                part.ln_no,
                &format!(
                    "EVAL: Failed to determine return vars for Function `{}`.",
                    fn_name
                ),
            );
        }
    }

    // get the type of the return value from the function
    let ret_type = outputs::get_fn_ret_type_by_pos(&fn_name, 0).unwrap();
    if ret_type != "bool" {
        return errmsg(
            ln_no,
            &format!(
                "Incorrect return value. Expected a `bool`; got `{}`.",
                ret_type,
            ),
        );
    }

    // Make sure the line ends with a `{`
    let tline = line.trim();
    if !tline.ends_with("{") {
        return errmsg(ln_no, "if/else-if statements must end with a `{`.");
    }

    // Check for a trailing not-equal
    let post_call: String = match (&tline).rfind(')') {
        Some(rind) => tline[rind + 1..].trim().to_string(),
        None => {
            return errmsg(ln_no, "Function call missing a `)`.");
        }
    };

    if post_call.starts_with("! ") {
        as_not_equal = true;
        let post_call_rem = post_call[2..].trim();
        if post_call_rem != "{" {
            return errmsg(
                ln_no,
                &format!("Expected a trailing `{{`; got `{}`.", post_call_rem),
            );
        }
    } else if post_call.trim() != "{" {
        return errmsg(
            ln_no,
            &format!("Expected either `!` or `{{`; got `{}`.", post_call),
        );
    }

    outputs::lines_main_push(&format!(
        "    equals__bool_bool ._cmpres .{}._ret_0",
        fn_name
    ));
    if as_not_equal {
        outputs::lines_main_push("    equals_not__bool_bool ._cmpres ._cmpres");
    }
    outputs::lines_main_push("    if ._cmpres");
    outputs::lines_main_push("");

    return Ok(());
}
