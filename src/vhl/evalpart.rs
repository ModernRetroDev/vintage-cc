use crate::vhl::array;
use crate::vhl::outputs;
use crate::vhl::process_fn_call;
use crate::vhl::type_strings;

use crate::vhl::errmsg::errmsg;
use crate::vhl::errmsg::VError;
use crate::vhl::line_part::LinePart;

pub fn check(ln_no: u64, epart: &str) -> Result<(), VError> {
    let varname: String;

    if array::arg_is_array(epart) {
        varname = array::get_array_name(ln_no, epart)?;
    } else if epart.contains("@:") {
        return Ok(());
    } else {
        if epart.starts_with("@") {
            varname = epart[1..].to_string();
        } else {
            varname = epart.to_string();
        }
    }

    outputs::push_var_bind_event(&varname, ln_no, "use");

    match outputs::get_var_state(&varname) {
        Some(var_state) => {
            if var_state.maybe_def {
                return errmsg(
                    ln_no,
                    &format!(
                        "Cannot use value of possibly undefined variable `{}`.",
                        varname
                    ),
                );
            } else if !var_state.defined {
                return errmsg(
                    ln_no,
                    &format!("Cannot use value of undefined variable `{}`.", varname),
                );
            }
            // else; everything is okay; mark as used...
            outputs::push_var_bind_event(&varname, ln_no, "use");
        }
        None => {}
    }

    return Ok(());
}

pub fn get_basetype(
    ln_no: u64,
    epart: &str,
    deref_okay: bool,
    no_err: bool,
) -> Result<String, VError> {
    if array::arg_is_array(epart) {
        return array::get_arraytype_basetype(ln_no, epart);
    } else if type_strings::arg_is_strings_index(epart) {
        return Ok("char".to_string());
    } else if is_subbyte_access(epart) {
        return Ok("u8".to_string());
    } else if deref_okay && epart.contains("@:") {
        match epart.find("@:") {
            Some(stop_ind) => {
                return Ok(epart[..stop_ind].to_string());
            }
            None => {
                if !no_err {
                    _ = errmsg(
                        ln_no,
                        &format!("Unable to process dereference `{}`.", epart),
                    );
                }
                return Err(VError::Handled);
            }
        }
    } else if epart.starts_with("@") {
        return Ok("ptr".to_string());
    } else if epart.ends_with("@") {
        return Ok("addr:data".to_string());
    } else {
        match outputs::get_vartype(epart) {
            Some(vtype) => {
                if vtype.starts_with("[]") {
                    // this is a slice
                    return Ok(vtype[2..].to_string());
                } else if vtype.starts_with("slice,") {
                    // this is also a slice
                    return Ok(vtype[6..].to_string());
                } else {
                    return Ok(vtype);
                }
            }
            None => {
                if outputs::preproc_def_exists(epart) {
                    _ = errmsg(
                        ln_no,
                        &format!(
                            "Preprocessor definition is missing leading `#`; should be `#{}`.",
                            epart
                        ),
                    );
                } else if !no_err {
                    _ = errmsg(
                        ln_no,
                        &format!("Unable to determine the vartype of `{}`.", epart),
                    );
                }
                return Err(VError::Handled);
            }
        }
    }
}

pub fn is_op(part: &str) -> bool {
    match part {
        "+" => return true,
        "-" => return true,
        "%" => return true,
        "/" => return true,
        "*" => return true,
        "|" => return true,
        "^" => return true,
        "&" => return true,
        "<<" => return true,
        ">>" => return true,
        _ => return false,
    }
}

pub fn is_compare_op(part: &str) -> bool {
    match part {
        "+" => return true,
        "-" => return true,
        "%" => return true,
        "/" => return true,
        "*" => return true,
        "|" => return true,
        "^" => return true,
        "&" => return true,
        "<<" => return true,
        ">>" => return true,
        "<" => return true,
        ">" => return true,
        "<=" => return true,
        ">=" => return true,
        "==" => return true,
        "!=" => return true,
        "&&" => return true,
        "||" => return true,
        _ => return false,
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

pub fn is_method(part: &LinePart, no_err: bool) -> bool {
    if part.is_method(no_err) {
        return true;
    } else {
        return false;
    }
}

pub fn is_direct_deref(epart: &str) -> bool {
    return epart.contains("@:");
}

pub fn is_subbyte_access(epart: &str) -> bool {
    if epart.ends_with("._b0") {
        return true;
    } else if epart.ends_with("._b1") {
        return true;
    } else if epart.ends_with("._b2") {
        return true;
    } else if epart.ends_with("._b3") {
        return true;
    }
    return false;
}

pub fn is_increment(part: LinePart) -> Result<bool, VError> {
    // Look for `1 +;` on the RHS of a `x =`
    let varname: String;
    let mut eval_parts: Vec<String> = Vec::new();
    let mut next: LinePart;

    varname = part.next.clone();

    next = part.get_next()?;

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

    if eval_parts.len() == 3 {
        if eval_parts[0] != varname {
            return Ok(false);
        }
        if eval_parts[1] != "1" {
            return Ok(false);
        }
        if eval_parts[2] != "+" {
            return Ok(false);
        }
        return Ok(true);
    }
    return Ok(false);
}

pub fn is_decrement(part: LinePart) -> Result<bool, VError> {
    // Look for `1 -;` on the RHS of a `x =`
    let varname: String;
    let mut eval_parts: Vec<String> = Vec::new();
    let mut next: LinePart;

    varname = part.next.clone();

    next = part.get_next()?;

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

    if eval_parts.len() == 3 {
        if eval_parts[0] != varname {
            return Ok(false);
        }
        if eval_parts[1] != "1" {
            return Ok(false);
        }
        if eval_parts[2] != "-" {
            return Ok(false);
        }
        return Ok(true);
    }
    return Ok(false);
}

pub fn is_slice(part: &LinePart) -> bool {
    let mut varname: String = "".to_string();
    let mut srange: String = "".to_string();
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
    if loop_lbl.len() <= 1 {
        return false;
    }
    if !loop_lbl.chars().nth(0).unwrap().is_alphabetic() {
        return false;
    }

    for next in loop_lbl[1..].chars() {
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
