use crate::vhl::array;
use crate::vhl::check;
use crate::vhl::fn_args;
use crate::vhl::get;
use crate::vhl::outputs;
use crate::vhl::rpn__uint;
use crate::vhl::type_strings;

use crate::vhl::errmsg::errmsg;
use crate::vhl::errmsg::VError;
use crate::vhl::evalpart;
use crate::vhl::line_part::LinePart;

pub fn as_uint_eval_eq(part: LinePart, line: &str) -> Result<(), VError> {
    let ln_no: u64 = part.ln_no;
    let mut varname: String;
    let varname0: String; // may include leading `@`
    let var_is_ref: bool;
    let var_is_deref: bool;
    let mut var_is_subbyte: bool = false;
    let mut sugar: Option<String> = None;
    let next: LinePart;
    let eval_part: LinePart;
    let mut trailing_eval: Vec<String> = vec![];
    let mut req_elem_sz: u8;
    let mut subbyte_no: u8 = 0;
    let mut subbyte_vtype: String = "".to_string();
    let mut deref_btype: String = "".to_string();
    let stk_basename: String;
    let eq_fn: String;
    let may_fail: bool;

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
    } else if evalpart::is_subbyte_access(&varname) {
        var_is_deref = false;
        var_is_subbyte = true;
        subbyte_no = get::subbyte_no(&varname, ln_no)?;
        varname = get::subbyte_varname(&varname);
        subbyte_vtype = evalpart::get_basetype(ln_no, &varname, true, true)?;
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

    if retval_btype.starts_with("str,") {
        retval_btype = "char".to_string();
    }

    if var_is_subbyte {
        req_elem_sz = 1;
        retval_btype = "sb".to_string();
    } else {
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
                return errmsg(
                    ln_no,
                    &format!(
                        "Unsupported vartype `{}`; for `{}` in eval.",
                        retval_btype, varname
                    ),
                );
            }
        }
    }

    let trimmed: String = line.trim().to_string();
    outputs::lines_main_push(&format!("    # {}", trimmed));

    next = part.get_next()?;
    match &next.next[..] {
        "=" => {}
        "+=" => sugar = Some("+=".to_string()),
        "-=" => sugar = Some("-=".to_string()),
        "*=" => sugar = Some("*=".to_string()),
        "/=" => sugar = Some("/=".to_string()),
        "%=" => sugar = Some("%=".to_string()),
        "|=" => sugar = Some("|=".to_string()),
        "&=" => sugar = Some("&=".to_string()),
        "<<=" => sugar = Some("<<=".to_string()),
        ">>=" => sugar = Some(">>=".to_string()),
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
    eval_part = next.clone();

    //------------------------------------------------------------------------//
    // Check for faster implementations: increment, decrement, `+=`, or `-=`. //
    //------------------------------------------------------------------------//
    if evalpart::is_increment(part.clone())? {
        // since += and -= require an existing value; make sure its defined
        evalpart::check(ln_no, &varname)?;

        let vtype = evalpart::get_basetype(ln_no, &varname, true, false)?;

        if var_is_ref {
            if vtype.ends_with(":ptr") {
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
                    outputs::lines_main_push(&format!("    increment__u8 .{}", varname));
                    outputs::lines_main_push("");

                    return check::set_bind_def(&varname, ln_no);
                }
            }
            "u16" => {
                if array::arg_is_array(&varname) {
                    println!("TODO: EVAL_EQ: increment array value!!!");
                } else {
                    outputs::lines_main_push(&format!("    increment__u16 .{}", varname));
                    outputs::lines_main_push("");

                    return check::set_bind_def(&varname, ln_no);
                }
            }
            "u24" => {
                if array::arg_is_array(&varname) {
                    println!("TODO: EVAL_EQ: increment array value!!!");
                } else {
                    outputs::lines_main_push(&format!("    increment__u24 .{}", varname));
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
        // since += and -= require an existing value; make sure its defined
        evalpart::check(ln_no, &varname)?;

        let vtype = evalpart::get_basetype(ln_no, &varname, true, false)?;

        if var_is_ref {
            if vtype.ends_with(":ptr") {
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
                    outputs::lines_main_push(&format!("    decrement__u8 .{}", varname));
                    outputs::lines_main_push("");

                    return check::set_bind_def(&varname, ln_no);
                }
            }
            "u16" => {
                if array::arg_is_array(&varname) {
                    println!("TODO: EVAL_EQ: decrement array value!!!");
                } else {
                    outputs::lines_main_push(&format!("    decrement__u16 .{}", varname));
                    outputs::lines_main_push("");

                    return check::set_bind_def(&varname, ln_no);
                }
            }
            "u24" => {
                if array::arg_is_array(&varname) {
                    println!("TODO: EVAL_EQ: decrement array value!!!");
                } else {
                    outputs::lines_main_push(&format!("    decrement__u24 .{}", varname));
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
            trailing_eval.push(varname0.clone());
            match &op[..] {
                "+=" => {
                    trailing_eval.push("+".to_string());
                }
                "-=" => {
                    trailing_eval.push("-".to_string());
                }
                "*=" => {
                    trailing_eval.push("*".to_string());
                }
                "/=" => {
                    trailing_eval.push("/".to_string());
                }
                "%=" => {
                    trailing_eval.push("%".to_string());
                }
                "|=" => {
                    trailing_eval.push("|".to_string());
                }
                "&=" => {
                    trailing_eval.push("&".to_string());
                }
                "<<=" => {
                    trailing_eval.push("<<".to_string());
                }
                ">>=" => {
                    trailing_eval.push(">>".to_string());
                }
                _ => {}
            }
        }
        None => {}
    }

    may_fail =
        rpn__uint::eval_may_fail(eval_part.clone(), line, true, req_elem_sz, &trailing_eval)?;
    if may_fail {
        // we will need a `._error` var if the evaluation could fail
        outputs::set_error_in_active_fn();
        outputs::lines_main_push("    equals__bool_bool ._error false");
    }

    // Check for a valid line terminator. `;`
    check::line_termination(may_fail, line, ln_no)?;

    (req_elem_sz, _) = rpn__uint::eval_rpn_uint(
        eval_part.clone(),
        line,
        true,
        req_elem_sz,
        &trailing_eval,
        true,
    )?;

    match req_elem_sz {
        1 => {
            stk_basename = "_stk_8".to_string();
            if retval_btype == "ptr" {
                eq_fn = format!("equals__ptr_u8");
            } else {
                eq_fn = format!("equals__{}{}_u8", retval_btype, ptr_suffix)
            }
        }
        2 => {
            stk_basename = "_stk_16".to_string();
            if retval_btype == "ptr" {
                eq_fn = format!("equals__ptr_u16")
            } else {
                eq_fn = format!("equals__{}{}_u16", retval_btype, ptr_suffix)
            }
        }
        3 => {
            stk_basename = "_stk_24".to_string();
            if retval_btype == "ptr" {
                eq_fn = format!("equals__ptr_u24")
            } else {
                eq_fn = format!("equals__{}{}_u24", retval_btype, ptr_suffix)
            }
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

    let sb_arg: String = match var_is_subbyte {
        true => format!("{subbyte_no} "),
        false => format!(""),
    };
    check::invalid_indexing(ln_no, &varname)?;

    if var_is_subbyte {
        //--------------------------------------------------------------------//
        // Check to make sure we aren't setting beyond the range of the value //
        //--------------------------------------------------------------------//
        match &subbyte_vtype[..] {
            "u8" | "i8" | "char" | "bool" => {
                if subbyte_no > 0 {
                    _ = errmsg(
                        ln_no,
                        &format!(
                            "Sub-byte {} exceeds range of binding `{}`, which is type `{}`.",
                            subbyte_no, varname, subbyte_vtype,
                        ),
                    );
                    return Err(VError::Handled);
                }
            }
            "u16" | "i16" => {
                if subbyte_no > 1 {
                    _ = errmsg(
                        ln_no,
                        &format!(
                            "Sub-byte {} exceeds range of binding `{}`, which is type `{}`.",
                            subbyte_no, varname, subbyte_vtype,
                        ),
                    );
                    return Err(VError::Handled);
                }
            }
            "u24" | "i24" => {
                if subbyte_no > 2 {
                    _ = errmsg(
                        ln_no,
                        &format!(
                            "Sub-byte {} exceeds range of binding `{}`, which is type `{}`.",
                            subbyte_no, varname, subbyte_vtype,
                        ),
                    );
                    return Err(VError::Handled);
                }
            }
            _ => {
                _ = errmsg(
                    ln_no,
                    &format!(
                        "Sub-byte setting not allowed for `{}`, which is type `{}`.",
                        varname, subbyte_vtype,
                    ),
                );
                return Err(VError::Handled);
            }
        }
    }

    if array::arg_is_array(&varname) {
        let eval_final: String = format!(".{}_0", stk_basename);
        array::store_value(ln_no, &varname, &eval_final)?;
        check::set_bind_def(&varname, ln_no)?;
        check::indexable_elems_are_mut(&varname, ln_no)?;
    } else if type_strings::arg_is_strings_index(&varname) {
        let eval_final: String = format!(".{}_0", stk_basename);
        check::set_bind_def(&varname, ln_no)?;
        type_strings::store_value(ln_no, &varname, &eval_final)?;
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
                return errmsg(
                    ln_no,
                    &format!(
                        "Stack elements of size `{}` not currently supported (3).",
                        req_elem_sz
                    ),
                );
            }
        };

        if deref_btype == "u8" {
            deref_eq_fn = format!("equals__u8ptr_{rhs_type}");
            tempptr = fn_args::get_u8_value_str(ln_no, &varname, true)?;
        } else if deref_btype == "u16" {
            deref_eq_fn = format!("equals__u16ptr_{rhs_type}");
            tempptr = fn_args::get_u16_value_str(ln_no, &varname, true)?;
        } else if deref_btype == "u24" {
            deref_eq_fn = format!("equals__u24ptr_{rhs_type}");
            tempptr = fn_args::get_u24_value_str(ln_no, &varname, true)?;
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
            "    {} {} {}.{}_0",
            eq_fn, resolved_var, sb_arg, stk_basename
        ));
        check::set_bind_def(&varname, ln_no)?;
        check::indexable_elems_are_mut(&varname, ln_no)?;
    } else {
        let varname_res = fn_args::resolve_varname(&varname);
        outputs::lines_main_push(&format!(
            "    {} {} {}.{}_0",
            eq_fn, varname_res, sb_arg, stk_basename
        ));
        if var_is_ref {
            outputs::push_var_bind_event(&varname, ln_no, "use");
        }

        check::set_bind_def(&varname, ln_no)?;
        check::indexable_elems_are_mut(&varname, ln_no)?;
    }

    outputs::lines_main_push("");

    return Ok(());
}
