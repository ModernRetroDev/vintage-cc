use crate::vhl::check;
use crate::vhl::outputs;
use crate::vhl::rpn__uint;

use crate::vhl::errmsg::errmsg;
use crate::vhl::errmsg::VError;
use crate::vhl::line_part::LinePart;

pub fn as_while_uint_eval(part: LinePart, line: &str) -> Result<(), VError> {
    let mut next: LinePart;
    let mut loop_label: Option<String> = None;
    let req_elem_sz: u8;
    let may_fail: bool;

    next = part.clone();
    if next.next != "while" {
        return errmsg(
            part.ln_no,
            &format!("Expected `while` got `{}`.", next.next),
        );
    }

    let trimmed: String = line.trim().to_string();
    outputs::lines_main_push(&format!("    # {}", trimmed));
    outputs::lines_main_push("    loop");

    loop {
        next = next.get_next()?;
        if next.next == "" {
            break;
        }
        if next.next == "{" {
            // check for a loop label
            next = next.get_next()?;

            if next.next == "" {
                // In this case, the `{` was the final entry
            } else {
                let mut label_str: String = next.next.trim().to_string();
                label_str = label_str.trim().to_string();

                check::loop_label_is_valid(&label_str, part.ln_no, true)?;

                label_str = label_str[..label_str.len() - 1].to_string();

                if outputs::blktypes_has_named_loop(&label_str) {
                    return errmsg(
                        part.ln_no,
                        &format!(
                            "Cannot name this loop `{}` is this loop name is already active.",
                            label_str
                        ),
                    );
                }
                loop_label = Some(label_str);
            }
            break;
        } else if next.next.ends_with("{") {
            return errmsg(
                part.ln_no,
                &format!("There must be at least one space between final operand and `{{`."),
            );
        }
    }

    match &loop_label {
        Some(label) => {
            outputs::blktypes_push(&format!("loop:{}", label));
        }
        None => {
            outputs::blktypes_push("loop");
        }
    }

    outputs::set_cmpres_in_active_fn();

    (req_elem_sz, may_fail) = rpn__uint::eval_rpn_uint(part.clone(), line, true, 1, &vec![], true)?;
    if may_fail {
        return errmsg(
            part.ln_no,
            &format!("Statements which may-fail cannot be within conditional evaluations."),
        );
    }

    match req_elem_sz {
        1 => {
            let stk_basename = "_stk_8".to_string();
            outputs::lines_main_push(&format!("    eval_nzero__u8 ._cmpres .{}_0", stk_basename));
        }
        2 => {
            let stk_basename = "_stk_16".to_string();
            outputs::lines_main_push(&format!("    eval_nzero__u16 ._cmpres .{}_0", stk_basename));
        }
        3 => {
            let stk_basename = "_stk_24".to_string();
            outputs::lines_main_push(&format!("    eval_nzero__u24 ._cmpres .{}_0", stk_basename));
        }
        _ => {
            return errmsg(
                part.ln_no,
                &format!(
                    "Stack elements of size `{}` not currently supported.",
                    req_elem_sz
                ),
            );
        }
    }
    outputs::lines_main_push("    equals_not__bool_bool ._cmpres ._cmpres");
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

    return Ok(());
}
