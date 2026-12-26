use crate::vhl::check;
use crate::vhl::evalpart;
use crate::vhl::fn_args;
use crate::vhl::get;
use crate::vhl::outputs;

use crate::vhl::errmsg::errmsg;
use crate::vhl::errmsg::VError;
use crate::vhl::line_part::LinePart;

/// Check to see if evaluation may fail; don't write to output
pub fn eval_may_fail(
    part: LinePart,
    _line: &str,
    can_compare: bool,
    req_elem_sz0: u8,
    trailing_eval: &Vec<String>,
) -> Result<bool, VError> {
    let may_fail: bool;

    may_fail = match eval_rpn_uint(part, _line, can_compare, req_elem_sz0, trailing_eval, false) {
        Ok((_, mf)) => mf,
        Err(_) => {
            return Err(VError::Handled);
        }
    };
    return Ok(may_fail);
}

pub fn eval_rpn_uint(
    part: LinePart,
    _line: &str,
    can_compare: bool,
    req_elem_sz0: u8,
    trailing_eval: &Vec<String>,
    write_output: bool,
) -> Result<(u8, bool), VError> {
    let ln_no: u64 = part.ln_no;
    let mut next: LinePart;
    let mut eval_parts: Vec<String> = Vec::new();
    let mut cur_stk_sz: u8 = 0;
    let mut req_stk_sz: u8 = 0;
    let mut req_elem_sz: u8 = req_elem_sz0;
    let mut finished: bool = false;
    let mut may_fail: bool = false;

    next = part.clone();

    loop {
        next = next.get_next()?;
        if next.next == "" {
            break;
        }
        if next.next == "{" {
            break;
        }
        if next.next.ends_with("?;") {
            _ = errmsg(ln_no, &format!("Invalid line termination `?;`."));
            return Err(VError::Handled);
        } else if next.next.contains("?") {
            finished = true;
            let stripped = next.next.split_once('?').unwrap().0;
            if stripped.len() > 0 {
                eval_parts.push(stripped.to_string());
            }
            continue;
        } else if next.next.ends_with(";") {
            finished = true;
            let stripped = next.next.split_once(';').unwrap().0;
            if stripped.len() > 0 {
                eval_parts.push(stripped.to_string());
            }
            continue;
        }

        if finished {
            _ = errmsg(
                ln_no,
                &format!(
                    "Found additional operator/operand `{}` following `;`.",
                    next.next
                ),
            );
            return Err(VError::Handled);
        }
        eval_parts.push(next.next.clone());
    }
    if trailing_eval.len() == 2 {
        match eval_parts.pop() {
            Some(old_final) => {
                eval_parts.push(trailing_eval[0].clone());
                eval_parts.push(old_final);
                eval_parts.push(trailing_eval[1].clone());
            }
            None => {}
        }
    }

    //------------------------------------------------------------------------//
    // Determine the stack size required to accomplish this calculation.      //
    //------------------------------------------------------------------------//
    for epart in &eval_parts {
        if evalpart::is_compare_op(&epart) {
            if req_stk_sz == 0 {
                _ = errmsg(
                    ln_no,
                    &format!("Operations can't be at start of RPN eval; got `{}`.", epart),
                );
                return Err(VError::Handled);
            }
            cur_stk_sz -= 1;
        } else {
            cur_stk_sz += 1;
            if cur_stk_sz > req_stk_sz {
                req_stk_sz += 1;
            }
        }
    }

    //------------------------------------------------------------------------//
    // Determine the element size required to accomplish this calculation.    //
    //------------------------------------------------------------------------//
    for epart in &eval_parts {
        if evalpart::is_compare_op(&epart) {
            continue;
        }
        evalpart::check(ln_no, &epart)?;
        check::invalid_indexing(ln_no, &epart)?;

        if epart.ends_with("@") {
            if req_elem_sz < 2 {
                req_elem_sz = 2;
            }
            continue;
        }

        let epart_type = evalpart::get_basetype(ln_no, &epart, true, true);
        match epart_type {
            Ok(vtype) => {
                if vtype == "u16" || vtype == "u16:ptr" {
                    if req_elem_sz < 2 {
                        req_elem_sz = 2;
                    }
                } else if vtype == "u24" || vtype == "u24:ptr" {
                    if req_elem_sz < 3 {
                        req_elem_sz = 3;
                    }
                }
            }
            Err(_) => {
                if fn_args::is_type_u8(ln_no, epart, true) {
                } else if fn_args::is_type_u16(ln_no, epart, true) {
                    if req_elem_sz < 2 {
                        req_elem_sz = 2;
                    }
                } else if fn_args::is_type_u24(ln_no, epart, true) {
                    if req_elem_sz < 3 {
                        req_elem_sz = 3;
                    }
                } else if epart.starts_with("@") {
                    if req_elem_sz < 2 {
                        req_elem_sz = 2;
                    }
                } else {
                    check::is_unincluded_global(ln_no, epart)?;
                    _ = errmsg(
                        ln_no,
                        &format!("Undeclared-variable/Unsupported-value `{}` in eval.", epart),
                    );
                    return Err(VError::Handled);
                }
            }
        }
    }

    outputs::update_active_fn_stack(req_stk_sz, req_elem_sz);

    //------------------------------------------------------------------------//
    // Create the evaluation operations (in order)                            //
    //------------------------------------------------------------------------//
    let stk_basename: String = match req_elem_sz {
        1 => "_stk_8".to_string(),
        2 => "_stk_16".to_string(),
        3 => "_stk_24".to_string(),
        _ => {
            _ = errmsg(
                ln_no,
                &format!(
                    "Stack elements of size `{}` not currently supported.",
                    req_elem_sz
                ),
            );
            return Err(VError::Handled);
        }
    };

    cur_stk_sz = 0;
    for epart0 in &eval_parts {
        if evalpart::is_compare_op(&epart0) {
            if cur_stk_sz < 2 {
                _ = errmsg(
                    ln_no,
                    &format!(
                        "Operation `{}` not permitted on current stack of size`{}`.",
                        &epart0, cur_stk_sz
                    ),
                );
                return Err(VError::Handled);
            }

            let stk_prev: u8 = cur_stk_sz - 2;
            let stk_cur: u8 = cur_stk_sz - 1;
            match &epart0[..] {
                "+" => {
                    let math_fn = match req_elem_sz {
                        1 => "plus_equals__u8_u8".to_string(),
                        2 => "plus_equals__u16_u16".to_string(),
                        3 => "plus_equals__u24_u24".to_string(),
                        _ => {
                            _ = errmsg(
                                ln_no,
                                &format!(
                                    "Stack elements of size `{}` not currently supported.",
                                    req_elem_sz
                                ),
                            );
                            return Err(VError::Handled);
                        }
                    };
                    if write_output {
                        outputs::lines_main_push(&format!(
                            "    {} .{}_{} .{}_{}",
                            math_fn, stk_basename, stk_prev, stk_basename, stk_cur
                        ));
                    }
                }
                "-" => {
                    let math_fn = match req_elem_sz {
                        1 => "minus_equals__u8_u8".to_string(),
                        2 => "minus_equals__u16_u16".to_string(),
                        3 => "minus_equals__u24_u24".to_string(),
                        _ => {
                            _ = errmsg(
                                ln_no,
                                &format!(
                                    "Stack elements of size `{}` not currently supported.",
                                    req_elem_sz
                                ),
                            );
                            return Err(VError::Handled);
                        }
                    };
                    if write_output {
                        outputs::lines_main_push(&format!(
                            "    {} .{}_{} .{}_{}",
                            math_fn, stk_basename, stk_prev, stk_basename, stk_cur
                        ));
                    }
                }
                "%" => {
                    may_fail = true;
                    let math_fn = match req_elem_sz {
                        1 => "modulus_equals__u8".to_string(),
                        2 => "modulus_equals__u16".to_string(),
                        3 => "modulus_equals__u24".to_string(),
                        _ => {
                            _ = errmsg(
                                ln_no,
                                &format!(
                                    "Stack elements of size `{}` not currently supported.",
                                    req_elem_sz
                                ),
                            );
                            return Err(VError::Handled);
                        }
                    };
                    if write_output {
                        outputs::lines_main_push(&format!(
                            "    {} .{}_{} .{}_{}",
                            math_fn, stk_basename, stk_prev, stk_basename, stk_cur
                        ));
                    }
                }
                "/" => {
                    may_fail = true;
                    let math_fn = match req_elem_sz {
                        1 => "divide_equals__u8".to_string(),
                        2 => "divide_equals__u16".to_string(),
                        3 => "divide_equals__u24".to_string(),
                        _ => {
                            _ = errmsg(
                                ln_no,
                                &format!(
                                    "Stack elements of size `{}` not currently supported.",
                                    req_elem_sz
                                ),
                            );
                            return Err(VError::Handled);
                        }
                    };
                    if write_output {
                        outputs::lines_main_push(&format!(
                            "    {} .{}_{} .{}_{}",
                            math_fn, stk_basename, stk_prev, stk_basename, stk_cur
                        ));
                    }
                }
                "*" => {
                    let math_fn = match req_elem_sz {
                        1 => "multiply_equals__u8".to_string(),
                        2 => "multiply_equals__u16".to_string(),
                        3 => "multiply_equals__u24".to_string(),
                        _ => {
                            _ = errmsg(
                                ln_no,
                                &format!(
                                    "Stack elements of size `{}` not currently supported.",
                                    req_elem_sz
                                ),
                            );
                            return Err(VError::Handled);
                        }
                    };
                    if write_output {
                        outputs::lines_main_push(&format!(
                            "    {} .{}_{} .{}_{}",
                            math_fn, stk_basename, stk_prev, stk_basename, stk_cur
                        ));
                    }
                }
                "^" => {
                    let math_fn = match req_elem_sz {
                        1 => "bitwise_xor__u8".to_string(),
                        2 => "bitwise_xor__u16".to_string(),
                        3 => "bitwise_xor__u24".to_string(),
                        _ => {
                            _ = errmsg(
                                ln_no,
                                &format!(
                                    "Stack elements of size `{}` not currently supported.",
                                    req_elem_sz
                                ),
                            );
                            return Err(VError::Handled);
                        }
                    };
                    if write_output {
                        outputs::lines_main_push(&format!(
                            "    {} .{}_{} .{}_{}",
                            math_fn, stk_basename, stk_prev, stk_basename, stk_cur
                        ));
                    }
                }
                "|" => {
                    let math_fn = match req_elem_sz {
                        1 => "bitwise_or__u8".to_string(),
                        2 => "bitwise_or__u16".to_string(),
                        3 => "bitwise_or__u24".to_string(),
                        _ => {
                            _ = errmsg(
                                ln_no,
                                &format!(
                                    "Stack elements of size `{}` not currently supported.",
                                    req_elem_sz
                                ),
                            );
                            return Err(VError::Handled);
                        }
                    };
                    if write_output {
                        outputs::lines_main_push(&format!(
                            "    {} .{}_{} .{}_{}",
                            math_fn, stk_basename, stk_prev, stk_basename, stk_cur
                        ));
                    }
                }
                "&" => {
                    let math_fn = match req_elem_sz {
                        1 => "bitwise_and__u8".to_string(),
                        2 => "bitwise_and__u16".to_string(),
                        3 => "bitwise_and__u24".to_string(),
                        _ => {
                            _ = errmsg(
                                ln_no,
                                &format!(
                                    "Stack elements of size `{}` not currently supported.",
                                    req_elem_sz
                                ),
                            );
                            return Err(VError::Handled);
                        }
                    };
                    if write_output {
                        outputs::lines_main_push(&format!(
                            "    {} .{}_{} .{}_{}",
                            math_fn, stk_basename, stk_prev, stk_basename, stk_cur
                        ));
                    }
                }
                "<<" => {
                    let math_fn = match req_elem_sz {
                        1 => "lshift__u8_n".to_string(),
                        2 => "lshift__u16_n".to_string(),
                        3 => "lshift__u24_n".to_string(),
                        _ => {
                            _ = errmsg(
                                ln_no,
                                &format!(
                                    "Stack elements of size `{}` not currently supported.",
                                    req_elem_sz
                                ),
                            );
                            return Err(VError::Handled);
                        }
                    };
                    if write_output {
                        outputs::lines_main_push(&format!(
                            "    {} .{}_{} .{}_{}",
                            math_fn, stk_basename, stk_prev, stk_basename, stk_cur
                        ));
                    }
                }
                ">>" => {
                    let math_fn = match req_elem_sz {
                        1 => "rshift__u8_n".to_string(),
                        2 => "rshift__u16_n".to_string(),
                        3 => "rshift__u24_n".to_string(),
                        _ => {
                            _ = errmsg(
                                ln_no,
                                &format!(
                                    "Stack elements of size `{}` not currently supported.",
                                    req_elem_sz
                                ),
                            );
                            return Err(VError::Handled);
                        }
                    };
                    if write_output {
                        outputs::lines_main_push(&format!(
                            "    {} .{}_{} .{}_{}",
                            math_fn, stk_basename, stk_prev, stk_basename, stk_cur
                        ));
                    }
                }
                "<" => {
                    if !can_compare {
                        _ = errmsg(
                            ln_no,
                            &format!("Compare operator `{}` is not allowed here.", epart0),
                        );
                        return Err(VError::Handled);
                    }
                    match req_elem_sz {
                        1 => {
                            if write_output {
                                outputs::lines_main_push(&format!(
                                    "    eval_lt__u8 .{}_{} .{}_{} .{}_{}",
                                    stk_basename,
                                    stk_prev,
                                    stk_basename,
                                    stk_prev,
                                    stk_basename,
                                    stk_cur
                                ));
                            }
                        }
                        2 => {
                            if write_output {
                                outputs::lines_main_push(&format!(
                                    "    eval_lt__u16 ._cmpres .{}_{} .{}_{}",
                                    stk_basename, stk_prev, stk_basename, stk_cur
                                ));
                                outputs::lines_main_push(&format!(
                                    "    equals__u16_bool .{}_{} ._cmpres",
                                    stk_basename, stk_prev
                                ));
                            }
                        }
                        3 => {
                            if write_output {
                                outputs::lines_main_push(&format!(
                                    "    eval_lt__u24 ._cmpres .{}_{} .{}_{}",
                                    stk_basename, stk_prev, stk_basename, stk_cur
                                ));
                                outputs::lines_main_push(&format!(
                                    "    equals__u24_bool .{}_{} ._cmpres",
                                    stk_basename, stk_prev
                                ));
                            }
                        }
                        _ => {
                            _ = errmsg(
                                ln_no,
                                &format!(
                                    "Stack elements of size `{}` not currently supported.",
                                    req_elem_sz
                                ),
                            );
                            return Err(VError::Handled);
                        }
                    }
                }
                ">" => {
                    if !can_compare {
                        _ = errmsg(
                            ln_no,
                            &format!("Compare operator `{}` is not allowed here.", epart0),
                        );
                        return Err(VError::Handled);
                    }
                    match req_elem_sz {
                        1 => {
                            if write_output {
                                outputs::lines_main_push(&format!(
                                    "    eval_gt__u8 .{}_{} .{}_{} .{}_{}",
                                    stk_basename,
                                    stk_prev,
                                    stk_basename,
                                    stk_prev,
                                    stk_basename,
                                    stk_cur
                                ));
                            }
                        }
                        2 => {
                            if write_output {
                                outputs::lines_main_push(&format!(
                                    "    eval_gt__u16 ._cmpres .{}_{} .{}_{}",
                                    stk_basename, stk_prev, stk_basename, stk_cur
                                ));
                                outputs::lines_main_push(&format!(
                                    "    equals__u16_bool .{}_{} ._cmpres",
                                    stk_basename, stk_prev
                                ));
                            }
                        }
                        3 => {
                            if write_output {
                                outputs::lines_main_push(&format!(
                                    "    eval_gt__u24 ._cmpres .{}_{} .{}_{}",
                                    stk_basename, stk_prev, stk_basename, stk_cur
                                ));
                                outputs::lines_main_push(&format!(
                                    "    equals__u24_bool .{}_{} ._cmpres",
                                    stk_basename, stk_prev
                                ));
                            }
                        }
                        _ => {
                            _ = errmsg(
                                ln_no,
                                &format!(
                                    "Stack elements of size `{}` not currently supported.",
                                    req_elem_sz
                                ),
                            );
                            return Err(VError::Handled);
                        }
                    }
                }
                "<=" => {
                    if !can_compare {
                        _ = errmsg(
                            ln_no,
                            &format!("Compare operator `{}` is not allowed here.", epart0),
                        );
                        return Err(VError::Handled);
                    }
                    match req_elem_sz {
                        1 => {
                            if write_output {
                                outputs::lines_main_push(&format!(
                                    "    eval_lteq__u8 .{}_{} .{}_{} .{}_{}",
                                    stk_basename,
                                    stk_prev,
                                    stk_basename,
                                    stk_prev,
                                    stk_basename,
                                    stk_cur
                                ));
                            }
                        }
                        2 => {
                            if write_output {
                                outputs::lines_main_push(&format!(
                                    "    eval_lteq__u16 ._cmpres .{}_{} .{}_{}",
                                    stk_basename, stk_prev, stk_basename, stk_cur
                                ));
                                outputs::lines_main_push(&format!(
                                    "    equals__u16_bool .{}_{} ._cmpres",
                                    stk_basename, stk_prev
                                ));
                            }
                        }
                        3 => {
                            if write_output {
                                outputs::lines_main_push(&format!(
                                    "    eval_lteq__u24 ._cmpres .{}_{} .{}_{}",
                                    stk_basename, stk_prev, stk_basename, stk_cur
                                ));
                                outputs::lines_main_push(&format!(
                                    "    equals__u24_bool .{}_{} ._cmpres",
                                    stk_basename, stk_prev
                                ));
                            }
                        }
                        _ => {
                            _ = errmsg(
                                ln_no,
                                &format!(
                                    "Stack elements of size `{}` not currently supported.",
                                    req_elem_sz
                                ),
                            );
                            return Err(VError::Handled);
                        }
                    }
                }
                ">=" => {
                    if !can_compare {
                        _ = errmsg(
                            ln_no,
                            &format!("Compare operator `{}` is not allowed here.", epart0),
                        );
                        return Err(VError::Handled);
                    }
                    match req_elem_sz {
                        1 => {
                            if write_output {
                                outputs::lines_main_push(&format!(
                                    "    eval_gteq__u8 .{}_{} .{}_{} .{}_{}",
                                    stk_basename,
                                    stk_prev,
                                    stk_basename,
                                    stk_prev,
                                    stk_basename,
                                    stk_cur
                                ));
                            }
                        }
                        2 => {
                            if write_output {
                                outputs::lines_main_push(&format!(
                                    "    eval_gteq__u16 ._cmpres .{}_{} .{}_{}",
                                    stk_basename, stk_prev, stk_basename, stk_cur
                                ));
                                outputs::lines_main_push(&format!(
                                    "    equals__u16_bool .{}_{} ._cmpres",
                                    stk_basename, stk_prev
                                ));
                            }
                        }
                        3 => {
                            if write_output {
                                outputs::lines_main_push(&format!(
                                    "    eval_gteq__u24 ._cmpres .{}_{} .{}_{}",
                                    stk_basename, stk_prev, stk_basename, stk_cur
                                ));
                                outputs::lines_main_push(&format!(
                                    "    equals__u24_bool .{}_{} ._cmpres",
                                    stk_basename, stk_prev
                                ));
                            }
                        }
                        _ => {
                            _ = errmsg(
                                ln_no,
                                &format!(
                                    "Stack elements of size `{}` not currently supported.",
                                    req_elem_sz
                                ),
                            );
                            return Err(VError::Handled);
                        }
                    }
                }
                "==" => {
                    if !can_compare {
                        _ = errmsg(
                            ln_no,
                            &format!("Compare operator `{}` is not allowed here.", epart0),
                        );
                        return Err(VError::Handled);
                    }
                    match req_elem_sz {
                        1 => {
                            if write_output {
                                outputs::lines_main_push(&format!(
                                    "    eval_eq__u8 .{}_{} .{}_{} .{}_{}",
                                    stk_basename,
                                    stk_prev,
                                    stk_basename,
                                    stk_prev,
                                    stk_basename,
                                    stk_cur
                                ));
                            }
                        }
                        2 => {
                            if write_output {
                                outputs::lines_main_push(&format!(
                                    "    eval_eq__u16 ._cmpres .{}_{} .{}_{}",
                                    stk_basename, stk_prev, stk_basename, stk_cur
                                ));
                                outputs::lines_main_push(&format!(
                                    "    equals__u16_bool .{}_{} ._cmpres",
                                    stk_basename, stk_prev
                                ));
                            }
                        }
                        3 => {
                            if write_output {
                                outputs::lines_main_push(&format!(
                                    "    eval_eq__u24 ._cmpres .{}_{} .{}_{}",
                                    stk_basename, stk_prev, stk_basename, stk_cur
                                ));
                                outputs::lines_main_push(&format!(
                                    "    equals__u24_bool .{}_{} ._cmpres",
                                    stk_basename, stk_prev
                                ));
                            }
                        }
                        _ => {
                            _ = errmsg(
                                ln_no,
                                &format!(
                                    "Stack elements of size `{}` not currently supported.",
                                    req_elem_sz
                                ),
                            );
                            return Err(VError::Handled);
                        }
                    }
                }
                "!=" => {
                    if !can_compare {
                        _ = errmsg(
                            ln_no,
                            &format!("Compare operator `{}` is not allowed here.", epart0),
                        );
                        return Err(VError::Handled);
                    }
                    match req_elem_sz {
                        1 => {
                            if write_output {
                                outputs::lines_main_push(&format!(
                                    "    eval_neq__u8 .{}_{} .{}_{} .{}_{}",
                                    stk_basename,
                                    stk_prev,
                                    stk_basename,
                                    stk_prev,
                                    stk_basename,
                                    stk_cur
                                ));
                            }
                        }
                        2 => {
                            if write_output {
                                outputs::lines_main_push(&format!(
                                    "    eval_neq__u16 ._cmpres .{}_{} .{}_{}",
                                    stk_basename, stk_prev, stk_basename, stk_cur
                                ));
                                outputs::lines_main_push(&format!(
                                    "    equals__u16_bool .{}_{} ._cmpres",
                                    stk_basename, stk_prev
                                ));
                            }
                        }
                        3 => {
                            if write_output {
                                outputs::lines_main_push(&format!(
                                    "    eval_neq__u24 ._cmpres .{}_{} .{}_{}",
                                    stk_basename, stk_prev, stk_basename, stk_cur
                                ));
                                outputs::lines_main_push(&format!(
                                    "    equals__u24_bool .{}_{} ._cmpres",
                                    stk_basename, stk_prev
                                ));
                            }
                        }
                        _ => {
                            _ = errmsg(
                                ln_no,
                                &format!(
                                    "Stack elements of size `{}` not currently supported.",
                                    req_elem_sz
                                ),
                            );
                            return Err(VError::Handled);
                        }
                    }
                }
                "&&" => {
                    if !can_compare {
                        _ = errmsg(
                            ln_no,
                            &format!("Compare operator `{}` is not allowed here.", epart0),
                        );
                        return Err(VError::Handled);
                    }
                    match req_elem_sz {
                        1 => {
                            if write_output {
                                outputs::lines_main_push(&format!(
                                    "    eval_logi_and__u8 .{}_{} .{}_{} .{}_{}",
                                    stk_basename,
                                    stk_prev,
                                    stk_basename,
                                    stk_prev,
                                    stk_basename,
                                    stk_cur
                                ));
                            }
                        }
                        2 => {
                            if write_output {
                                outputs::lines_main_push(&format!(
                                    "    eval_logi_and__u16 ._cmpres .{}_{} .{}_{}",
                                    stk_basename, stk_prev, stk_basename, stk_cur
                                ));
                                outputs::lines_main_push(&format!(
                                    "    equals__u16_bool .{}_{} ._cmpres",
                                    stk_basename, stk_prev
                                ));
                            }
                        }
                        3 => {
                            if write_output {
                                outputs::lines_main_push(&format!(
                                    "    eval_logi_and__u24 ._cmpres .{}_{} .{}_{}",
                                    stk_basename, stk_prev, stk_basename, stk_cur
                                ));
                                outputs::lines_main_push(&format!(
                                    "    equals__u24_bool .{}_{} ._cmpres",
                                    stk_basename, stk_prev
                                ));
                            }
                        }
                        _ => {
                            _ = errmsg(
                                ln_no,
                                &format!(
                                    "Stack elements of size `{}` not currently supported.",
                                    req_elem_sz
                                ),
                            );
                            return Err(VError::Handled);
                        }
                    }
                }
                "||" => {
                    if !can_compare {
                        _ = errmsg(
                            ln_no,
                            &format!("Compare operator `{}` is not allowed here.", epart0),
                        );
                        return Err(VError::Handled);
                    }
                    match req_elem_sz {
                        1 => {
                            if write_output {
                                outputs::lines_main_push(&format!(
                                    "    eval_logi_or__u8 .{}_{} .{}_{} .{}_{}",
                                    stk_basename,
                                    stk_prev,
                                    stk_basename,
                                    stk_prev,
                                    stk_basename,
                                    stk_cur
                                ));
                            }
                        }
                        2 => {
                            if write_output {
                                outputs::lines_main_push(&format!(
                                    "    eval_logi_or__u16 ._cmpres .{}_{} .{}_{}",
                                    stk_basename, stk_prev, stk_basename, stk_cur
                                ));
                                outputs::lines_main_push(&format!(
                                    "    equals__u16_bool .{}_{} ._cmpres",
                                    stk_basename, stk_prev
                                ));
                            }
                        }
                        3 => {
                            if write_output {
                                outputs::lines_main_push(&format!(
                                    "    eval_logi_or__u24 ._cmpres .{}_{} .{}_{}",
                                    stk_basename, stk_prev, stk_basename, stk_cur
                                ));
                                outputs::lines_main_push(&format!(
                                    "    equals__u24_bool .{}_{} ._cmpres",
                                    stk_basename, stk_prev
                                ));
                            }
                        }
                        _ => {
                            _ = errmsg(
                                ln_no,
                                &format!(
                                    "Stack elements of size `{}` not currently supported.",
                                    req_elem_sz
                                ),
                            );
                            return Err(VError::Handled);
                        }
                    }
                }
                _ => {
                    _ = errmsg(ln_no, &format!("Unhandled operation type `{}`.", epart0));
                    return Err(VError::Handled);
                }
            }
            cur_stk_sz -= 1;
            continue;
        }

        let epart_is_ref: bool = epart0.starts_with("@");
        let epart = match epart_is_ref {
            true => &epart0[1..],
            false => &epart0,
        };
        let epart_type = evalpart::get_basetype(ln_no, &epart, true, true);
        let epart_ptr_str = match evalpart::is_direct_deref(&epart) {
            true => "ptr".to_string(),
            false => match epart_type {
                Ok(ref epart_str) => {
                    if epart_str.ends_with(":ptr") {
                        "ptr".to_string()
                    } else {
                        "".to_string()
                    }
                }
                Err(_) => "".to_string(),
            },
        };
        check::invalid_indexing(ln_no, &epart0)?;

        if write_output {
            match epart_type {
                Ok(vtype) => {
                    let resolved_arg: String;
                    if epart_is_ref {
                        // we are getting a pointer address instead of underlying value
                        if !vtype.ends_with(":ptr") {
                            _ = errmsg(
                                ln_no,
                                &format!("Unsupported reference of `{}` in eval.", epart0),
                            );
                            return Err(VError::Handled);
                        }
                        resolved_arg = format!(".{epart}");

                        if req_elem_sz == 2 {
                            outputs::lines_main_push(&format!(
                                "    equals__u16_ptr .{}_{} {}",
                                stk_basename, cur_stk_sz, resolved_arg
                            ));
                        } else if req_elem_sz == 3 {
                            outputs::lines_main_push(&format!(
                                "    equals__u24_ptr .{}_{} {}",
                                stk_basename, cur_stk_sz, resolved_arg
                            ));
                        } else {
                            _ = errmsg(
                                ln_no,
                                &format!(
                                    "Stack elements of size `{}` not currently supported.",
                                    req_elem_sz
                                ),
                            );
                            return Err(VError::Handled);
                        }
                    } else if vtype == "char" || vtype == "char:ptr" {
                        if vtype == "char:ptr" {
                            resolved_arg = format!(".{epart}");
                        } else {
                            resolved_arg = fn_args::get_char_value_str(ln_no, epart, true)?;
                        }

                        if req_elem_sz == 1 {
                            outputs::lines_main_push(&format!(
                                "    equals__u8_u8{} .{}_{} {}",
                                epart_ptr_str, stk_basename, cur_stk_sz, resolved_arg
                            ));
                        } else if req_elem_sz == 2 {
                            outputs::lines_main_push(&format!(
                                "    equals__u16_u8{} .{}_{} {}",
                                epart_ptr_str, stk_basename, cur_stk_sz, resolved_arg
                            ));
                        } else if req_elem_sz == 3 {
                            outputs::lines_main_push(&format!(
                                "    equals__u24_u8{} .{}_{} {}",
                                epart_ptr_str, stk_basename, cur_stk_sz, resolved_arg
                            ));
                        } else {
                            _ = errmsg(
                                ln_no,
                                &format!(
                                    "Stack elements of size `{}` not currently supported (2).",
                                    req_elem_sz
                                ),
                            );
                            return Err(VError::Handled);
                        }
                    } else if vtype == "u8" || vtype == "u8:ptr" {
                        if vtype == "u8:ptr" {
                            resolved_arg = format!(".{epart}");
                        } else if evalpart::is_subbyte_access(epart) {
                            resolved_arg = format!(".{}", get::subbyte_varname(epart));
                        } else {
                            resolved_arg = fn_args::get_u8_value_str(ln_no, epart, true)?;
                        }

                        if evalpart::is_subbyte_access(epart) {
                            let eq_fn = match req_elem_sz {
                                1 => format!("equals__u8_sb{epart_ptr_str}"),
                                2 => format!("equals__u16_sb{epart_ptr_str}"),
                                3 => format!("equals__u24_sb{epart_ptr_str}"),
                                _ => {
                                    _ = errmsg(
                                        ln_no,
                                        &format!(
                                            "Stack elements of size `{}` not currently supported.",
                                            req_elem_sz
                                        ),
                                    );
                                    return Err(VError::Handled);
                                }
                            };
                            let subbyte_no = get::subbyte_no(epart, ln_no)?;
                            let subbyte_vname = get::subbyte_varname(epart);

                            //----------------------------------------------------------------------//
                            // Check to make sure we aren't accessing beyond the range of the value //
                            //----------------------------------------------------------------------//
                            let subbyte_vtype =
                                evalpart::get_basetype(ln_no, &subbyte_vname, true, true)?;
                            match subbyte_no {
                                0 => {}
                                1 => match &subbyte_vtype[..] {
                                    "u8" | "i8" | "char" | "bool" => {
                                        _ = errmsg(
                                        ln_no,
                                        &format!(
                                            "Sub-byte {} exceeds range of binding `{}`, which is type `{}`.",
                                            subbyte_no, subbyte_vname, subbyte_vtype,
                                        ),
                                    );
                                        return Err(VError::Handled);
                                    }
                                    _ => {}
                                },
                                2 => match &subbyte_vtype[..] {
                                    "u16" | "i16" => {
                                        _ = errmsg(
                                        ln_no,
                                        &format!(
                                            "Sub-byte {} exceeds range of binding `{}`, which is type `{}`.",
                                            subbyte_no, subbyte_vname, subbyte_vtype,
                                        ),
                                    );
                                        return Err(VError::Handled);
                                    }
                                    _ => {}
                                },
                                3 => match &subbyte_vtype[..] {
                                    "u24" | "i24" => {
                                        _ = errmsg(
                                        ln_no,
                                        &format!(
                                            "Sub-byte {} exceeds range of binding `{}`, which is type `{}`.",
                                            subbyte_no, subbyte_vname, subbyte_vtype,
                                        ),
                                    );
                                        return Err(VError::Handled);
                                    }
                                    _ => {}
                                },
                                _ => {
                                    _ = errmsg(
                                    ln_no,
                                    &format!(
                                        "Sub-byte {} exceeds range of binding `{}`, which is type `{}`.",
                                        subbyte_no, subbyte_vname, subbyte_vtype,
                                    ));
                                    return Err(VError::Handled);
                                }
                            }

                            outputs::push_var_bind_event(&subbyte_vname, ln_no, "use");

                            outputs::lines_main_push(&format!(
                                "    {} .{}_{} {} {}",
                                eq_fn, stk_basename, cur_stk_sz, resolved_arg, subbyte_no,
                            ));
                            //
                        } else {
                            let eq_fn = match req_elem_sz {
                                1 => format!("equals__u8_u8{epart_ptr_str}"),
                                2 => format!("equals__u16_u8{epart_ptr_str}"),
                                3 => format!("equals__u24_u8{epart_ptr_str}"),
                                _ => {
                                    _ = errmsg(
                                        ln_no,
                                        &format!(
                                            "Stack elements of size `{}` not currently supported.",
                                            req_elem_sz
                                        ),
                                    );
                                    return Err(VError::Handled);
                                }
                            };
                            outputs::lines_main_push(&format!(
                                "    {} .{}_{} {}",
                                eq_fn, stk_basename, cur_stk_sz, resolved_arg
                            ));
                        }
                    } else if vtype == "u16" || vtype == "u16:ptr" {
                        if vtype == "u16:ptr" {
                            resolved_arg = format!(".{epart}");
                        } else {
                            resolved_arg = fn_args::get_u16_value_str(ln_no, epart, true)?;
                        }

                        let eq_fn = match req_elem_sz {
                            2 => format!("equals__u16_u16{epart_ptr_str}"),
                            3 => format!("equals__u24_u16{epart_ptr_str}"),
                            _ => {
                                _ = errmsg(
                                    ln_no,
                                    &format!(
                                        "Stack elements of size `{}` not currently supported.",
                                        req_elem_sz
                                    ),
                                );
                                return Err(VError::Handled);
                            }
                        };
                        outputs::lines_main_push(&format!(
                            "    {} .{}_{} {}",
                            eq_fn, stk_basename, cur_stk_sz, resolved_arg
                        ));
                    } else if vtype == "addr:data" {
                        resolved_arg = fn_args::resolve_supplied_arg(ln_no, epart, true)?;

                        let part_stop = epart.len() - 1;
                        let part_var = epart[..part_stop].to_string();
                        outputs::push_var_bind_event(&part_var, ln_no, "use");

                        outputs::set_array_ptr_in_active_fn();
                        outputs::lines_main_push(&format!(
                            "    equals__ptr_dataaddr .{}_{} {}",
                            stk_basename, cur_stk_sz, resolved_arg
                        ));
                    } else if vtype == "u24" || vtype == "u24:ptr" {
                        if vtype == "u24:ptr" {
                            resolved_arg = format!(".{epart}");
                        } else {
                            resolved_arg = fn_args::get_u24_value_str(ln_no, epart, true)?;
                        }

                        match req_elem_sz {
                            3 => {
                                outputs::lines_main_push(&format!(
                                    "    equals__u24_u24{} .{}_{} {}",
                                    epart_ptr_str, stk_basename, cur_stk_sz, resolved_arg
                                ));
                            }
                            _ => {
                                _ = errmsg(
                                    ln_no,
                                    &format!(
                                        "Stack elements of size `{}` not currently supported.",
                                        req_elem_sz
                                    ),
                                );
                                return Err(VError::Handled);
                            }
                        }
                    } else {
                        _ = errmsg(
                            ln_no,
                            &format!("Unsupported element `{}`; type `{}`.", &epart, vtype),
                        );
                        return Err(VError::Handled);
                    }
                }
                Err(_) => {
                    check::is_unincluded_global(ln_no, epart)?;

                    if fn_args::is_type_u8(ln_no, epart, true) {
                        let eq_fn = match req_elem_sz {
                            1 => "equals__u8_u8".to_string(),
                            2 => "equals__u16_u8".to_string(),
                            3 => "equals__u24_u8".to_string(),
                            _ => {
                                _ = errmsg(
                                    ln_no,
                                    &format!(
                                        "Stack elements of size `{}` not currently supported.",
                                        req_elem_sz
                                    ),
                                );
                                return Err(VError::Handled);
                            }
                        };
                        outputs::lines_main_push(&format!(
                            "    {} .{}_{} {}",
                            eq_fn, stk_basename, cur_stk_sz, epart
                        ));
                    //
                    } else if fn_args::is_type_char(ln_no, epart, true) {
                        if req_elem_sz == 1 {
                            outputs::lines_main_push(&format!(
                                "    equals__u8_char .{}_{} {}",
                                stk_basename, cur_stk_sz, epart
                            ));
                        } else if req_elem_sz == 2 {
                            outputs::lines_main_push(&format!(
                                "    equals__u16_char .{}_{} {}",
                                stk_basename, cur_stk_sz, epart
                            ));
                        } else if req_elem_sz == 3 {
                            outputs::lines_main_push(&format!(
                                "    equals__u24_char .{}_{} {}",
                                stk_basename, cur_stk_sz, epart
                            ));
                        } else {
                            _ = errmsg(
                                ln_no,
                                &format!(
                                    "Stack elements of size `{}` not currently supported (4).",
                                    req_elem_sz
                                ),
                            );
                            return Err(VError::Handled);
                        }
                    } else if fn_args::is_type_u16(ln_no, epart, true) {
                        let eq_fn = match req_elem_sz {
                            2 => "equals__u16_u16".to_string(),
                            3 => "equals__u24_u16".to_string(),
                            _ => {
                                _ = errmsg(
                                    ln_no,
                                    &format!(
                                        "Stack elements of size `{}` not currently supported.",
                                        req_elem_sz
                                    ),
                                );
                                return Err(VError::Handled);
                            }
                        };
                        outputs::lines_main_push(&format!(
                            "    {} .{}_{} {}",
                            eq_fn, stk_basename, cur_stk_sz, epart
                        ));
                        //
                    } else if fn_args::is_type_u24(ln_no, epart, true) {
                        match req_elem_sz {
                            3 => {
                                outputs::lines_main_push(&format!(
                                    "    equals__u24_u24 .{}_{} {}",
                                    stk_basename, cur_stk_sz, epart
                                ));
                            }
                            _ => {
                                _ = errmsg(
                                    ln_no,
                                    &format!(
                                        "Stack elements of size `{}` not currently supported.",
                                        req_elem_sz
                                    ),
                                );
                                return Err(VError::Handled);
                            }
                        }
                    } else {
                        _ = errmsg(
                            ln_no,
                            &format!("Undeclared-variable/Unsupported-value `{}` in eval.", epart),
                        );
                        return Err(VError::Handled);
                    }
                }
            }
        }
        cur_stk_sz += 1;
    }

    return Ok((req_elem_sz, may_fail));
}
