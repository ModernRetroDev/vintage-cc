use crate::vhl::evalpart;

use crate::vhl::errmsg::errmsg;
use crate::vhl::errmsg::VError;
use crate::vhl::line_part::LinePart;

use crate::vhl::process_eval_eq_rpn__bool::as_bool_eval_eq;
use crate::vhl::process_eval_eq_rpn__fn::as_fn_call_return;
use crate::vhl::process_eval_eq_rpn__int::as_int_eval_eq;
use crate::vhl::process_eval_eq_rpn__method::as_method_return;
use crate::vhl::process_eval_eq_rpn__slice::as_slice;
use crate::vhl::process_eval_eq_rpn__type_conv::as_type_conversion;
use crate::vhl::process_eval_eq_rpn__uint::as_uint_eval_eq;

pub fn get_lhs_vars(line: &str, ln_no: u64, no_err: bool) -> Option<Vec<String>> {
    let mut lhs_vars: Vec<String> = Vec::new();

    let mut var_ind: u8 = 0;
    let mut multi: bool = false;
    let mut first: bool = true;
    let mut next_var: String = "".to_string();
    let mut capture: String = "var".to_string();
    let mut eq_str: String = "".to_string();

    let trimmed = line.trim();

    for c in trimmed.chars() {
        if first {
            if c == ' ' || c == '\t' {
                continue;
            }
            // else
            first = false;
        }

        if capture == "var" {
            if c == ' ' || c == '\t' {
                if next_var == "" {
                    // leading whitespace
                    continue;
                } else if multi {
                    if !no_err {
                        _ = errmsg(
                            ln_no,
                            &format!(
                            "EVAL: Multi-return values must be separated by a `,` between each value."),
                        );
                    }
                    return None;
                } else {
                    lhs_vars.push(next_var.clone());
                    capture = "equals".to_string();
                    first = true;
                    continue;
                }
            } else if c == '(' {
                if next_var == "" && var_ind == 0 {
                    multi = true;
                    continue;
                } else {
                    if !no_err {
                        _ = errmsg(
                            ln_no,
                            &format!("EVAL: For multi-return values; the `(` must occur first."),
                        );
                    }
                    return None;
                }
            } else if c == ',' {
                if !multi {
                    if !no_err {
                        _ = errmsg(
                            ln_no,
                            &format!("EVAL: Unexpected comma; multi-return vars start with a `(`."),
                        );
                    }
                    return None;
                } else if next_var == "" {
                    if !no_err {
                        _ = errmsg(ln_no, &format!("EVAL: Empty/blank return var provided."));
                    }
                    return None;
                } else {
                    // this should be a fine return value
                    lhs_vars.push(next_var.clone());
                    var_ind += 1;
                    next_var = "".to_string();
                    first = true;
                }
            } else if c == ')' {
                if !multi {
                    if !no_err {
                        _ = errmsg(
                            ln_no,
                            &format!("EVAL: Unexpected `)`; only used for multi-return vars."),
                        );
                    }
                    return None;
                } else if next_var == "" {
                    if !no_err {
                        _ = errmsg(ln_no, &format!("EVAL: Empty/blank argument type provided."));
                    }
                    return None;
                } else {
                    // the final type of a multi-return evaluation
                    lhs_vars.push(next_var.clone());
                    capture = "equals".to_string();
                    first = true;
                    continue;
                }
            } else {
                next_var.push(c);
            }
        } else if capture == "equals" {
            if c == ' ' || c == '\t' {
                if !eq_str.contains("=") {
                    if !no_err {
                        _ = errmsg(
                            ln_no,
                            &format!("Expected `=` or equivalent; got `{}`.", eq_str),
                        );
                    }
                    return None;
                }
                // else; this looks good
                break;
            }
            // else
            eq_str.push(c);
        }
    }

    return Some(lhs_vars);
}

fn get_eval_type(part: &LinePart, line: &str) -> Result<String, VError> {
    let ln_no: u64 = part.ln_no;
    let varname: String;
    let var_is_ref: bool;
    let rhs0: LinePart;
    let mut next: LinePart;

    if part.next.starts_with("@") {
        var_is_ref = true;
        varname = part.next[1..].to_string();
    } else {
        var_is_ref = false;
        varname = part.next.clone();
    }

    next = part.clone();
    loop {
        if next.next.contains("=") {
            rhs0 = next.get_next()?;
            break;
        } else if next.next == "" {
            _ = errmsg(ln_no, "EVAL: Unable to separate LHS/RHS values.");
            return Err(VError::Handled);
        }

        next = next.get_next()?;
    }

    if rhs0.next == "" {
        _ = errmsg(ln_no, "EVAL: RHS of evaluation is missing.");
        return Err(VError::Handled);
    }

    //------------------------------------------------------------------------//
    // Check for a type conversion.                                           //
    //------------------------------------------------------------------------//
    next = rhs0.clone();
    loop {
        match &next.next[..] {
            "as" => {
                return Ok("type_conversion".to_string());
            }
            "" => {
                break;
            }
            _ => {}
        }

        next = next.get_next()?;
    }

    //------------------------------------------------------------------------//
    // Check for return values from functions or methods.                     //
    //------------------------------------------------------------------------//
    if evalpart::is_slice(&rhs0) {
        return Ok("slice".to_string());
    } else if evalpart::is_fn_call(&rhs0) {
        return Ok("fn_call_return".to_string());
    } else if evalpart::is_method(&rhs0, true) {
        return Ok("method_return".to_string());
    }

    //------------------------------------------------------------------------//
    // If not a function return or method call; make there is only one var on //
    // the left hand side.                                                    //
    //------------------------------------------------------------------------//
    let lhs_vars = match get_lhs_vars(line, part.ln_no, false) {
        Some(vars) => vars,
        None => {
            _ = errmsg(
                part.ln_no,
                "Unable to isolate variables on LHS of evaluation.",
            );
            return Err(VError::Handled);
        }
    };
    let req_rets = lhs_vars.len();
    if req_rets > 1 {
        _ = errmsg(
            part.ln_no,
            "Evaluations return only a single value; not multiple.",
        );
        return Err(VError::Handled);
    }

    //------------------------------------------------------------------------//
    // Determine the element size required to accomplish this calculation.    //
    //------------------------------------------------------------------------//
    let mut retval_btype = evalpart::get_basetype(part.ln_no, &varname, true, false)?;

    if var_is_ref {
        if !retval_btype.ends_with(":ptr") {
            _ = errmsg(
                ln_no,
                &format!(
                    "Reference addresses `@{}`may only be set for pointers.",
                    varname
                ),
            );
            return Err(VError::Handled);
        }
        retval_btype = "ptr".to_string();
    } else if retval_btype.ends_with(":ptr") {
        retval_btype = retval_btype[..retval_btype.len() - 4].to_string();
    }

    if retval_btype == "slice,str" {
        retval_btype = "char".to_string();
    } else if retval_btype.starts_with("slice,") {
        retval_btype = retval_btype[6..].to_string();
    } else if retval_btype.starts_with("[]") {
        retval_btype = retval_btype[2..].to_string();
    }
    if retval_btype.starts_with("str,") {
        retval_btype = "char".to_string();
    }

    match &retval_btype[..] {
        "bool" => {
            return Ok("bool_eval_eq".to_string());
        }
        "char" | "u8" | "u16" | "u24" | "ptr" => {
            return Ok("unsigned_eval_eq".to_string());
        }
        "i8" | "i16" | "i24" => {
            return Ok("signed_eval_eq".to_string());
        }
        _ => {
            _ = errmsg(
                ln_no,
                &format!(
                    "Unsupported vartype `{}`; for `{}` in eval.",
                    retval_btype, varname
                ),
            );
            return Err(VError::Handled);
        }
    }
}

pub fn now(part: LinePart, line: &str) -> Result<(), VError> {
    let ln_no: u64 = part.ln_no;

    let eval_type = get_eval_type(&part, line)?;

    match &eval_type[..] {
        "bool_eval_eq" => {
            return as_bool_eval_eq(part, line);
        }
        "unsigned_eval_eq" => {
            return as_uint_eval_eq(part, line);
        }
        "signed_eval_eq" => {
            return as_int_eval_eq(part, line);
        }
        "fn_call_return" => {
            return as_fn_call_return(&part, line);
        }
        "method_return" => {
            return as_method_return(&part, line);
        }
        "slice" => {
            return as_slice(&part, line);
        }
        "type_conversion" => {
            return as_type_conversion(&part, line);
        }
        _ => {
            return errmsg(ln_no, &format!("Unhandled eval type `{eval_type}`."));
        }
    }
}
