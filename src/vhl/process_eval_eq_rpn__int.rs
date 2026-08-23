use crate::vhl::array;
use crate::vhl::check;
use crate::vhl::fn_args;
use crate::vhl::outputs;

use crate::vhl::errmsg::errmsg;
use crate::vhl::errmsg::VError;
use crate::vhl::evalpart;
use crate::vhl::line_part;
use crate::vhl::line_part::LinePart;

pub fn as_int_eval_eq(part: LinePart, line: &str) -> Result<(), VError> {
    let ln_no: u64 = part.ln_no;
    let varname: String;
    let varname0: String; // may include leading `@`
    let var_is_ref: bool;
    let var_is_deref: bool;
    let mut sugar: Option<String> = None;
    let mut next: LinePart;
    let mut eval_parts: Vec<String> = Vec::new();
    let mut trailing_eval: Option<String> = None;
    let mut cur_stk_sz: u8 = 0;
    let mut req_stk_sz: u8 = 0;
    let mut req_elem_sz: u8;
    let mut deref_btype: String = "".to_string();

    varname0 = part.next.clone();
    if part.next.starts_with("@") {
        var_is_ref = true;
        varname = part.next[1..].to_string();
    } else {
        var_is_ref = false;
        varname = part.next.clone();
    }

    if evalpart::is_direct_deref(&varname) {
        var_is_deref = true;
    } else if outputs::get_vartype(&varname).is_none() {
        return errmsg(
            ln_no,
            &format!(
                "EVAL: Unable to save evaluated value to undeclared variable `{}`.",
                varname
            ),
        );
    } else {
        var_is_deref = false;
    }

    if !var_is_deref {
        check::indexable_elems_are_mut(&varname, ln_no)?;
    }

    // Check for a valid line terminator. `;/?`
    let ln_term: String = match line_part::get_line_terminator(line) {
        Some(t) => t,
        None => {
            return errmsg(
                ln_no,
                &format!("Statements must end with a terminator; generally a `;`."),
            );
        }
    };

    next = part.get_next()?;
    match &next.next[..] {
        "=" => {}
        "+=" => sugar = Some("+=".to_string()),
        "-=" => sugar = Some("-=".to_string()),
        //
        "|=" | "&=" | "<<=" | ">>=" => {
            return errmsg(
                ln_no,
                &format!(
                    "Syntactic sugar operation `{}` cannot be used with signed integers.",
                    next.next
                ),
            );
        }
        _ => {
            return errmsg(
                ln_no,
                &format!(
                    "Eval RPN must have `=` follow a variable name, not `{}`.",
                    next.next
                ),
            );
        }
    }

    //------------------------------------------------------------------------//
    // Check for faster implementations: increment, decrement, `+=`, or `-=`. //
    //------------------------------------------------------------------------//
    if evalpart::is_increment(part.clone())? {
        evalpart::check(ln_no, &varname)?;
        // mark_evalpart_var_used(ln_no, &varname);

        let vtype = evalpart::get_basetype(ln_no, &varname, true, false)?;

        match &vtype[..] {
            "i8" => {
                if array::arg_is_array(&varname) {
                    println!("TODO: EVAL_EQ: increment array value!!!");
                } else {
                    outputs::lines_main_push(&format!("    # {} {}", varname0, part.rem));
                    outputs::lines_main_push(&format!("    increment__i8 .{}", varname));
                    outputs::lines_main_push("");

                    return check::set_bind_def(&varname, ln_no);
                }
            }
            "i16" => {
                if array::arg_is_array(&varname) {
                    println!("TODO: EVAL_EQ: increment array value!!!");
                } else {
                    outputs::lines_main_push(&format!("    # {} {}", varname0, part.rem));
                    outputs::lines_main_push(&format!("    increment__i16 .{}", varname));
                    outputs::lines_main_push("");

                    return check::set_bind_def(&varname, ln_no);
                }
            }
            "i24" => {
                if array::arg_is_array(&varname) {
                    println!("TODO: EVAL_EQ: increment array value!!!");
                } else {
                    outputs::lines_main_push(&format!("    # {} {}", varname0, part.rem));
                    outputs::lines_main_push(&format!("    increment__i24 .{}", varname));
                    outputs::lines_main_push("");

                    return check::set_bind_def(&varname, ln_no);
                }
            }
            _ => {
                return errmsg(
                    ln_no,
                    &format!("EVAL: Increment not supported for type `{}`.", vtype),
                );
            }
        }
    }
    if evalpart::is_decrement(part.clone())? {
        evalpart::check(ln_no, &varname)?;

        let vtype = evalpart::get_basetype(ln_no, &varname, true, false)?;

        match &vtype[..] {
            "i8" => {
                if array::arg_is_array(&varname) {
                    println!("TODO: EVAL_EQ: decrement array value!!!");
                } else {
                    outputs::lines_main_push(&format!("    # {} {}", varname0, part.rem));
                    outputs::lines_main_push(&format!("    decrement__i8 .{}", varname));
                    outputs::lines_main_push("");

                    return check::set_bind_def(&varname, ln_no);
                }
            }
            "i16" => {
                if array::arg_is_array(&varname) {
                    println!("TODO: EVAL_EQ: decrement array value!!!");
                } else {
                    outputs::lines_main_push(&format!("    # {} {}", varname0, part.rem));
                    outputs::lines_main_push(&format!("    decrement__i16 .{}", varname));
                    outputs::lines_main_push("");

                    return check::set_bind_def(&varname, ln_no);
                }
            }
            "i24" => {
                if array::arg_is_array(&varname) {
                    println!("TODO: EVAL_EQ: decrement array value!!!");
                } else {
                    outputs::lines_main_push(&format!("    # {} {}", varname0, part.rem));
                    outputs::lines_main_push(&format!("    decrement__i24 .{}", varname));
                    outputs::lines_main_push("");

                    return check::set_bind_def(&varname, ln_no);
                }
            }
            _ => {
                return errmsg(
                    ln_no,
                    &format!("EVAL: Decrement not supported for type `{}`.", vtype),
                );
            }
        }
    }

    match sugar {
        Some(op) => {
            eval_parts.push(varname0.clone());
            match &op[..] {
                "+=" => {
                    trailing_eval = Some("+".to_string());
                }
                "-=" => {
                    trailing_eval = Some("-".to_string());
                }
                _ => {}
            }
        }
        None => {}
    }

    //------------------------------------------------------------------------//
    // Else: Operation is more complicated; a stack will be required.         //
    //------------------------------------------------------------------------//
    loop {
        next = next.get_next()?;
        if next.next == "" {
            break;
        }

        let trimmed: String;
        if next.next.ends_with(";") {
            let stop_len = next.next.len() - 1;
            trimmed = next.next[..stop_len].to_string();
        } else {
            trimmed = next.next.clone();
        }

        eval_parts.push(trimmed.clone());
    }

    match trailing_eval {
        Some(op) => {
            eval_parts.push(op.clone());
        }
        None => {}
    }

    if ln_term != ";" {
        return errmsg(
            ln_no,
            "Statements must end with a terminator; generally a `;`",
        );
    }

    //------------------------------------------------------------------------//
    // Determine the stack size required to accomplish this calculation.      //
    //------------------------------------------------------------------------//
    for epart in &eval_parts {
        // println!("checking `{}`...", epart);
        if evalpart::is_op(&epart) {
            // println!("   ^^^ is_op");
            if req_stk_sz == 0 {
                return errmsg(
                    ln_no,
                    &format!(
                        "EVAL: Operations can't be at start of RPN eval; got `{}`.",
                        epart
                    ),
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
    let mut ptr_suffix: String = "".to_string();
    let mut retval_btype = evalpart::get_basetype(ln_no, &varname, true, false)?;

    if var_is_deref {
        deref_btype = retval_btype.clone();
    } else if var_is_ref {
        if !retval_btype.ends_with(":ptr") {
            return errmsg(
                ln_no,
                &format!(
                    "Reference addresses `@{}`may only be set for pointers.",
                    varname
                ),
            );
        }
        retval_btype = "ptr".to_string();
    } else if retval_btype.ends_with(":ptr") {
        ptr_suffix = "ptr".to_string();
        retval_btype = retval_btype[..retval_btype.len() - 4].to_string();
    }
    match &retval_btype[..] {
        "i8" => {
            req_elem_sz = 1;
        }
        "i16" => {
            req_elem_sz = 2;
        }
        "i24" => {
            req_elem_sz = 3;
        }
        _ => {
            return errmsg(
                ln_no,
                &format!("Unsupported vartype for `{}` in signed eval.", varname),
            );
        }
    }

    for epart in &eval_parts {
        if evalpart::is_op(&epart) {
            continue;
        }

        evalpart::check(ln_no, &epart)?;

        let epart_type = evalpart::get_basetype(ln_no, &epart, true, true);
        match epart_type {
            Ok(vtype) => {
                if vtype == "i16" {
                    if req_elem_sz < 2 {
                        req_elem_sz = 2;
                    }
                } else if vtype == "i24" {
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
                } else {
                    return errmsg(
                        ln_no,
                        &format!(
                            "Undeclared-variable/Unsupported-value `{}` in signed eval.",
                            epart
                        ),
                    );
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
            return errmsg(
                ln_no,
                &format!(
                    "Stack elements of size `{}` not currently supported.",
                    req_elem_sz
                ),
            );
        }
    };
    let eq_fn: String = match req_elem_sz {
        1 => {
            format!("equals__i8{}_i8", ptr_suffix)
        }
        2 => {
            if retval_btype == "ptr" {
                format!("equals__ptr_i16")
            } else {
                format!("equals__i16{}_i16", ptr_suffix)
            }
        }
        3 => {
            if retval_btype == "ptr" {
                format!("equals__ptr_i24")
            } else {
                format!("equals__i24{}_i24", ptr_suffix)
            }
        }
        _ => {
            return errmsg(
                ln_no,
                &format!(
                    "Stack elements of size `{}` not currently supported (3).",
                    req_elem_sz
                ),
            );
        }
    };

    outputs::lines_main_push(&format!("    # {} {}", varname0, part.rem));

    cur_stk_sz = 0;
    for epart0 in &eval_parts {
        if evalpart::is_op(&epart0) {
            if cur_stk_sz < 2 {
                return errmsg(
                    ln_no,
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
                _ => {
                    return errmsg(ln_no, &format!("Unhandled operation type `{}`.", epart0));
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

        match epart_type {
            Ok(vtype) => {
                let resolved_arg: String;
                if epart_is_ref {
                    // we are getting a pointer address instead of underlying value
                    if !vtype.ends_with(":ptr") {
                        return errmsg(
                            ln_no,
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
                            ln_no,
                            &format!(
                                "Stack elements of size `{}` not currently supported (3).",
                                req_elem_sz
                            ),
                        );
                    }
                } else if vtype == "i8" || vtype == "i8:ptr" {
                    if vtype == "i8:ptr" {
                        resolved_arg = format!(".{epart}");
                    } else {
                        resolved_arg = fn_args::get_i8_value_str(ln_no, epart, true)?;
                    }

                    if req_elem_sz == 1 {
                        outputs::lines_main_push(&format!(
                            "    equals__i8_i8{} .{}_{} {}",
                            epart_ptr_str, stk_basename, cur_stk_sz, resolved_arg
                        ));
                    } else if req_elem_sz == 2 {
                        outputs::lines_main_push(&format!(
                            "    equals__i16_i8{} .{}_{} {}",
                            epart_ptr_str, stk_basename, cur_stk_sz, resolved_arg
                        ));
                    } else if req_elem_sz == 3 {
                        outputs::lines_main_push(&format!(
                            "    equals__i24_i8{} .{}_{} {}",
                            epart_ptr_str, stk_basename, cur_stk_sz, resolved_arg
                        ));
                    } else {
                        return errmsg(
                            ln_no,
                            &format!(
                                "Stack elements of size `{}` not currently supported (2).",
                                req_elem_sz
                            ),
                        );
                    }
                } else if vtype == "i16" || vtype == "i16:ptr" {
                    if vtype == "i16:ptr" {
                        resolved_arg = format!(".{epart}");
                    } else {
                        resolved_arg = fn_args::get_i16_value_str(ln_no, epart, true)?;
                    }

                    if req_elem_sz == 2 {
                        outputs::lines_main_push(&format!(
                            "    equals__i16_i16{} .{}_{} {}",
                            epart_ptr_str, stk_basename, cur_stk_sz, resolved_arg
                        ));
                    } else if req_elem_sz == 3 {
                        outputs::lines_main_push(&format!(
                            "    equals__i24_i16{} .{}_{} {}",
                            epart_ptr_str, stk_basename, cur_stk_sz, resolved_arg
                        ));
                    } else {
                        return errmsg(
                            ln_no,
                            &format!(
                                "Stack elements of size `{}` not currently supported (3).",
                                req_elem_sz
                            ),
                        );
                    }
                } else if vtype == "i24" || vtype == "i24:ptr" {
                    if vtype == "i24:ptr" {
                        resolved_arg = format!(".{epart}");
                    } else {
                        resolved_arg = fn_args::get_i24_value_str(ln_no, epart, true)?;
                    }

                    if req_elem_sz == 3 {
                        outputs::lines_main_push(&format!(
                            "    equals__i24_i24{} .{}_{} {}",
                            epart_ptr_str, stk_basename, cur_stk_sz, resolved_arg
                        ));
                    } else {
                        return errmsg(
                            ln_no,
                            &format!(
                                "Stack elements of size `{}` not currently supported (3).",
                                req_elem_sz
                            ),
                        );
                    }
                } else {
                    return errmsg(
                        ln_no,
                        &format!("Unhandled vartype `{}` for `{}`.", vtype, &epart),
                    );
                }
            }
            Err(_) => {
                if fn_args::is_type_i8(ln_no, epart, true) {
                    if req_elem_sz == 1 {
                        outputs::lines_main_push(&format!(
                            "    equals__i8_i8 .{}_{} {}",
                            stk_basename, cur_stk_sz, epart
                        ));
                    } else if req_elem_sz == 2 {
                        outputs::lines_main_push(&format!(
                            "    equals__i16_i8 .{}_{} {}",
                            stk_basename, cur_stk_sz, epart
                        ));
                    } else if req_elem_sz == 3 {
                        outputs::lines_main_push(&format!(
                            "    equals__i24_i8 .{}_{} {}",
                            stk_basename, cur_stk_sz, epart
                        ));
                    } else {
                        return errmsg(
                            ln_no,
                            &format!(
                                "Stack elements of size `{}` not currently supported (4).",
                                req_elem_sz
                            ),
                        );
                    }
                } else if fn_args::is_type_i16(ln_no, epart, true) {
                    if req_elem_sz == 2 {
                        outputs::lines_main_push(&format!(
                            "    equals__i16_i16 .{}_{} {}",
                            stk_basename, cur_stk_sz, epart
                        ));
                    } else if req_elem_sz == 3 {
                        outputs::lines_main_push(&format!(
                            "    equals__i24_i16 .{}_{} {}",
                            stk_basename, cur_stk_sz, epart
                        ));
                    } else {
                        return errmsg(
                            ln_no,
                            &format!(
                                "Stack elements of size `{}` not currently supported (3).",
                                req_elem_sz
                            ),
                        );
                    }
                } else if fn_args::is_type_i24(ln_no, epart, true) {
                    if req_elem_sz == 3 {
                        outputs::lines_main_push(&format!(
                            "    equals__i24_i24 .{}_{} {}",
                            stk_basename, cur_stk_sz, epart
                        ));
                    } else {
                        return errmsg(
                            ln_no,
                            &format!(
                                "Stack elements of size `{}` not currently supported (3).",
                                req_elem_sz
                            ),
                        );
                    }
                } else {
                    return errmsg(
                        ln_no,
                        &format!(
                            "Undeclared-variable/Unsupported-value `{}` in signed eval.",
                            epart
                        ),
                    );
                }
            }
        }
        cur_stk_sz += 1;
    }

    if array::arg_is_array(&varname) {
        let eval_final: String = format!(".{}_0", stk_basename);
        array::store_value(ln_no, &varname, &eval_final)?;
    } else if var_is_deref {
        let tempptr: String;
        let deref_eq_fn: String;
        let rhs_type = match req_elem_sz {
            1 => {
                format!("i8")
            }
            2 => {
                format!("i16")
            }
            3 => {
                format!("i24")
            }
            _ => {
                return errmsg(
                    ln_no,
                    &format!(
                        "Stack elements of size `{}` not currently supported (3).",
                        req_elem_sz
                    ),
                );
            }
        };

        if deref_btype == "i8" {
            deref_eq_fn = format!("equals__i8ptr_{rhs_type}");
            tempptr = fn_args::get_i8_value_str(ln_no, &varname, true)?;
        } else if deref_btype == "i16" {
            deref_eq_fn = format!("equals__i16ptr_{rhs_type}");
            tempptr = fn_args::get_i16_value_str(ln_no, &varname, true)?;
        } else if deref_btype == "i24" {
            deref_eq_fn = format!("equals__i24ptr_{rhs_type}");
            tempptr = fn_args::get_i24_value_str(ln_no, &varname, true)?;
        } else {
            return errmsg(
                ln_no,
                &format!(
                    "Unsupported type for deref of `{}`, got {}.",
                    varname, deref_btype
                ),
            );
        }

        outputs::lines_main_push(&format!(
            "    {} {} .{}_0",
            deref_eq_fn, tempptr, stk_basename
        ));
    } else if outputs::varname_is_fn_arg_in_active_fn(&varname) {
        let resolved_var = format!(".{}", outputs::get_fn_arg_varname_in_active_fn(&varname));
        outputs::lines_main_push(&format!(
            "    {} {} .{}_0",
            eq_fn, resolved_var, stk_basename
        ));
    } else {
        outputs::lines_main_push(&format!("    {} .{} .{}_0", eq_fn, varname, stk_basename));
        check::set_bind_def(&varname, ln_no)?;
    }

    outputs::lines_main_push("");

    return Ok(());
}
