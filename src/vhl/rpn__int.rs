use crate::vhl::check;
use crate::vhl::evalpart;
use crate::vhl::fn_args;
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

    may_fail = match eval_rpn_int(part, _line, can_compare, req_elem_sz0, trailing_eval, false) {
        Ok((_, mf)) => mf,
        Err(_) => {
            return Err(VError::Handled);
        }
    };
    return Ok(may_fail);
}

pub fn eval_rpn_int(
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

        let epart_type = evalpart::get_basetype(ln_no, &epart, true, true);
        match epart_type {
            Ok(vtype) => {
                if vtype == "i16" || vtype == "i16:ptr" {
                    if req_elem_sz < 2 {
                        req_elem_sz = 2;
                    }
                } else if vtype == "i24" || vtype == "i24:ptr" {
                    if req_elem_sz < 3 {
                        req_elem_sz = 3;
                    }
                }
            }
            Err(_) => {
                if fn_args::is_type_i8(ln_no, epart, true) {
                } else if fn_args::is_type_i16(ln_no, epart, true) {
                    if req_elem_sz < 2 {
                        req_elem_sz = 2;
                    }
                } else if fn_args::is_type_i24(ln_no, epart, true) {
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

    outputs::update_active_fn_signed_stack(req_stk_sz, req_elem_sz);

    //------------------------------------------------------------------------//
    // Create the evaluation operations (in order)                            //
    //------------------------------------------------------------------------//
    let stk_basename: String = match req_elem_sz {
        1 => "_sstk_8".to_string(),
        2 => "_sstk_16".to_string(),
        3 => "_sstk_24".to_string(),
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
                        1 => "plus_equals__i8_i8".to_string(),
                        2 => "plus_equals__i16_i16".to_string(),
                        3 => "plus_equals__i24_i24".to_string(),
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
                        1 => "minus_equals__i8_i8".to_string(),
                        2 => "minus_equals__i16_i16".to_string(),
                        3 => "minus_equals__i24_i24".to_string(),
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
                        1 => "modulus_equals__i8".to_string(),
                        2 => "modulus_equals__i16".to_string(),
                        3 => "modulus_equals__i24".to_string(),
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
                        1 => "divide_equals__i8".to_string(),
                        2 => "divide_equals__i16".to_string(),
                        3 => "divide_equals__i24".to_string(),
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
                        1 => "multiply_equals__i8".to_string(),
                        2 => "multiply_equals__i16".to_string(),
                        3 => "multiply_equals__i24".to_string(),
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
                        1 => "bitwise_xor__i8".to_string(),
                        2 => "bitwise_xor__i16".to_string(),
                        3 => "bitwise_xor__i24".to_string(),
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
                        1 => "bitwise_or__i8".to_string(),
                        2 => "bitwise_or__i16".to_string(),
                        3 => "bitwise_or__i24".to_string(),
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
                        1 => "bitwise_and__i8".to_string(),
                        2 => "bitwise_and__i16".to_string(),
                        3 => "bitwise_and__i24".to_string(),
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
                        1 => "lshift__i8_n".to_string(),
                        2 => "lshift__i16_n".to_string(),
                        3 => "lshift__i24_n".to_string(),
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
                        1 => "rshift__i8_n".to_string(),
                        2 => "rshift__i16_n".to_string(),
                        3 => "rshift__i24_n".to_string(),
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
                                    "    eval_lt__i8 .{}_{} .{}_{} .{}_{}",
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
                                    "    eval_lt__i16 ._cmpres .{}_{} .{}_{}",
                                    stk_basename, stk_prev, stk_basename, stk_cur
                                ));
                                outputs::lines_main_push(&format!(
                                    "    equals__i16_bool .{}_{} ._cmpres",
                                    stk_basename, stk_prev
                                ));
                            }
                        }
                        3 => {
                            if write_output {
                                outputs::lines_main_push(&format!(
                                    "    eval_lt__i24 ._cmpres .{}_{} .{}_{}",
                                    stk_basename, stk_prev, stk_basename, stk_cur
                                ));
                                outputs::lines_main_push(&format!(
                                    "    equals__i24_bool .{}_{} ._cmpres",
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
                                    "    eval_gt__i8 .{}_{} .{}_{} .{}_{}",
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
                                    "    eval_gt__i16 ._cmpres .{}_{} .{}_{}",
                                    stk_basename, stk_prev, stk_basename, stk_cur
                                ));
                                outputs::lines_main_push(&format!(
                                    "    equals__i16_bool .{}_{} ._cmpres",
                                    stk_basename, stk_prev
                                ));
                            }
                        }
                        3 => {
                            if write_output {
                                outputs::lines_main_push(&format!(
                                    "    eval_gt__i24 ._cmpres .{}_{} .{}_{}",
                                    stk_basename, stk_prev, stk_basename, stk_cur
                                ));
                                outputs::lines_main_push(&format!(
                                    "    equals__i24_bool .{}_{} ._cmpres",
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
                                    "    eval_lteq__i8 .{}_{} .{}_{} .{}_{}",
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
                                    "    eval_lteq__i16 ._cmpres .{}_{} .{}_{}",
                                    stk_basename, stk_prev, stk_basename, stk_cur
                                ));
                                outputs::lines_main_push(&format!(
                                    "    equals__i16_bool .{}_{} ._cmpres",
                                    stk_basename, stk_prev
                                ));
                            }
                        }
                        3 => {
                            if write_output {
                                outputs::lines_main_push(&format!(
                                    "    eval_lteq__i24 ._cmpres .{}_{} .{}_{}",
                                    stk_basename, stk_prev, stk_basename, stk_cur
                                ));
                                outputs::lines_main_push(&format!(
                                    "    equals__i24_bool .{}_{} ._cmpres",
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
                                    "    eval_gteq__i8 .{}_{} .{}_{} .{}_{}",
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
                                    "    eval_gteq__i16 ._cmpres .{}_{} .{}_{}",
                                    stk_basename, stk_prev, stk_basename, stk_cur
                                ));
                                outputs::lines_main_push(&format!(
                                    "    equals__i16_bool .{}_{} ._cmpres",
                                    stk_basename, stk_prev
                                ));
                            }
                        }
                        3 => {
                            if write_output {
                                outputs::lines_main_push(&format!(
                                    "    eval_gteq__i24 ._cmpres .{}_{} .{}_{}",
                                    stk_basename, stk_prev, stk_basename, stk_cur
                                ));
                                outputs::lines_main_push(&format!(
                                    "    equals__i24_bool .{}_{} ._cmpres",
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
                                    "    eval_eq__i8 .{}_{} .{}_{} .{}_{}",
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
                                    "    eval_eq__i16 ._cmpres .{}_{} .{}_{}",
                                    stk_basename, stk_prev, stk_basename, stk_cur
                                ));
                                outputs::lines_main_push(&format!(
                                    "    equals__i16_bool .{}_{} ._cmpres",
                                    stk_basename, stk_prev
                                ));
                            }
                        }
                        3 => {
                            if write_output {
                                outputs::lines_main_push(&format!(
                                    "    eval_eq__i24 ._cmpres .{}_{} .{}_{}",
                                    stk_basename, stk_prev, stk_basename, stk_cur
                                ));
                                outputs::lines_main_push(&format!(
                                    "    equals__i24_bool .{}_{} ._cmpres",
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
                                    "    eval_neq__i8 .{}_{} .{}_{} .{}_{}",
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
                                    "    eval_neq__i16 ._cmpres .{}_{} .{}_{}",
                                    stk_basename, stk_prev, stk_basename, stk_cur
                                ));
                                outputs::lines_main_push(&format!(
                                    "    equals__i16_bool .{}_{} ._cmpres",
                                    stk_basename, stk_prev
                                ));
                            }
                        }
                        3 => {
                            if write_output {
                                outputs::lines_main_push(&format!(
                                    "    eval_neq__i24 ._cmpres .{}_{} .{}_{}",
                                    stk_basename, stk_prev, stk_basename, stk_cur
                                ));
                                outputs::lines_main_push(&format!(
                                    "    equals__i24_bool .{}_{} ._cmpres",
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
                                    "    eval_logi_and__i8 .{}_{} .{}_{} .{}_{}",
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
                                    "    eval_logi_and__i16 ._cmpres .{}_{} .{}_{}",
                                    stk_basename, stk_prev, stk_basename, stk_cur
                                ));
                                outputs::lines_main_push(&format!(
                                    "    equals__i16_bool .{}_{} ._cmpres",
                                    stk_basename, stk_prev
                                ));
                            }
                        }
                        3 => {
                            if write_output {
                                outputs::lines_main_push(&format!(
                                    "    eval_logi_and__i24 ._cmpres .{}_{} .{}_{}",
                                    stk_basename, stk_prev, stk_basename, stk_cur
                                ));
                                outputs::lines_main_push(&format!(
                                    "    equals__i24_bool .{}_{} ._cmpres",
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
                                    "    eval_logi_or__i8 .{}_{} .{}_{} .{}_{}",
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
                                    "    eval_logi_or__i16 ._cmpres .{}_{} .{}_{}",
                                    stk_basename, stk_prev, stk_basename, stk_cur
                                ));
                                outputs::lines_main_push(&format!(
                                    "    equals__i16_bool .{}_{} ._cmpres",
                                    stk_basename, stk_prev
                                ));
                            }
                        }
                        3 => {
                            if write_output {
                                outputs::lines_main_push(&format!(
                                    "    eval_logi_or__i24 ._cmpres .{}_{} .{}_{}",
                                    stk_basename, stk_prev, stk_basename, stk_cur
                                ));
                                outputs::lines_main_push(&format!(
                                    "    equals__i24_bool .{}_{} ._cmpres",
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
        check::invalid_indexing(ln_no, epart0)?;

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
                                "    equals__i16_ptr .{}_{} {}",
                                stk_basename, cur_stk_sz, resolved_arg
                            ));
                        } else if req_elem_sz == 3 {
                            outputs::lines_main_push(&format!(
                                "    equals__i24_ptr .{}_{} {}",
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
                    } else if vtype == "i8" || vtype == "i8:ptr" {
                        if vtype == "i8:ptr" {
                            resolved_arg = format!(".{epart}");
                        } else {
                            resolved_arg = fn_args::get_i8_value_str(ln_no, epart, true)?;
                        }

                        let eq_fn = match req_elem_sz {
                            1 => format!("equals__i8_i8{epart_ptr_str}"),
                            2 => format!("equals__i16_i8{epart_ptr_str}"),
                            3 => format!("equals__i24_i8{epart_ptr_str}"),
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
                    } else if vtype == "i16" || vtype == "i16:ptr" {
                        if vtype == "i16:ptr" {
                            resolved_arg = format!(".{epart}");
                        } else {
                            resolved_arg = fn_args::get_i16_value_str(ln_no, epart, true)?;
                        }

                        let eq_fn = match req_elem_sz {
                            2 => format!("equals__i16_i16{epart_ptr_str}"),
                            3 => format!("equals__i24_i16{epart_ptr_str}"),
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
                    } else if vtype == "i24" || vtype == "i24:ptr" {
                        if vtype == "i24:ptr" {
                            resolved_arg = format!(".{epart}");
                        } else {
                            resolved_arg = fn_args::get_i24_value_str(ln_no, epart, true)?;
                        }

                        match req_elem_sz {
                            3 => {
                                outputs::lines_main_push(&format!(
                                    "    equals__i24_i24{} .{}_{} {}",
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
                    if fn_args::is_type_i8(ln_no, epart, true) {
                        let eq_fn = match req_elem_sz {
                            1 => "equals__i8_i8".to_string(),
                            2 => "equals__i16_i8".to_string(),
                            3 => "equals__i24_i8".to_string(),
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
                    } else if fn_args::is_type_i16(ln_no, epart, true) {
                        let eq_fn = match req_elem_sz {
                            2 => "equals__i16_i16".to_string(),
                            3 => "equals__i24_i16".to_string(),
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
                    } else if fn_args::is_type_i24(ln_no, epart, true) {
                        match req_elem_sz {
                            3 => {
                                outputs::lines_main_push(&format!(
                                    "    equals__i24_i24 .{}_{} {}",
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
        cur_stk_sz += 1;
    }

    return Ok((req_elem_sz, may_fail));
}
