use crate::vhl::outputs;
use crate::vhl::rpn__uint;

use crate::vhl::errmsg::errmsg;
use crate::vhl::errmsg::VError;
use crate::vhl::line_part::LinePart;

pub fn as_uint_eval_if(part: LinePart, line: &str) -> Result<(), VError> {
    let eval_part: LinePart;
    let mut next: LinePart;
    let mut is_elif: bool = false;
    let req_elem_sz: u8;
    let may_fail: bool;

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
        eval_part = part.get_next()?.get_next()?;
    } else {
        outputs::push_bind_event(part.ln_no, "if");
        eval_part = part.clone();
    }

    let trimmed: String = line.trim().to_string();
    outputs::lines_main_push(&format!("    # {}", trimmed));

    loop {
        next = next.get_next()?;
        if next.next == "" {
            break;
        }
        if next.next == "{" {
            break;
        } else if next.next.ends_with("{") {
            return errmsg(
                part.ln_no,
                &format!("There must be at least one space between final operand and `{{`."),
            );
        }
    }

    outputs::set_cmpres_in_active_fn();

    (req_elem_sz, may_fail) =
        rpn__uint::eval_rpn_uint(eval_part.clone(), line, true, 1, &vec![], true)?;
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
    outputs::lines_main_push("    if ._cmpres");
    outputs::lines_main_push("");

    return Ok(());
}
