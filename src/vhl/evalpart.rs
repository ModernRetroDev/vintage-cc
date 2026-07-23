use crate::vhl::array;
use crate::vhl::outputs;
use crate::vhl::process_fn_call;

use crate::vhl::errmsg::errmsg;
use crate::vhl::line_part::LinePart;


pub fn check(ln_no: u64, epart: &str) -> bool {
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

pub fn get_basetype(ln_no: u64, epart: &str, deref_okay: bool) -> Option<String> {
    if array::arg_is_array(epart) {
        match array::get_arraytype_basetype(ln_no, epart) {
            Some(btype) => {
                return Some(btype);
            },
            None => {
                return None;
            },
        }
    } else if deref_okay && epart.contains("@:") {
        match epart.find("@:") {
            Some(stop_ind) => {
                return Some(epart[..stop_ind].to_string());
            },
            None => {
                return None;
            }
        }
    } else if epart.starts_with("@") {
        return Some("ptr".to_string());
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

pub fn is_op(part: &str) -> bool {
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

pub fn is_compare_op(part: &str) -> bool {
    match part {
        "+"  => { return true },
        "-"  => { return true },
        "|"  => { return true },
        "&"  => { return true },
        "<<" => { return true },
        ">>" => { return true },
        "<"  => { return true },
        ">"  => { return true },
        "<=" => { return true },
        ">=" => { return true },
        "==" => { return true },
        "!=" => { return true },
        "&&" => { return true },
        "||" => { return true },
        _ => { return false }
    }
}

pub fn is_fn_call(part: &LinePart) -> bool {
    if process_fn_call::is_simple_fn_call(part) {
        return true;
    } else if process_fn_call::is_fn_call_with_args(part) {
        return true;
    } else {
        return false;
    }
}

pub fn is_method(part: &LinePart) -> bool {
    if part.is_method() {
        return true;
    } else {
        return false;
    }
}

pub fn is_direct_deref(epart: &str) -> bool {
    return epart.contains("@:");
}

pub fn is_increment(part: LinePart) -> bool {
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

pub fn is_decrement(part: LinePart) -> bool {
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

pub fn is_slice(part: &LinePart) -> bool {
    let mut varname: String = "".to_string();
    let mut srange:  String = "".to_string();
    let mut collect: bool = false;

    for c in part.next.chars() {
        if collect {
            if c == ']' {
                break;
            }
            srange.push(c);
        } else {
            if c == '[' {
                collect = true;
                continue;
            } else {
                varname.push(c)
            }
        }
    }

    if varname.len() == 0 {
        return false;
    }
    if srange.contains("..") {
        return true;
    }

    return false;
}

pub fn is_valid_loop_label(loop_lbl: &str) -> bool {
    if !loop_lbl.starts_with("@") {
        return false;
    }
    if loop_lbl.len() <= 1 {
        return false;
    }
    if ! loop_lbl.chars().nth(1).unwrap().is_alphabetic() {
        return false;
    }

    for next in loop_lbl[2..].chars() {
        if next.is_alphabetic() {
            continue;
        }
        if next.is_digit(10) {
            continue;
        }
        if next == '_' {
            continue;
        }
        // else; invalid character
        return false;
    }

    return true;
}
