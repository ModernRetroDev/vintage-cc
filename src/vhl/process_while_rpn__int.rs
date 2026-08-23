use crate::vhl::check;
use crate::vhl::evalpart;
use crate::vhl::fn_args;
use crate::vhl::outputs;

use crate::vhl::errmsg::errmsg;
use crate::vhl::errmsg::VError;
use crate::vhl::line_part::LinePart;

pub fn as_while_int_eval(part: LinePart, _line: &str) -> Result<(), VError> {
    let mut next: LinePart;
    let mut eval_parts: Vec<String> = Vec::new();
    let mut loop_label: Option<String> = None;
    let mut cur_stk_sz: u8 = 0;
    let mut req_stk_sz: u8 = 0;
    let mut req_elem_sz: u8 = 1;

    next = part.clone();
    if next.next != "while" {
        return errmsg(
            part.ln_no,
            &format!("Expected `while` got `{}`.", next.next),
        );
    }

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

        eval_parts.push(next.next.clone());
    }

    //------------------------------------------------------------------------//
    // Determine the stack size required to accomplish this calculation.      //
    //------------------------------------------------------------------------//
    for epart in &eval_parts {
        if evalpart::is_compare_op(&epart) {
            if req_stk_sz == 0 {
                return errmsg(
                    part.ln_no,
                    &format!("Operations can't be at start of RPN eval; got `{}`.", epart),
                );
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
        evalpart::check(part.ln_no, &epart)?;

        let epart_type = evalpart::get_basetype(part.ln_no, &epart, true, true);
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
                if fn_args::is_type_i8(part.ln_no, epart, true) {
                } else if fn_args::is_type_i16(part.ln_no, epart, true) {
                    if req_elem_sz < 2 {
                        req_elem_sz = 2;
                    }
                } else if fn_args::is_type_i24(part.ln_no, epart, true) {
                    if req_elem_sz < 3 {
                        req_elem_sz = 3;
                    }
                } else if epart.starts_with("@") {
                    if req_elem_sz < 2 {
                        req_elem_sz = 2;
                    }
                } else {
                    return errmsg(
                        part.ln_no,
                        &format!("Undeclared-variable/Unsupported-value `{}` in eval.", epart),
                    );
                }
            }
        }
    }

    outputs::set_cmpres_in_active_fn();
    outputs::update_active_fn_signed_stack(req_stk_sz, req_elem_sz);

    //------------------------------------------------------------------------//
    // Create the evaluation operations (in order)                            //
    //------------------------------------------------------------------------//
    let stk_basename: String = match req_elem_sz {
        1 => "_sstk_8".to_string(),
        2 => "_sstk_16".to_string(),
        3 => "_sstk_24".to_string(),
        _ => {
            return errmsg(
                part.ln_no,
                &format!(
                    "Stack elements of size `{}` not currently supported.",
                    req_elem_sz
                ),
            );
        }
    };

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

    cur_stk_sz = 0;
    for epart0 in &eval_parts {
        if evalpart::is_compare_op(&epart0) {
            if cur_stk_sz < 2 {
                return errmsg(
                    part.ln_no,
                    &format!(
                        "Operation `{}` not permitted on current stack of size`{}`.",
                        &epart0, cur_stk_sz
                    ),
                );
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
                            return errmsg(
                                part.ln_no,
                                &format!(
                                    "Stack elements of size `{}` not currently supported.",
                                    req_elem_sz
                                ),
                            );
                        }
                    };
                    outputs::lines_main_push(&format!(
                        "    {} .{}_{} .{}_{}",
                        math_fn, stk_basename, stk_prev, stk_basename, stk_cur
                    ));
                }
                "-" => {
                    let math_fn = match req_elem_sz {
                        1 => "minus_equals__i8_i8".to_string(),
                        2 => "minus_equals__i16_i16".to_string(),
                        3 => "minus_equals__i24_i24".to_string(),
                        _ => {
                            return errmsg(
                                part.ln_no,
                                &format!(
                                    "Stack elements of size `{}` not currently supported.",
                                    req_elem_sz
                                ),
                            );
                        }
                    };
                    outputs::lines_main_push(&format!(
                        "    {} .{}_{} .{}_{}",
                        math_fn, stk_basename, stk_prev, stk_basename, stk_cur
                    ));
                }
                "%" => {
                    let math_fn = match req_elem_sz {
                        1 => "modulus_equals__i8".to_string(),
                        2 => "modulus_equals__i16".to_string(),
                        3 => "modulus_equals__i24".to_string(),
                        _ => {
                            return errmsg(
                                part.ln_no,
                                &format!(
                                    "Stack elements of size `{}` not currently supported.",
                                    req_elem_sz
                                ),
                            );
                        }
                    };
                    outputs::lines_main_push(&format!(
                        "    {} .{}_{} .{}_{}",
                        math_fn, stk_basename, stk_prev, stk_basename, stk_cur
                    ));
                }
                "^" => {
                    let math_fn = match req_elem_sz {
                        1 => "bitwise_xor__i8".to_string(),
                        2 => "bitwise_xor__i16".to_string(),
                        3 => "bitwise_xor__i24".to_string(),
                        _ => {
                            return errmsg(
                                part.ln_no,
                                &format!(
                                    "Stack elements of size `{}` not currently supported.",
                                    req_elem_sz
                                ),
                            );
                        }
                    };
                    outputs::lines_main_push(&format!(
                        "    {} .{}_{} .{}_{}",
                        math_fn, stk_basename, stk_prev, stk_basename, stk_cur
                    ));
                }
                "|" => {
                    let math_fn = match req_elem_sz {
                        1 => "bitwise_or__i8".to_string(),
                        2 => "bitwise_or__i16".to_string(),
                        3 => "bitwise_or__i24".to_string(),
                        _ => {
                            return errmsg(
                                part.ln_no,
                                &format!(
                                    "Stack elements of size `{}` not currently supported.",
                                    req_elem_sz
                                ),
                            );
                        }
                    };
                    outputs::lines_main_push(&format!(
                        "    {} .{}_{} .{}_{}",
                        math_fn, stk_basename, stk_prev, stk_basename, stk_cur
                    ));
                }
                "&" => {
                    let math_fn = match req_elem_sz {
                        1 => "bitwise_and__i8".to_string(),
                        2 => "bitwise_and__i16".to_string(),
                        3 => "bitwise_and__i24".to_string(),
                        _ => {
                            return errmsg(
                                part.ln_no,
                                &format!(
                                    "Stack elements of size `{}` not currently supported.",
                                    req_elem_sz
                                ),
                            );
                        }
                    };
                    outputs::lines_main_push(&format!(
                        "    {} .{}_{} .{}_{}",
                        math_fn, stk_basename, stk_prev, stk_basename, stk_cur
                    ));
                }
                "<<" => {
                    let math_fn = match req_elem_sz {
                        1 => "lshift__i8_n".to_string(),
                        2 => "lshift__i16_n".to_string(),
                        3 => "lshift__i24_n".to_string(),
                        _ => {
                            return errmsg(
                                part.ln_no,
                                &format!(
                                    "Stack elements of size `{}` not currently supported.",
                                    req_elem_sz
                                ),
                            );
                        }
                    };
                    outputs::lines_main_push(&format!(
                        "    {} .{}_{} .{}_{}",
                        math_fn, stk_basename, stk_prev, stk_basename, stk_cur
                    ));
                }
                ">>" => {
                    let math_fn = match req_elem_sz {
                        1 => "rshift__i8_n".to_string(),
                        2 => "rshift__i16_n".to_string(),
                        3 => "rshift__i24_n".to_string(),
                        _ => {
                            return errmsg(
                                part.ln_no,
                                &format!(
                                    "Stack elements of size `{}` not currently supported.",
                                    req_elem_sz
                                ),
                            );
                        }
                    };
                    outputs::lines_main_push(&format!(
                        "    {} .{}_{} .{}_{}",
                        math_fn, stk_basename, stk_prev, stk_basename, stk_cur
                    ));
                }
                "<" => match req_elem_sz {
                    1 => {
                        outputs::lines_main_push(&format!(
                            "    eval_lt__i8 .{}_{} .{}_{} .{}_{}",
                            stk_basename, stk_prev, stk_basename, stk_prev, stk_basename, stk_cur
                        ));
                    }
                    2 => {
                        outputs::lines_main_push(&format!(
                            "    eval_lt__i16 ._cmpres .{}_{} .{}_{}",
                            stk_basename, stk_prev, stk_basename, stk_cur
                        ));
                        outputs::lines_main_push(&format!(
                            "    equals__i16_bool .{}_{} ._cmpres",
                            stk_basename, stk_prev
                        ));
                    }
                    3 => {
                        outputs::lines_main_push(&format!(
                            "    eval_lt__i24 ._cmpres .{}_{} .{}_{}",
                            stk_basename, stk_prev, stk_basename, stk_cur
                        ));
                        outputs::lines_main_push(&format!(
                            "    equals__i24_bool .{}_{} ._cmpres",
                            stk_basename, stk_prev
                        ));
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
                },
                ">" => match req_elem_sz {
                    1 => {
                        outputs::lines_main_push(&format!(
                            "    eval_gt__i8 .{}_{} .{}_{} .{}_{}",
                            stk_basename, stk_prev, stk_basename, stk_prev, stk_basename, stk_cur
                        ));
                    }
                    2 => {
                        outputs::lines_main_push(&format!(
                            "    eval_gt__i16 ._cmpres .{}_{} .{}_{}",
                            stk_basename, stk_prev, stk_basename, stk_cur
                        ));
                        outputs::lines_main_push(&format!(
                            "    equals__i16_bool .{}_{} ._cmpres",
                            stk_basename, stk_prev
                        ));
                    }
                    3 => {
                        outputs::lines_main_push(&format!(
                            "    eval_gt__i24 ._cmpres .{}_{} .{}_{}",
                            stk_basename, stk_prev, stk_basename, stk_cur
                        ));
                        outputs::lines_main_push(&format!(
                            "    equals__i24_bool .{}_{} ._cmpres",
                            stk_basename, stk_prev
                        ));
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
                },
                "<=" => match req_elem_sz {
                    1 => {
                        outputs::lines_main_push(&format!(
                            "    eval_lteq__i8 .{}_{} .{}_{} .{}_{}",
                            stk_basename, stk_prev, stk_basename, stk_prev, stk_basename, stk_cur
                        ));
                    }
                    2 => {
                        outputs::lines_main_push(&format!(
                            "    eval_lteq__i16 ._cmpres .{}_{} .{}_{}",
                            stk_basename, stk_prev, stk_basename, stk_cur
                        ));
                        outputs::lines_main_push(&format!(
                            "    equals__i16_bool .{}_{} ._cmpres",
                            stk_basename, stk_prev
                        ));
                    }
                    3 => {
                        outputs::lines_main_push(&format!(
                            "    eval_lteq__i24 ._cmpres .{}_{} .{}_{}",
                            stk_basename, stk_prev, stk_basename, stk_cur
                        ));
                        outputs::lines_main_push(&format!(
                            "    equals__i24_bool .{}_{} ._cmpres",
                            stk_basename, stk_prev
                        ));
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
                },
                ">=" => match req_elem_sz {
                    1 => {
                        outputs::lines_main_push(&format!(
                            "    eval_gteq__i8 .{}_{} .{}_{} .{}_{}",
                            stk_basename, stk_prev, stk_basename, stk_prev, stk_basename, stk_cur
                        ));
                    }
                    2 => {
                        outputs::lines_main_push(&format!(
                            "    eval_gteq__i16 ._cmpres .{}_{} .{}_{}",
                            stk_basename, stk_prev, stk_basename, stk_cur
                        ));
                        outputs::lines_main_push(&format!(
                            "    equals__i16_bool .{}_{} ._cmpres",
                            stk_basename, stk_prev
                        ));
                    }
                    3 => {
                        outputs::lines_main_push(&format!(
                            "    eval_gteq__i24 ._cmpres .{}_{} .{}_{}",
                            stk_basename, stk_prev, stk_basename, stk_cur
                        ));
                        outputs::lines_main_push(&format!(
                            "    equals__i24_bool .{}_{} ._cmpres",
                            stk_basename, stk_prev
                        ));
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
                },
                "==" => match req_elem_sz {
                    1 => {
                        outputs::lines_main_push(&format!(
                            "    eval_eq__i8 .{}_{} .{}_{} .{}_{}",
                            stk_basename, stk_prev, stk_basename, stk_prev, stk_basename, stk_cur
                        ));
                    }
                    2 => {
                        outputs::lines_main_push(&format!(
                            "    eval_eq__i16 ._cmpres .{}_{} .{}_{}",
                            stk_basename, stk_prev, stk_basename, stk_cur
                        ));
                        outputs::lines_main_push(&format!(
                            "    equals__i16_bool .{}_{} ._cmpres",
                            stk_basename, stk_prev
                        ));
                    }
                    3 => {
                        outputs::lines_main_push(&format!(
                            "    eval_eq__i24 ._cmpres .{}_{} .{}_{}",
                            stk_basename, stk_prev, stk_basename, stk_cur
                        ));
                        outputs::lines_main_push(&format!(
                            "    equals__i24_bool .{}_{} ._cmpres",
                            stk_basename, stk_prev
                        ));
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
                },
                "!=" => match req_elem_sz {
                    1 => {
                        outputs::lines_main_push(&format!(
                            "    eval_neq__i8 .{}_{} .{}_{} .{}_{}",
                            stk_basename, stk_prev, stk_basename, stk_prev, stk_basename, stk_cur
                        ));
                    }
                    2 => {
                        outputs::lines_main_push(&format!(
                            "    eval_neq__i16 ._cmpres .{}_{} .{}_{}",
                            stk_basename, stk_prev, stk_basename, stk_cur
                        ));
                        outputs::lines_main_push(&format!(
                            "    equals__i16_bool .{}_{} ._cmpres",
                            stk_basename, stk_prev
                        ));
                    }
                    3 => {
                        outputs::lines_main_push(&format!(
                            "    eval_neq__i24 ._cmpres .{}_{} .{}_{}",
                            stk_basename, stk_prev, stk_basename, stk_cur
                        ));
                        outputs::lines_main_push(&format!(
                            "    equals__i24_bool .{}_{} ._cmpres",
                            stk_basename, stk_prev
                        ));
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
                },
                "&&" => match req_elem_sz {
                    1 => {
                        outputs::lines_main_push(&format!(
                            "    eval_logi_and__i8 .{}_{} .{}_{} .{}_{}",
                            stk_basename, stk_prev, stk_basename, stk_prev, stk_basename, stk_cur
                        ));
                    }
                    2 => {
                        outputs::lines_main_push(&format!(
                            "    eval_logi_and__i16 ._cmpres .{}_{} .{}_{}",
                            stk_basename, stk_prev, stk_basename, stk_cur
                        ));
                        outputs::lines_main_push(&format!(
                            "    equals__i16_bool .{}_{} ._cmpres",
                            stk_basename, stk_prev
                        ));
                    }
                    3 => {
                        outputs::lines_main_push(&format!(
                            "    eval_logi_and__i24 ._cmpres .{}_{} .{}_{}",
                            stk_basename, stk_prev, stk_basename, stk_cur
                        ));
                        outputs::lines_main_push(&format!(
                            "    equals__i24_bool .{}_{} ._cmpres",
                            stk_basename, stk_prev
                        ));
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
                },
                _ => {
                    return errmsg(
                        part.ln_no,
                        &format!("Unhandled operation type `{}`.", epart0),
                    );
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
        let epart_type = evalpart::get_basetype(part.ln_no, &epart, true, true);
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

        match epart_type {
            Ok(vtype) => {
                let resolved_arg: String;
                if epart_is_ref {
                    // we are getting a pointer address instead of underlying value
                    if !vtype.ends_with(":ptr") {
                        return errmsg(
                            part.ln_no,
                            &format!("Unsupported reference of `{}` in eval.", epart0),
                        );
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
                        return errmsg(
                            part.ln_no,
                            &format!(
                                "Stack elements of size `{}` not currently supported.",
                                req_elem_sz
                            ),
                        );
                    }
                } else if vtype == "i8" || vtype == "i8:ptr" {
                    resolved_arg = fn_args::get_i8_value_str(part.ln_no, epart, true)?;

                    let eq_fn: String;
                    match req_elem_sz {
                        1 => {
                            eq_fn = format!("equals__i8_i8{epart_ptr_str}");
                        }
                        2 => {
                            eq_fn = format!("equals__i16_i8{epart_ptr_str}");
                        }
                        3 => {
                            eq_fn = format!("equals__i24_i8{epart_ptr_str}");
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
                    outputs::lines_main_push(&format!(
                        "    {} .{}_{} {}",
                        eq_fn, stk_basename, cur_stk_sz, resolved_arg
                    ));
                } else if vtype == "i16" || vtype == "i16:ptr" {
                    resolved_arg = fn_args::get_i16_value_str(part.ln_no, epart, true)?;

                    let eq_fn: String;
                    match req_elem_sz {
                        2 => {
                            eq_fn = format!("equals__i16_i16{epart_ptr_str}");
                        }
                        3 => {
                            eq_fn = format!("equals__i24_i16{epart_ptr_str}");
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
                    outputs::lines_main_push(&format!(
                        "    {} .{}_{} {}",
                        eq_fn, stk_basename, cur_stk_sz, resolved_arg
                    ));
                } else if vtype == "i24" || vtype == "i24:ptr" {
                    resolved_arg = fn_args::get_i24_value_str(part.ln_no, epart, true)?;

                    match req_elem_sz {
                        3 => {
                            outputs::lines_main_push(&format!(
                                "    equals__i24_i24{} .{}_{} {}",
                                epart_ptr_str, stk_basename, cur_stk_sz, resolved_arg
                            ));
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
                } else {
                    return errmsg(
                        part.ln_no,
                        &format!("Unsupported element `{}`; type `{}`.", &epart, vtype),
                    );
                }
            }
            Err(_) => {
                if fn_args::is_type_i8(part.ln_no, epart, true) {
                    let eq_fn: String;
                    match req_elem_sz {
                        1 => {
                            eq_fn = "equals__i8_i8".to_string();
                        }
                        2 => {
                            eq_fn = "equals__i16_i8".to_string();
                        }
                        3 => {
                            eq_fn = "equals__i24_i8".to_string();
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
                    outputs::lines_main_push(&format!(
                        "    {} .{}_{} {}",
                        eq_fn, stk_basename, cur_stk_sz, epart
                    ));
                    //
                } else if fn_args::is_type_i16(part.ln_no, epart, true) {
                    let eq_fn: String;
                    match req_elem_sz {
                        2 => {
                            eq_fn = "equals__i16_i16".to_string();
                        }
                        3 => {
                            eq_fn = "equals__i24_i16".to_string();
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
                    outputs::lines_main_push(&format!(
                        "    {} .{}_{} {}",
                        eq_fn, stk_basename, cur_stk_sz, epart
                    ));
                    //
                } else if fn_args::is_type_i24(part.ln_no, epart, true) {
                    match req_elem_sz {
                        3 => {
                            outputs::lines_main_push(&format!(
                                "    equals__i24_i24 .{}_{} {}",
                                stk_basename, cur_stk_sz, epart
                            ));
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
                } else {
                    return errmsg(
                        part.ln_no,
                        &format!("Undeclared-variable/Unsupported-value `{}` in eval.", epart),
                    );
                }
            }
        }
        cur_stk_sz += 1;
    }

    match req_elem_sz {
        1 => {
            outputs::lines_main_push(&format!("    eval_nzero__i8 ._cmpres .{}_0", stk_basename));
        }
        2 => {
            outputs::lines_main_push(&format!("    eval_nzero__i16 ._cmpres .{}_0", stk_basename));
        }
        3 => {
            outputs::lines_main_push(&format!("    eval_nzero__i24 ._cmpres .{}_0", stk_basename));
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
