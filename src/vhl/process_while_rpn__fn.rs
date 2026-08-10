use crate::vhl::check;
use crate::vhl::outputs;
use crate::vhl::process_fn_call;

use crate::vhl::errmsg::errmsg;
use crate::vhl::line_part::LinePart;

pub fn as_while_fn_call_return(part: &LinePart, line: &str) -> bool {
    let mut next: LinePart;
    let ln_no: u64 = part.ln_no;
    let as_cond: bool = true;
    let mut as_not_equal: bool = false;
    let mut loop_label: Option<String> = None;

    next = part.clone();
    if next.next != "while" {
        errmsg(
            part.ln_no,
            &format!("Expected `while` got `{}`.", next.next),
        );
        return true;
    }

    outputs::set_cmpres_in_active_fn();

    // Check for a trailing not-equal
    let tline = line.trim();
    let post_call: String = match (&tline).rfind(')') {
        Some(rind) => tline[rind + 1..].trim().to_string(),
        None => {
            errmsg(ln_no, "Function call missing a `)`.");
            return true;
        }
    };

    if post_call.starts_with("! ") {
        as_not_equal = true;
        let post_call_rem = post_call[2..].trim();
        if !post_call_rem.starts_with("{") {
            errmsg(
                ln_no,
                &format!("Expected a trailing `{{`; got `{}`.", post_call_rem),
            );
            return true;
        }
    }

    let post_curly: String = match (&post_call).rfind('{') {
        Some(rind) => {
            if post_call[rind..].len() == 1 {
                "".to_string()
            } else {
                post_call[rind + 1..].trim().to_string()
            }
        }
        None => {
            errmsg(ln_no, "while statements must end with a `{`.");
            return true;
        }
    };

    if post_curly != "" {
        let mut label_str: String = post_curly.trim().to_string();
        label_str = label_str.trim().to_string();

        if !check::loop_label_is_valid(&label_str, part.ln_no, true) {
            return true;
        }
        label_str = label_str[..label_str.len() - 1].to_string();

        if outputs::blktypes_has_named_loop(&label_str) {
            errmsg(
                part.ln_no,
                &format!(
                    "Cannot name this loop `{}` is this loop name is already active.",
                    label_str
                ),
            );
            return true;
        }
        loop_label = Some(label_str);
    }

    match &loop_label {
        Some(label) => {
            outputs::blktypes_push(&format!("loop:{}", label));
        }
        None => {
            outputs::blktypes_push("loop");
        }
    }

    outputs::lines_main_push(&format!("    # while {}", part.rem));
    outputs::lines_main_push("    loop");

    next = next.get_next();
    if process_fn_call::is_simple_fn_call(&next) {
        if process_fn_call::as_simple_fn_call(&next, line, false, as_cond) {
            return true;
        }
    } else if process_fn_call::is_fn_call_with_args(&next) {
        match process_fn_call::as_fn_call_with_args(line, ln_no, true, false, as_cond) {
            Some(_) => {}
            None => {
                return true;
            }
        }
    } else {
        errmsg(ln_no, &format!("Unsupported type of function call."));
        return true;
    }

    let mut fn_name: String = next.next.to_string();
    match fn_name.find("(") {
        Some(index) => {
            let stop = index;
            fn_name = (fn_name[..stop]).to_string();
        }
        None => {
            println!("Skipping!!!");
            return true;
        }
    }

    // Make sure that there are enough return values on the LHS
    match outputs::get_required_fn_rets_count(&fn_name) {
        Some(provided_rets_count) => {
            let u8_count: u8 = provided_rets_count.into();
            if u8_count != 1 {
                errmsg(
                    part.ln_no,
                    &format!(
                        "Expecting a single return value; function `{}` returns {}.",
                        fn_name, provided_rets_count
                    ),
                );
                return true;
            }
        }
        None => {
            errmsg(
                part.ln_no,
                &format!(
                    "EVAL: Failed to determine return vars for Function `{}`.",
                    fn_name
                ),
            );
            return true;
        }
    }

    // get the type of the return value from the function
    let ret_type = outputs::get_fn_ret_type_by_pos(&fn_name, 0).unwrap();
    if ret_type != "bool" {
        errmsg(
            ln_no,
            &format!(
                "Incorrect return value. Expected a `bool`; got `{}`.",
                ret_type,
            ),
        );
        return true;
    }

    outputs::lines_main_push(&format!(
        "    equals__bool_bool ._cmpres .{}._ret_0",
        fn_name
    ));

    if !as_not_equal {
        outputs::lines_main_push("    equals_not__bool_bool ._cmpres ._cmpres");
    }
    outputs::lines_main_push("    if ._cmpres");
    outputs::lines_main_push("        break");
    outputs::lines_main_push("    endif");
    outputs::lines_main_push("");

    match loop_label {
        Some(label) => {
            outputs::push_bind_event(part.ln_no, &format!("whileloop:{}", label));
        }
        None => {
            outputs::push_bind_event(part.ln_no, "whileloop");
        }
    }

    return false;
}
