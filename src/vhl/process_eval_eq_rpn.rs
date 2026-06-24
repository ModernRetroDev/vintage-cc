use crate::vhl::array;
use crate::vhl::outputs;
use crate::vhl::process_fn_call;

use crate::vhl::errmsg::errmsg;
use crate::vhl::line_part::LinePart;

use crate::vhl::process_eval_eq_rpn__int::as_int_eval_eq;
use crate::vhl::process_eval_eq_rpn__uint::as_uint_eval_eq;
use crate::vhl::process_eval_eq_rpn__fn::as_fn_call_return;
use crate::vhl::process_eval_eq_rpn__method::as_method_return;


pub fn eval_part_is_op(part: &str) -> bool {
    match part {
        "+"  => { return true },
        "-"  => { return true },
        "|"  => { return true },
        "&"  => { return true },
        "<<" => { return true },
        ">>" => { return true },
        _ => { return false }
    }
}

fn eval_part_is_fn_call(part: &LinePart) -> bool {
    if process_fn_call::is_simple_fn_call(part) {
        return true;
    } else if process_fn_call::is_fn_call_with_args(part) {
        return true;
    } else {
        return false;
    }
}

fn eval_part_is_method(part: &LinePart) -> bool {
    if part.is_method() {
        return true;
    } else {
        return false;
    }
}

pub fn is_direct_deref(epart: &str) -> bool {
    return epart.contains("@:");
}

pub fn check_evalpart(ln_no: u64, epart: &str) -> bool {
    let varname: String; 

    if array::arg_is_array(epart) {
        varname = match array::get_array_name(ln_no, epart) {
            Some(vname) => vname,
            None => {
                errmsg(ln_no, &format!(
                    "Unable to isolate array name from `{}`.", 
                    epart));
                return true;
            }
        }
    } else if epart.contains("@:") {
        return false;
    } else {
        if epart.starts_with("@") {
            varname = epart[1..].to_string();
        } else {
            varname = epart.to_string();
        }
    }

    outputs::push_var_bind_event(
        &varname, 
        ln_no,
        "use",
    );

    match outputs::get_var_state(&varname) {
        Some(var_state) => {
            if var_state.maybe_def {
                errmsg(ln_no, &format!(
                    "Cannot use value of possibly undefined variable `{}`.", 
                    varname));
                return true;
            } else if !var_state.defined {
                errmsg(ln_no, &format!(
                    "Cannot use value of undefined variable `{}`.", varname));
                return true;
            }
            // else; everything is okay; mark as used...
            outputs::push_var_bind_event(
                &varname, 
                ln_no,
                "use",
            );
        },
        None => {},
    }

    return false;
}

pub fn get_evalpart_basetype(ln_no: u64, epart: &str) -> Option<String> {
    if array::arg_is_array(epart) {
        match array::get_arraytype_basetype(ln_no, epart) {
            Some(btype) => {
                return Some(btype);
            },
            None => {
                return None;
            },
        }
    } else if epart.contains("@:") {
        match epart.find("@:") {
            Some(stop_ind) => {
                return Some(epart[..stop_ind].to_string());
            },
            None => {
                return None;
            }
        }
    } else {
        match outputs::get_vartype(epart) {
            Some(vtype) => {
                return Some(vtype);
            },
            None => {
                return None;
            },
        }
    }
}

pub fn eval_is_increment(part: LinePart) -> bool {
    // Look for `1 +;` on the RHS of a `x =`
    let     varname:          String;
    let mut eval_parts:       Vec<String>  = Vec::new();
    let mut next:             LinePart;

    varname = part.next.clone();

    next = part.get_next();

    loop {
        next = next.get_next();
        if next.next == "" {
            break;
        }
        let trimmed: String;
        if next.next.ends_with(";") {
            let stop_len = next.next.len() -1;
            trimmed = next.next[..stop_len].to_string();
        } else {
            trimmed = next.next.clone();
        }

        eval_parts.push(trimmed.clone());
    }

    if eval_parts.len() == 3 {
        if eval_parts[0] != varname {
            return false;
        }
        if eval_parts[1] != "1"{
            return false;
        }
        if eval_parts[2] != "+"{
            return false;
        }
        return true;
    }
    return false;
}

pub fn eval_is_decrement(part: LinePart) -> bool {
    // Look for `1 -;` on the RHS of a `x =`
    let     varname:    String;
    let mut eval_parts: Vec<String>  = Vec::new();
    let mut next:       LinePart;

    varname = part.next.clone();

    next = part.get_next();

    loop {
        next = next.get_next();
        if next.next == "" {
            break;
        }
        let trimmed: String;
        if next.next.ends_with(";") {
            let stop_len = next.next.len() -1;
            trimmed = next.next[..stop_len].to_string();
        } else {
            trimmed = next.next.clone();
        }

        eval_parts.push(trimmed.clone());
    }

    if eval_parts.len() == 3 {
        if eval_parts[0] != varname {
            return false;
        }
        if eval_parts[1] != "1"{
            return false;
        }
        if eval_parts[2] != "-"{
            return false;
        }
        return true;
    }
    return false;
}

pub fn get_lhs_vars(line: &str, ln_no: u64) -> Option<Vec<String>> {
    let mut lhs_vars: Vec<String> = Vec::new();

    let mut var_ind:  u8     = 0;
    let mut multi:    bool   = false;
    let mut first:    bool   = true;
    let mut next_var: String = "".to_string();
    let mut capture:  String = "var".to_string();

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
                    errmsg(ln_no, &format!(
                        "EVAL: Multi-return values must be separated by a `,` between each value."));
                    return None;
                } else {
                    lhs_vars.push(next_var.clone());
                    capture = "equals".to_string();
                    first   = true;
                    continue;
                }
            } else if c == '(' {
                if next_var == "" && var_ind == 0 {
                    multi = true;
                    continue
                } else {
                    errmsg(ln_no, &format!(
                        "EVAL: For multi-return values; the `(` must occur first."));
                    return None;
                }
            } else if c == ',' {
                if !multi {
                    errmsg(ln_no, &format!(
                        "EVAL: Unexpected comma; multi-return vars start with a `(`."));
                    return None;
                } else if next_var == "" {
                    errmsg(ln_no, &format!(
                        "EVAL: Empty/blank return var provided."));
                    return None;
                } else {
                    // this should be a fine return value
                    lhs_vars.push(next_var.clone());
                    var_ind += 1;
                    next_var = "".to_string();
                    first         = true;
                }
            } else if c == ')' {
                if !multi {
                    errmsg(ln_no, &format!(
                        "EVAL: Unexpected `)`; only used for multi-return vars."));
                    return None;
                } else if next_var == "" {
                    errmsg(ln_no, &format!(
                        "EVAL: Empty/blank argument type provided."));
                    return None;
                } else {
                    // the final type of a multi-return evaluation
                    lhs_vars.push(next_var.clone());
                    capture = "equals".to_string();
                    first   = true;
                    continue;
                }
            } else {
                next_var.push(c);
            }
        } else if capture == "equals" {
            if c != '=' {
                errmsg(ln_no, &format!(
                    "EVAL: Expected `=`; got `{}`.", c));
                return None;
            }
            break;
        }
    }

    return Some(lhs_vars);
}

fn get_eval_type(part: &LinePart) -> Option<String> {
    let ln_no:        u64 = part.ln_no;
    let varname:      String;
    let var_is_ref:   bool;
    // let var_is_deref: bool;
    let rhs0:         LinePart;

    if part.next.starts_with("@") {
        var_is_ref = true;
        varname = part.next[1..].to_string();
    } else {
        var_is_ref = false;
        varname = part.next.clone();
    }

    if is_direct_deref(&varname) {
        // var_is_deref = true;
    } else if varname.starts_with('(') {
        return Some("fn_call_return".to_string());
    } else if outputs::get_vartype(&varname).is_none() {
        errmsg(ln_no, &format!(
            "EVAL: Unable to save evaluated value to undeclared variable `{}`.",
            varname));
        return None;
    } else {
        // var_is_deref = false;
    }

    //------------------------------------------------------------------------//
    // Check for faster implementations: increment, decrement, `+=`, or `-=`. //
    //------------------------------------------------------------------------//
    // if eval_is_increment(part.clone()) {
    //     return Some("increment".to_string());
    // }
    // if eval_is_decrement(part.clone()) {
    //     return Some("decrement".to_string());
    // }

    //------------------------------------------------------------------------//
    // Else: Operation is more complicated; a stack will be required.         //
    //------------------------------------------------------------------------//
    rhs0 = part.get_next().get_next();
    if eval_part_is_fn_call(&rhs0) {
        return Some("fn_call_return".to_string());
    } else if eval_part_is_method(&rhs0) {
        return Some("method_return".to_string());
    }

    //------------------------------------------------------------------------//
    // Determine the element size required to accomplish this calculation.    //
    //------------------------------------------------------------------------//
    // let mut ptr_suffix: String = "".to_string();
    let mut retval_btype: String = 
        get_evalpart_basetype(part.ln_no, &varname).unwrap();

    if var_is_ref {
        if !retval_btype.ends_with(":ptr") {
            errmsg(ln_no, &format!(
                "Reference addresses `@{}`may only be set for pointers.",
                varname));
            return None;
        }
        retval_btype = "ptr".to_string();
    } else if retval_btype.ends_with(":ptr") {
        retval_btype = retval_btype[..retval_btype.len()-4].to_string();
    }
    match &retval_btype[..] {
        "char" |
        "u8"   |
        "u16"  |
        "u24"  |
        "ptr"  => { return Some("unsigned_eval_eq".to_string()); },
        "i8"   |
        "i16"  |
        "i24"  => { return Some("signed_eval_eq".to_string()); },
        _      => {
            errmsg(ln_no, &format!(
                "Unsupported vartype for `{}` in eval.",
                varname));
            return None;
        }
    }
}

pub fn now(part: LinePart, line: &str) -> bool {
    let ln_no: u64 = part.ln_no;

    let eval_type = match get_eval_type(&part) {
        Some(t) => { t },
        None => { return true; },
    };
    // println!("ln[{ln_no}] = `{line}`");
    // println!(" ^^^ eval_type = `{eval_type}`");
    // println!();

    match &eval_type[..] {
        "unsigned_eval_eq" => {
            return as_uint_eval_eq(part, line);
        },
        "signed_eval_eq" => {
            return as_int_eval_eq(part, line);
        },
        "fn_call_return" => {
            return as_fn_call_return(&part, line);
        },
        "method_return" => {
            return as_method_return(&part, line);
        },
        _ => {
            errmsg(ln_no, &format!(
                "Unhandled eval type `{eval_type}`."));
            return true;
        }
    }
}
