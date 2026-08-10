use crate::vhl::check;
use crate::vhl::evalpart;
use crate::vhl::fn_args;
use crate::vhl::outputs;

use crate::vhl::errmsg::errmsg;
use crate::vhl::line_part::LinePart;

pub fn as_while_int_eval(part: LinePart, _line: &str) -> bool {
    let mut next: LinePart;
    let mut eval_parts: Vec<String> = Vec::new();
    let mut loop_label: Option<String> = None;
    let mut cur_stk_sz: u8 = 0;
    let mut req_stk_sz: u8 = 0;
    let mut req_elem_sz: u8 = 1;

    next = part.clone();
    if next.next != "while" {
        errmsg(
            part.ln_no,
            &format!("Expected `while` got `{}`.", next.next),
        );
        return true;
    }

    loop {
        next = next.get_next();
        if next.next == "" {
            break;
        }
        if next.next == "{" {
            // check for a loop label
            next = next.get_next();

            if next.next == "" {
                // In this case, the `{` was the final entry
            } else {
                let mut label_str: String = next.next.trim().to_string();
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
            break;
        } else if next.next.ends_with("{") {
            errmsg(
                part.ln_no,
                &format!("There must be at least one space between final operand and `{{`."),
            );
            return true;
        }

        eval_parts.push(next.next.clone());
    }

    //------------------------------------------------------------------------//
    // Determine the stack size required to accomplish this calculation.      //
    //------------------------------------------------------------------------//
    for epart in &eval_parts {
        if evalpart::is_compare_op(&epart) {
            if req_stk_sz == 0 {
                errmsg(
                    part.ln_no,
                    &format!("Operations can't be at start of RPN eval; got `{}`.", epart),
                );
                return true;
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
        if evalpart::check(part.ln_no, &epart) {
            return true;
        }

        let epart_type: Option<String> = evalpart::get_basetype(part.ln_no, &epart, true);

        match epart_type {
            Some(vtype) => {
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
            None => {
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
                    errmsg(
                        part.ln_no,
                        &format!("Undeclared-variable/Unsupported-value `{}` in eval.", epart),
                    );
                    return true;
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
            errmsg(
                part.ln_no,
                &format!(
                    "Stack elements of size `{}` not currently supported.",
                    req_elem_sz
                ),
            );
            return true;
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
                errmsg(
                    part.ln_no,
                    &format!(
                        "Operation `{}` not permitted on current stack of size`{}`.",
                        &epart0, cur_stk_sz
                    ),
                );
                return true;
            }

            let stk_prev: u8 = cur_stk_sz - 2;
            let stk_cur: u8 = cur_stk_sz - 1;
            match &epart0[..] {
                "+" => {
                    let math_fn: String;
                    match req_elem_sz {
                        1 => {
                            math_fn = "plus_equals__i8_i8".to_string();
                        }
                        2 => {
                            math_fn = "plus_equals__i16_i16".to_string();
                        }
                        3 => {
                            math_fn = "plus_equals__i24_i24".to_string();
                        }
                        _ => {
                            errmsg(
                                part.ln_no,
                                &format!(
                                    "Stack elements of size `{}` not currently supported.",
                                    req_elem_sz
                                ),
                            );
                            return true;
                        }
                    }
                    outputs::lines_main_push(&format!(
                        "    {} .{}_{} .{}_{}",
                        math_fn, stk_basename, stk_prev, stk_basename, stk_cur
                    ));
                }
                "-" => {
                    let math_fn: String;
                    match req_elem_sz {
                        1 => {
                            math_fn = "minus_equals__i8_i8".to_string();
                        }
                        2 => {
                            math_fn = "minus_equals__i16_i16".to_string();
                        }
                        3 => {
                            math_fn = "minus_equals__i24_i24".to_string();
                        }
                        _ => {
                            errmsg(
                                part.ln_no,
                                &format!(
                                    "Stack elements of size `{}` not currently supported.",
                                    req_elem_sz
                                ),
                            );
                            return true;
                        }
                    }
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
                        errmsg(
                            part.ln_no,
                            &format!(
                                "Stack elements of size `{}` not currently supported.",
                                req_elem_sz
                            ),
                        );
                        return true;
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
                        errmsg(
                            part.ln_no,
                            &format!(
                                "Stack elements of size `{}` not currently supported.",
                                req_elem_sz
                            ),
                        );
                        return true;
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
                        errmsg(
                            part.ln_no,
                            &format!(
                                "Stack elements of size `{}` not currently supported.",
                                req_elem_sz
                            ),
                        );
                        return true;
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
                        errmsg(
                            part.ln_no,
                            &format!(
                                "Stack elements of size `{}` not currently supported.",
                                req_elem_sz
                            ),
                        );
                        return true;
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
                        errmsg(
                            part.ln_no,
                            &format!(
                                "Stack elements of size `{}` not currently supported.",
                                req_elem_sz
                            ),
                        );
                        return true;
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
                        errmsg(
                            part.ln_no,
                            &format!(
                                "Stack elements of size `{}` not currently supported.",
                                req_elem_sz
                            ),
                        );
                        return true;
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
                        errmsg(
                            part.ln_no,
                            &format!(
                                "Stack elements of size `{}` not currently supported.",
                                req_elem_sz
                            ),
                        );
                        return true;
                    }
                },
                _ => {
                    errmsg(
                        part.ln_no,
                        &format!("Unhandled operation type `{}`.", epart0),
                    );
                    return true;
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
        let epart_type: Option<String> = evalpart::get_basetype(part.ln_no, &epart, true);
        let epart_ptr_str = match evalpart::is_direct_deref(&epart) {
            true => "ptr".to_string(),
            false => match epart_type {
                Some(ref epart_str) => {
                    if epart_str.ends_with(":ptr") {
                        "ptr".to_string()
                    } else {
                        "".to_string()
                    }
                }
                None => "".to_string(),
            },
        };

        match epart_type {
            Some(vtype) => {
                let resolved_arg: String;
                if epart_is_ref {
                    // we are getting a pointer address instead of underlying value
                    if !vtype.ends_with(":ptr") {
                        errmsg(
                            part.ln_no,
                            &format!("Unsupported reference of `{}` in eval.", epart0),
                        );
                        return true;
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
                        errmsg(
                            part.ln_no,
                            &format!(
                                "Stack elements of size `{}` not currently supported.",
                                req_elem_sz
                            ),
                        );
                        return true;
                    }
                } else if vtype == "i8" || vtype == "i8:ptr" {
                    match fn_args::get_i8_value_str(part.ln_no, epart, true) {
                        Some(i8val) => {
                            resolved_arg = i8val.to_string();
                        }
                        None => {
                            errmsg(part.ln_no, &format!("Failed to get i8 value of `{epart}`."));
                            return true;
                        }
                    }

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
                            errmsg(
                                part.ln_no,
                                &format!(
                                    "Stack elements of size `{}` not currently supported.",
                                    req_elem_sz
                                ),
                            );
                            return true;
                        }
                    }
                    outputs::lines_main_push(&format!(
                        "    {} .{}_{} {}",
                        eq_fn, stk_basename, cur_stk_sz, resolved_arg
                    ));
                } else if vtype == "i16" || vtype == "i16:ptr" {
                    match fn_args::get_i16_value_str(part.ln_no, epart, true) {
                        Some(i16val) => {
                            resolved_arg = i16val.clone();
                        }
                        None => {
                            errmsg(
                                part.ln_no,
                                &format!("Failed to get i16 value of `{epart}`."),
                            );
                            return true;
                        }
                    }

                    let eq_fn: String;
                    match req_elem_sz {
                        2 => {
                            eq_fn = format!("equals__i16_i16{epart_ptr_str}");
                        }
                        3 => {
                            eq_fn = format!("equals__i24_i16{epart_ptr_str}");
                        }
                        _ => {
                            errmsg(
                                part.ln_no,
                                &format!(
                                    "Stack elements of size `{}` not currently supported.",
                                    req_elem_sz
                                ),
                            );
                            return true;
                        }
                    }
                    outputs::lines_main_push(&format!(
                        "    {} .{}_{} {}",
                        eq_fn, stk_basename, cur_stk_sz, resolved_arg
                    ));
                } else if vtype == "i24" || vtype == "i24:ptr" {
                    match fn_args::get_i24_value_str(part.ln_no, epart, true) {
                        Some(i24val) => {
                            resolved_arg = i24val.clone();
                        }
                        None => {
                            errmsg(
                                part.ln_no,
                                &format!("Failed to get i24 value of `{epart}`."),
                            );
                            return true;
                        }
                    }

                    match req_elem_sz {
                        3 => {
                            outputs::lines_main_push(&format!(
                                "    equals__i24_i24{} .{}_{} {}",
                                epart_ptr_str, stk_basename, cur_stk_sz, resolved_arg
                            ));
                        }
                        _ => {
                            errmsg(
                                part.ln_no,
                                &format!(
                                    "Stack elements of size `{}` not currently supported.",
                                    req_elem_sz
                                ),
                            );
                            return true;
                        }
                    }
                } else {
                    errmsg(
                        part.ln_no,
                        &format!("Unsupported element `{}`; type `{}`.", &epart, vtype),
                    );
                    return true;
                }
            }
            None => {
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
                            errmsg(
                                part.ln_no,
                                &format!(
                                    "Stack elements of size `{}` not currently supported.",
                                    req_elem_sz
                                ),
                            );
                            return true;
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
                            errmsg(
                                part.ln_no,
                                &format!(
                                    "Stack elements of size `{}` not currently supported.",
                                    req_elem_sz
                                ),
                            );
                            return true;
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
                            errmsg(
                                part.ln_no,
                                &format!(
                                    "Stack elements of size `{}` not currently supported.",
                                    req_elem_sz
                                ),
                            );
                            return true;
                        }
                    }
                } else {
                    errmsg(
                        part.ln_no,
                        &format!("Undeclared-variable/Unsupported-value `{}` in eval.", epart),
                    );
                    return true;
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
            errmsg(
                part.ln_no,
                &format!(
                    "Stack elements of size `{}` not currently supported.",
                    req_elem_sz
                ),
            );
            return true;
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

    return false;
}
