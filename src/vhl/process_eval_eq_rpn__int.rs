use crate::vhl::array;
use crate::vhl::check;
use crate::vhl::fn_args;
use crate::vhl::outputs;
use crate::vhl::rpn__int;

use crate::vhl::errmsg::errmsg;
use crate::vhl::errmsg::VError;
use crate::vhl::evalpart;
use crate::vhl::line_part::LinePart;

pub fn as_int_eval_eq(part: LinePart, line: &str) -> Result<(), VError> {
    let ln_no: u64 = part.ln_no;
    let varname: String;
    let varname0: String; // may include leading `@`
    let var_is_ref: bool;
    let var_is_deref: bool;
    let mut sugar: Option<String> = None;
    let next: LinePart;
    let eval_part: LinePart;
    let mut trailing_eval: Vec<String> = vec![];
    let mut req_elem_sz: u8;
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
                &format!(
                    "Unsupported vartype `{}`; for `{}` in eval.",
                    retval_btype, varname
                ),
            );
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

        match &vtype[..] {
            "i8" => {
                if array::arg_is_array(&varname) {
                    println!("TODO: EVAL_EQ: increment array value!!!");
                } else {
                    outputs::lines_main_push(&format!("    increment__i8 .{}", varname));
                    outputs::lines_main_push("");

                    return check::set_bind_def(&varname, ln_no);
                }
            }
            "i16" => {
                if array::arg_is_array(&varname) {
                    println!("TODO: EVAL_EQ: increment array value!!!");
                } else {
                    outputs::lines_main_push(&format!("    increment__i16 .{}", varname));
                    outputs::lines_main_push("");

                    return check::set_bind_def(&varname, ln_no);
                }
            }
            "i24" => {
                if array::arg_is_array(&varname) {
                    println!("TODO: EVAL_EQ: increment array value!!!");
                } else {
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
        // since += and -= require an existing value; make sure its defined
        evalpart::check(ln_no, &varname)?;

        let vtype = evalpart::get_basetype(ln_no, &varname, true, false)?;

        match &vtype[..] {
            "i8" => {
                if array::arg_is_array(&varname) {
                    println!("TODO: EVAL_EQ: decrement array value!!!");
                } else {
                    outputs::lines_main_push(&format!("    decrement__i8 .{}", varname));
                    outputs::lines_main_push("");

                    return check::set_bind_def(&varname, ln_no);
                }
            }
            "i16" => {
                if array::arg_is_array(&varname) {
                    println!("TODO: EVAL_EQ: decrement array value!!!");
                } else {
                    outputs::lines_main_push(&format!("    decrement__i16 .{}", varname));
                    outputs::lines_main_push("");

                    return check::set_bind_def(&varname, ln_no);
                }
            }
            "i24" => {
                if array::arg_is_array(&varname) {
                    println!("TODO: EVAL_EQ: decrement array value!!!");
                } else {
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

    may_fail = rpn__int::eval_may_fail(eval_part.clone(), line, true, req_elem_sz, &trailing_eval)?;
    if may_fail {
        // we will need a `._error` var if the evaluation could fail
        outputs::set_error_in_active_fn();
        outputs::lines_main_push("    equals__bool_bool ._error false");
    }

    // Check for a valid line terminator. `;`
    check::line_termination(may_fail, line, ln_no)?;

    (req_elem_sz, _) = rpn__int::eval_rpn_int(
        eval_part.clone(),
        line,
        true,
        req_elem_sz,
        &trailing_eval,
        true,
    )?;

    match req_elem_sz {
        1 => {
            stk_basename = "_sstk_8".to_string();
            if retval_btype == "ptr" {
                eq_fn = format!("equals__ptr_i8");
            } else {
                eq_fn = format!("equals__{}{}_i8", retval_btype, ptr_suffix)
            }
        }
        2 => {
            stk_basename = "_sstk_16".to_string();
            if retval_btype == "ptr" {
                eq_fn = format!("equals__ptr_i16")
            } else {
                eq_fn = format!("equals__{}{}_i16", retval_btype, ptr_suffix)
            }
        }
        3 => {
            stk_basename = "_sstk_24".to_string();
            if retval_btype == "ptr" {
                eq_fn = format!("equals__ptr_i24")
            } else {
                eq_fn = format!("equals__{}{}_i24", retval_btype, ptr_suffix)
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
    check::invalid_indexing(ln_no, &varname)?;

    if array::arg_is_array(&varname) {
        let eval_final: String = format!(".{}_0", stk_basename);
        array::store_value(ln_no, &varname, &eval_final)?;
        check::set_bind_def(&varname, ln_no)?;
        check::indexable_elems_are_mut(&varname, ln_no)?;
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
        check::set_bind_def(&varname, ln_no)?;
        check::indexable_elems_are_mut(&varname, ln_no)?;
    } else {
        let varname_res = fn_args::resolve_varname(&varname);
        outputs::lines_main_push(&format!(
            "    {} {} .{}_0",
            eq_fn, varname_res, stk_basename
        ));
        check::set_bind_def(&varname, ln_no)?;
        check::indexable_elems_are_mut(&varname, ln_no)?;
    }

    outputs::lines_main_push("");

    return Ok(());
}
