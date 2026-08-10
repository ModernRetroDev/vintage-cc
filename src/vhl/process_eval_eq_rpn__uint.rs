use crate::vhl::array;
use crate::vhl::check;
use crate::vhl::fn_args;
use crate::vhl::outputs;
use crate::vhl::type_strings;

use crate::vhl::errmsg::errmsg;
use crate::vhl::evalpart;
use crate::vhl::line_part;
use crate::vhl::line_part::LinePart;

pub fn as_uint_eval_eq(part: LinePart, line: &str) -> bool {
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
        errmsg(
            ln_no,
            &format!(
                "EVAL: Unable to save evaluated value to undeclared variable `{}`.",
                varname
            ),
        );
        return true;
    } else {
        var_is_deref = false;
    }

    if !var_is_deref {
        if check::indexable_elems_are_mut(&varname, ln_no) {
            return true;
        }
    }

    // Check for a valid line terminator. `;/?`
    let ln_term: String = match line_part::get_line_terminator(line) {
        Some(t) => t,
        None => {
            errmsg(
                ln_no,
                &format!("Statements must end with a terminator; generally a `;`."),
            );
            return true;
        }
    };

    next = part.get_next();
    match &next.next[..] {
        "=" => {}
        "+=" => sugar = Some("+=".to_string()),
        "-=" => sugar = Some("-=".to_string()),
        "|=" => sugar = Some("|=".to_string()),
        "&=" => sugar = Some("&=".to_string()),
        "<<=" => sugar = Some("<<=".to_string()),
        ">>=" => sugar = Some(">>=".to_string()),
        _ => {
            errmsg(
                ln_no,
                &format!(
                    "Eval RPN must have `=` follow a variable name, not `{}`.",
                    next.next
                ),
            );
            return true;
        }
    }

    //------------------------------------------------------------------------//
    // Check for faster implementations: increment, decrement, `+=`, or `-=`. //
    //------------------------------------------------------------------------//
    if evalpart::is_increment(part.clone()) {
        // since += and -= require an existing value; make sure its defined
        if evalpart::check(ln_no, &varname) {
            return true;
        }

        let epart_type: Option<String> = evalpart::get_basetype(ln_no, &varname, true);

        match epart_type {
            Some(vtype) => {
                if var_is_ref {
                    if vtype.ends_with(":ptr") {
                        outputs::lines_main_push(&format!("    # {} {}", varname0, part.rem));
                        outputs::lines_main_push(&format!("    increment__ptr .{}", varname));
                        outputs::lines_main_push("");

                        return check::set_bind_def(&varname, ln_no);
                    }
                }
                match &vtype[..] {
                    "u8" => {
                        if array::arg_is_array(&varname) {
                            println!("TODO: EVAL_EQ: increment array value!!!");
                        } else {
                            outputs::lines_main_push(&format!("    # {} {}", varname0, part.rem));
                            outputs::lines_main_push(&format!("    increment__u8 .{}", varname));
                            outputs::lines_main_push("");

                            return check::set_bind_def(&varname, ln_no);
                        }
                    }
                    "u16" => {
                        if array::arg_is_array(&varname) {
                            println!("TODO: EVAL_EQ: increment array value!!!");
                        } else {
                            outputs::lines_main_push(&format!("    # {} {}", varname0, part.rem));
                            outputs::lines_main_push(&format!("    increment__u16 .{}", varname));
                            outputs::lines_main_push("");

                            return check::set_bind_def(&varname, ln_no);
                        }
                    }
                    "u24" => {
                        if array::arg_is_array(&varname) {
                            println!("TODO: EVAL_EQ: increment array value!!!");
                        } else {
                            outputs::lines_main_push(&format!("    # {} {}", varname0, part.rem));
                            outputs::lines_main_push(&format!("    increment__u24 .{}", varname));
                            outputs::lines_main_push("");

                            return check::set_bind_def(&varname, ln_no);
                        }
                    }
                    _ => {
                        errmsg(
                            ln_no,
                            &format!("EVAL: Increment not supported for type `{}`.", vtype),
                        );
                        return true;
                    }
                }
            }
            None => {}
        }
    }
    if evalpart::is_decrement(part.clone()) {
        // since += and -= require an existing value; make sure its defined
        if evalpart::check(ln_no, &varname) {
            return true;
        }

        let epart_type: Option<String> = evalpart::get_basetype(ln_no, &varname, true);

        match epart_type {
            Some(vtype) => {
                if var_is_ref {
                    if vtype.ends_with(":ptr") {
                        outputs::lines_main_push(&format!("    # {} {}", varname0, part.rem));
                        outputs::lines_main_push(&format!("    decrement__ptr .{}", varname));
                        outputs::lines_main_push("");

                        return check::set_bind_def(&varname, ln_no);
                    }
                }
                match &vtype[..] {
                    "u8" => {
                        if array::arg_is_array(&varname) {
                            println!("TODO: EVAL_EQ: decrement array value!!!");
                        } else {
                            outputs::lines_main_push(&format!("    # {} {}", varname0, part.rem));
                            outputs::lines_main_push(&format!("    decrement__u8 .{}", varname));
                            outputs::lines_main_push("");

                            return check::set_bind_def(&varname, ln_no);
                        }
                    }
                    "u16" => {
                        if array::arg_is_array(&varname) {
                            println!("TODO: EVAL_EQ: decrement array value!!!");
                        } else {
                            outputs::lines_main_push(&format!("    # {} {}", varname0, part.rem));
                            outputs::lines_main_push(&format!("    decrement__u16 .{}", varname));
                            outputs::lines_main_push("");

                            return check::set_bind_def(&varname, ln_no);
                        }
                    }
                    "u24" => {
                        if array::arg_is_array(&varname) {
                            println!("TODO: EVAL_EQ: decrement array value!!!");
                        } else {
                            outputs::lines_main_push(&format!("    # {} {}", varname0, part.rem));
                            outputs::lines_main_push(&format!("    decrement__u24 .{}", varname));
                            outputs::lines_main_push("");

                            return check::set_bind_def(&varname, ln_no);
                        }
                    }
                    _ => {
                        errmsg(
                            ln_no,
                            &format!("EVAL: Decrement not supported for type `{}`.", vtype),
                        );
                        return true;
                    }
                }
            }
            None => {}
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
                "|=" => {
                    trailing_eval = Some("|".to_string());
                }
                "&=" => {
                    trailing_eval = Some("&".to_string());
                }
                "<<=" => {
                    trailing_eval = Some("<<".to_string());
                }
                ">>=" => {
                    trailing_eval = Some(">>".to_string());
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
        next = next.get_next();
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
        errmsg(
            ln_no,
            "Statements must end with a terminator; generally a `;`",
        );
        return true;
    }

    //------------------------------------------------------------------------//
    // Determine the stack size required to accomplish this calculation.      //
    //------------------------------------------------------------------------//
    for epart in &eval_parts {
        // println!("checking `{}`...", epart);
        if evalpart::is_op(&epart) {
            // println!("   ^^^ is_op");
            if req_stk_sz == 0 {
                errmsg(
                    ln_no,
                    &format!(
                        "EVAL: Operations can't be at start of RPN eval; got `{}`.",
                        epart
                    ),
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
    let mut ptr_suffix: String = "".to_string();
    let mut retval_btype: String = evalpart::get_basetype(ln_no, &varname, true).unwrap();

    if var_is_deref {
        deref_btype = retval_btype.clone();
    } else if var_is_ref {
        if !retval_btype.ends_with(":ptr") {
            errmsg(
                ln_no,
                &format!(
                    "Reference addresses `@{}`may only be set for pointers.",
                    varname
                ),
            );
            return true;
        }
        retval_btype = "ptr".to_string();
    } else if retval_btype.ends_with(":ptr") {
        ptr_suffix = "ptr".to_string();
        retval_btype = retval_btype[..retval_btype.len() - 4].to_string();
    }

    if retval_btype.starts_with("str,") {
        retval_btype = "char".to_string();
    }

    match &retval_btype[..] {
        "char" => {
            req_elem_sz = 1;
        }
        "u8" => {
            req_elem_sz = 1;
        }
        "u16" => {
            req_elem_sz = 2;
        }
        "u24" => {
            req_elem_sz = 3;
        }
        "ptr" => {
            req_elem_sz = 2;
        }
        _ => {
            errmsg(
                ln_no,
                &format!(
                    "Unsupported vartype `{}`; for `{}` in eval.",
                    retval_btype, varname
                ),
            );
            return true;
        }
    }

    for epart in &eval_parts {
        if evalpart::is_op(&epart) {
            continue;
        }

        if evalpart::check(ln_no, &epart) {
            return true;
        }

        let epart_type: Option<String> = evalpart::get_basetype(ln_no, &epart, true);

        match epart_type {
            Some(vtype) => {
                if vtype == "u16" {
                    if req_elem_sz < 2 {
                        req_elem_sz = 2;
                    }
                } else if vtype == "u24" {
                    if req_elem_sz < 3 {
                        req_elem_sz = 3;
                    }
                }
            }
            None => {
                if fn_args::is_type_u8(ln_no, epart, true) {
                } else if fn_args::is_type_char(ln_no, epart, true) {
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
                    errmsg(
                        ln_no,
                        &format!("Undeclared-variable/Unsupported-value `{}` in eval.", epart),
                    );
                    return true;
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
            errmsg(
                ln_no,
                &format!(
                    "Stack elements of size `{}` not currently supported.",
                    req_elem_sz
                ),
            );
            return true;
        }
    };
    let eq_fn: String = match req_elem_sz {
        1 => {
            format!("equals__u8{}_u8", ptr_suffix)
        }
        2 => {
            if retval_btype == "ptr" {
                format!("equals__ptr_u16")
            } else {
                format!("equals__u16{}_u16", ptr_suffix)
            }
        }
        3 => {
            if retval_btype == "ptr" {
                format!("equals__ptr_u24")
            } else {
                format!("equals__u24{}_u24", ptr_suffix)
            }
        }
        _ => {
            errmsg(
                ln_no,
                &format!(
                    "Stack elements of size `{}` not currently supported (3).",
                    req_elem_sz
                ),
            );
            return true;
        }
    };

    outputs::lines_main_push(&format!("    # {} {}", varname0, part.rem));

    cur_stk_sz = 0;
    for epart0 in &eval_parts {
        if evalpart::is_op(&epart0) {
            if cur_stk_sz < 2 {
                errmsg(
                    ln_no,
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
                    if req_elem_sz == 1 {
                        outputs::lines_main_push(&format!(
                            "    plus_equals__u8_u8 .{}_{} .{}_{}",
                            stk_basename, stk_prev, stk_basename, stk_cur
                        ));
                    } else if req_elem_sz == 2 {
                        outputs::lines_main_push(&format!(
                            "    plus_equals__u16_u16 .{}_{} .{}_{}",
                            stk_basename, stk_prev, stk_basename, stk_cur
                        ));
                    } else if req_elem_sz == 3 {
                        outputs::lines_main_push(&format!(
                            "    plus_equals__u24_u24 .{}_{} .{}_{}",
                            stk_basename, stk_prev, stk_basename, stk_cur
                        ));
                    } else {
                        errmsg(
                            ln_no,
                            &format!(
                                "Stack elements of size `{}` not currently supported (2*).",
                                req_elem_sz
                            ),
                        );
                        return true;
                    }
                }
                "-" => {
                    if req_elem_sz == 1 {
                        outputs::lines_main_push(&format!(
                            "    minus_equals__u8_u8 .{}_{} .{}_{}",
                            stk_basename, stk_prev, stk_basename, stk_cur
                        ));
                    } else if req_elem_sz == 2 {
                        outputs::lines_main_push(&format!(
                            "    minus_equals__u16_u16 .{}_{} .{}_{}",
                            stk_basename, stk_prev, stk_basename, stk_cur
                        ));
                    } else if req_elem_sz == 3 {
                        outputs::lines_main_push(&format!(
                            "    minus_equals__u24_u24 .{}_{} .{}_{}",
                            stk_basename, stk_prev, stk_basename, stk_cur
                        ));
                    } else {
                        errmsg(
                            ln_no,
                            &format!(
                                "Stack elements of size `{}` not currently supported (2*).",
                                req_elem_sz
                            ),
                        );
                        return true;
                    }
                }
                "|" => {
                    if req_elem_sz == 1 {
                        outputs::lines_main_push(&format!(
                            "    bitwise_or__u8 .{}_{} .{}_{}",
                            stk_basename, stk_prev, stk_basename, stk_cur
                        ));
                    } else if req_elem_sz == 2 {
                        outputs::lines_main_push(&format!(
                            "    bitwise_or__u16 .{}_{} .{}_{}",
                            stk_basename, stk_prev, stk_basename, stk_cur
                        ));
                    } else if req_elem_sz == 3 {
                        outputs::lines_main_push(&format!(
                            "    bitwise_or__u24 .{}_{} .{}_{}",
                            stk_basename, stk_prev, stk_basename, stk_cur
                        ));
                    } else {
                        errmsg(
                            ln_no,
                            &format!(
                                "Stack elements of size `{}` not currently supported (2*).",
                                req_elem_sz
                            ),
                        );
                        return true;
                    }
                }
                "&" => {
                    if req_elem_sz == 1 {
                        outputs::lines_main_push(&format!(
                            "    bitwise_and__u8 .{}_{} .{}_{}",
                            stk_basename, stk_prev, stk_basename, stk_cur
                        ));
                    } else if req_elem_sz == 2 {
                        outputs::lines_main_push(&format!(
                            "    bitwise_and__u16 .{}_{} .{}_{}",
                            stk_basename, stk_prev, stk_basename, stk_cur
                        ));
                    } else if req_elem_sz == 3 {
                        outputs::lines_main_push(&format!(
                            "    bitwise_and__u24 .{}_{} .{}_{}",
                            stk_basename, stk_prev, stk_basename, stk_cur
                        ));
                    } else {
                        errmsg(
                            ln_no,
                            &format!(
                                "Stack elements of size `{}` not currently supported (2*).",
                                req_elem_sz
                            ),
                        );
                        return true;
                    }
                }
                "<<" => {
                    if req_elem_sz == 1 {
                        outputs::lines_main_push(&format!(
                            "    lshift__u8_n .{}_{} .{}_{}",
                            stk_basename, stk_prev, stk_basename, stk_cur
                        ));
                    } else if req_elem_sz == 2 {
                        outputs::lines_main_push(&format!(
                            "    lshift__u16_n .{}_{} .{}_{}",
                            stk_basename, stk_prev, stk_basename, stk_cur
                        ));
                    } else if req_elem_sz == 3 {
                        outputs::lines_main_push(&format!(
                            "    lshift__u24_n .{}_{} .{}_{}",
                            stk_basename, stk_prev, stk_basename, stk_cur
                        ));
                    } else {
                        errmsg(
                            ln_no,
                            &format!(
                                "Stack elements of size `{}` not currently supported (2*).",
                                req_elem_sz
                            ),
                        );
                        return true;
                    }
                }
                ">>" => {
                    if req_elem_sz == 1 {
                        outputs::lines_main_push(&format!(
                            "    rshift__u8_n .{}_{} .{}_{}",
                            stk_basename, stk_prev, stk_basename, stk_cur
                        ));
                    } else if req_elem_sz == 2 {
                        outputs::lines_main_push(&format!(
                            "    rshift__u16_n .{}_{} .{}_{}",
                            stk_basename, stk_prev, stk_basename, stk_cur
                        ));
                    } else {
                        errmsg(
                            ln_no,
                            &format!(
                                "Stack elements of size `{}` not currently supported (2*).",
                                req_elem_sz
                            ),
                        );
                        return true;
                    }
                }
                _ => {
                    errmsg(ln_no, &format!("Unhandled operation type `{}`.", epart0));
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

        let epart_type: Option<String> = evalpart::get_basetype(ln_no, &epart, true);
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
                            ln_no,
                            &format!("Unsupported reference of `{}` in eval.", epart0),
                        );
                        return true;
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
                        errmsg(
                            ln_no,
                            &format!(
                                "Stack elements of size `{}` not currently supported (3).",
                                req_elem_sz
                            ),
                        );
                        return true;
                    }
                } else if vtype == "char" || vtype == "char:ptr" {
                    if vtype == "char:ptr" {
                        resolved_arg = format!(".{epart}");
                    } else {
                        match fn_args::get_char_value_str(ln_no, epart, true) {
                            Some(u8val) => {
                                resolved_arg = u8val.clone();
                            }
                            None => {
                                errmsg(ln_no, &format!("Failed to get char value of `{}`.", epart));
                                return true;
                            }
                        }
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
                        errmsg(
                            ln_no,
                            &format!(
                                "Stack elements of size `{}` not currently supported (2).",
                                req_elem_sz
                            ),
                        );
                        return true;
                    }
                } else if vtype == "u8" || vtype == "u8:ptr" {
                    if vtype == "u8:ptr" {
                        resolved_arg = format!(".{epart}");
                    } else {
                        match fn_args::get_u8_value_str(ln_no, epart, true) {
                            Some(u8val) => {
                                resolved_arg = u8val.clone();
                            }
                            None => {
                                errmsg(ln_no, &format!("Failed to get u8 value of `{}`.", epart));
                                return true;
                            }
                        }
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
                        errmsg(
                            ln_no,
                            &format!(
                                "Stack elements of size `{}` not currently supported (2).",
                                req_elem_sz
                            ),
                        );
                        return true;
                    }
                } else if vtype == "u16" || vtype == "u16:ptr" {
                    if vtype == "u16:ptr" {
                        resolved_arg = format!(".{epart}");
                    } else {
                        match fn_args::get_u16_value_str(ln_no, epart, true) {
                            Some(u16val) => {
                                resolved_arg = u16val.clone();
                            }
                            None => {
                                errmsg(ln_no, &format!("Failed to get u16 value of `{}`.", epart));
                                return true;
                            }
                        }
                    }

                    if req_elem_sz == 2 {
                        outputs::lines_main_push(&format!(
                            "    equals__u16_u16{} .{}_{} {}",
                            epart_ptr_str, stk_basename, cur_stk_sz, resolved_arg
                        ));
                    } else if req_elem_sz == 3 {
                        outputs::lines_main_push(&format!(
                            "    equals__u24_u16{} .{}_{} {}",
                            epart_ptr_str, stk_basename, cur_stk_sz, resolved_arg
                        ));
                    } else {
                        errmsg(
                            ln_no,
                            &format!(
                                "Stack elements of size `{}` not currently supported (3).",
                                req_elem_sz
                            ),
                        );
                        return true;
                    }
                } else if vtype == "u24" || vtype == "u24:ptr" {
                    if vtype == "u24:ptr" {
                        resolved_arg = format!(".{epart}");
                    } else {
                        match fn_args::get_u24_value_str(ln_no, epart, true) {
                            Some(u24val) => {
                                resolved_arg = u24val.clone();
                            }
                            None => {
                                errmsg(ln_no, &format!("Failed to get u24 value of `{}`.", epart));
                                return true;
                            }
                        }
                    }

                    if req_elem_sz == 3 {
                        outputs::lines_main_push(&format!(
                            "    equals__u24_u24{} .{}_{} {}",
                            epart_ptr_str, stk_basename, cur_stk_sz, resolved_arg
                        ));
                    } else {
                        errmsg(
                            ln_no,
                            &format!(
                                "Stack elements of size `{}` not currently supported (3).",
                                req_elem_sz
                            ),
                        );
                        return true;
                    }
                } else {
                    errmsg(
                        ln_no,
                        &format!("Unhandled vartype `{}` for `{}`.", vtype, &epart),
                    );
                    return true;
                }
            }
            None => {
                if fn_args::is_type_u8(ln_no, epart, true) {
                    if req_elem_sz == 1 {
                        outputs::lines_main_push(&format!(
                            "    equals__u8_u8 .{}_{} {}",
                            stk_basename, cur_stk_sz, epart
                        ));
                    } else if req_elem_sz == 2 {
                        outputs::lines_main_push(&format!(
                            "    equals__u16_u8 .{}_{} {}",
                            stk_basename, cur_stk_sz, epart
                        ));
                    } else if req_elem_sz == 3 {
                        outputs::lines_main_push(&format!(
                            "    equals__u24_u8 .{}_{} {}",
                            stk_basename, cur_stk_sz, epart
                        ));
                    } else {
                        errmsg(
                            ln_no,
                            &format!(
                                "Stack elements of size `{}` not currently supported (4).",
                                req_elem_sz
                            ),
                        );
                        return true;
                    }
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
                        errmsg(
                            ln_no,
                            &format!(
                                "Stack elements of size `{}` not currently supported (4).",
                                req_elem_sz
                            ),
                        );
                        return true;
                    }
                } else if fn_args::is_type_u16(ln_no, epart, true) {
                    if req_elem_sz == 2 {
                        outputs::lines_main_push(&format!(
                            "    equals__u16_u16 .{}_{} {}",
                            stk_basename, cur_stk_sz, epart
                        ));
                    } else if req_elem_sz == 3 {
                        outputs::lines_main_push(&format!(
                            "    equals__u24_u16 .{}_{} {}",
                            stk_basename, cur_stk_sz, epart
                        ));
                    } else {
                        errmsg(
                            ln_no,
                            &format!(
                                "Stack elements of size `{}` not currently supported (3).",
                                req_elem_sz
                            ),
                        );
                        return true;
                    }
                } else if fn_args::is_type_u24(ln_no, epart, true) {
                    if req_elem_sz == 3 {
                        outputs::lines_main_push(&format!(
                            "    equals__u24_u24 .{}_{} {}",
                            stk_basename, cur_stk_sz, epart
                        ));
                    } else {
                        errmsg(
                            ln_no,
                            &format!(
                                "Stack elements of size `{}` not currently supported (3).",
                                req_elem_sz
                            ),
                        );
                        return true;
                    }
                } else {
                    errmsg(
                        ln_no,
                        &format!("Undeclared-variable/Unsupported-value `{}` in eval.", epart),
                    );
                    return true;
                }
            }
        }
        cur_stk_sz += 1;
    }

    if array::arg_is_array(&varname) {
        let eval_final: String = format!(".{}_0", stk_basename);
        if array::store_value(ln_no, &varname, &eval_final) {
            return true;
        }
    } else if type_strings::arg_is_strings_index(&varname) {
        let eval_final: String = format!(".{}_0", stk_basename);
        if type_strings::store_value(ln_no, &varname, &eval_final) {
            return true;
        }
    } else if var_is_deref {
        let tempptr: String;
        let deref_eq_fn: String;
        let rhs_type = match req_elem_sz {
            1 => {
                format!("u8")
            }
            2 => {
                format!("u16")
            }
            3 => {
                format!("u24")
            }
            _ => {
                errmsg(
                    ln_no,
                    &format!(
                        "Stack elements of size `{}` not currently supported (3).",
                        req_elem_sz
                    ),
                );
                return true;
            }
        };

        if deref_btype == "u8" {
            deref_eq_fn = format!("equals__u8ptr_{rhs_type}");
            tempptr = match fn_args::get_u8_value_str(ln_no, &varname, true) {
                Some(tempstr) => tempstr,
                None => {
                    errmsg(ln_no, &format!("Failed to get u8 deref of `{}`.", varname));
                    return true;
                }
            }
        } else if deref_btype == "u16" {
            deref_eq_fn = format!("equals__u16ptr_{rhs_type}");
            tempptr = match fn_args::get_u16_value_str(ln_no, &varname, true) {
                Some(tempstr) => tempstr,
                None => {
                    errmsg(ln_no, &format!("Failed to get u16 deref of `{}`.", varname));
                    return true;
                }
            }
        } else if deref_btype == "u24" {
            deref_eq_fn = format!("equals__u24ptr_{rhs_type}");
            tempptr = match fn_args::get_u24_value_str(ln_no, &varname, true) {
                Some(tempstr) => tempstr,
                None => {
                    errmsg(ln_no, &format!("Failed to get u24 deref of `{}`.", varname));
                    return true;
                }
            }
        } else {
            errmsg(
                ln_no,
                &format!(
                    "Unsupported type for deref of `{}`, got {}.",
                    varname, deref_btype
                ),
            );
            return true;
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
        if check::set_bind_def(&varname, ln_no) {
            return true;
        }
        if check::indexable_elems_are_mut(&varname, ln_no) {
            return true;
        }
    }

    outputs::lines_main_push("");

    return false;
}
