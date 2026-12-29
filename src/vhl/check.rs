use crate::vhl::array;
use crate::vhl::evalpart;
use crate::vhl::fn_args;
use crate::vhl::line_part;
use crate::vhl::outputs;

use crate::vhl::binding::BindingState;
use crate::vhl::errmsg::errmsg;
use crate::vhl::errmsg::VError;

/// are we indexing into a value that isn't an array or slice?
pub fn invalid_indexing(ln_no: u64, epart: &str) -> Result<(), VError> {
    if !epart.contains("[") {
        return Ok(());
    }

    let mut lhs: String = "".to_string();
    for (ind, val) in epart.split("[").enumerate() {
        match ind {
            0 => {
                lhs = val.to_string();
                break;
            }
            _ => {}
        }
    }

    is_unincluded_global(ln_no, &lhs)?;

    if !(array::arg_is_array(&lhs)
        || array::arg_is_slice(&lhs)
        || fn_args::is_type_str(ln_no, &lhs, true))
    {
        match outputs::get_vartype(&lhs) {
            Some(var_type) => {
                return errmsg(
                    ln_no,
                    &format!(
                        "Indexing not supported for binding `{}`; is type `{}`.",
                        &lhs, var_type
                    ),
                );
            }
            None => {
                return errmsg(
                    ln_no,
                    &format!("Indexing not supported for binding `{}`.", &lhs),
                );
            }
        }
    }

    return Ok(());
}

pub fn is_unincluded_global(ln_no: u64, epart: &str) -> Result<(), VError> {
    let mut gblk_name: String = "".to_string();
    let mut gvar_name: String = "".to_string();

    if !epart.contains("::") {
        return Ok(());
    }

    for (partind, partval) in epart.split("::").enumerate() {
        match partind {
            0 => gblk_name = partval.to_string(),
            1 => gvar_name = partval.to_string(),
            _ => {}
        }
    }

    if !outputs::get_global_vartype(&gblk_name, &gvar_name).is_some() {
        // this is not a global variable
        return Ok(());
    }

    if !outputs::varname_is_global_ref_in_active_fn(epart) {
        return errmsg(
            ln_no,
            &format!(
                "Specified global `{}::{}` exists; but was not requested by the fn (using a `glob`).",
                &gblk_name, &gvar_name
            ),
        );
    }

    return Ok(());
}

pub fn variable(ln_no: u64, epart: &str) -> Result<(), VError> {
    match outputs::get_var_state(&epart) {
        Some(var_state) => {
            if var_state.maybe_def {
                return errmsg(
                    ln_no,
                    &format!(
                        "Cannot use value of possibly undefined variable `{}`.",
                        epart
                    ),
                );
            } else if !var_state.defined {
                return errmsg(
                    ln_no,
                    &format!("Cannot use value of undefined variable `{}`.", epart),
                );
            } else if !var_state.valid {
                return errmsg(
                    ln_no,
                    &format!(
                        "Cannot use value of variable `{}`; it has been invalidated.",
                        epart
                    ),
                );
            } else if var_state.maybe_valid {
                return errmsg(
                    ln_no,
                    &format!(
                        "Cannot use value of variable `{}`; it is possibly invalidated.",
                        epart
                    ),
                );
            }
            // else; everything is okay; mark as used...
            outputs::push_var_bind_event(epart, ln_no, "use");
        }
        None => {
            return errmsg(
                ln_no,
                &format!(
                    "Unable to determine state of `{}`; is this a variable?",
                    epart
                ),
            );
        }
    }
    return Ok(());
}

pub fn variable_is_of_type(ln_no: u64, vname: &str, vtype: &str) -> Result<(), VError> {
    let base_type = evalpart::get_basetype(ln_no, &vname, true, true);

    match &vtype[..] {
        "i8" => match base_type {
            Ok(vt) => {
                if vt == "i8" || vt == "i8:ptr" {
                    return Ok(());
                }
            }
            Err(_) => {
                if fn_args::is_type_i8(ln_no, &vname, true) {
                    return Ok(());
                }
            }
        },
        "i16" => match base_type {
            Ok(vt) => {
                if vt == "i16" || vt == "i16:ptr" {
                    return Ok(());
                }
            }
            Err(_) => {
                if fn_args::is_type_i16(ln_no, &vname, true) {
                    return Ok(());
                }
            }
        },
        "i24" => match base_type {
            Ok(vt) => {
                if vt == "i24" || vt == "i24:ptr" {
                    return Ok(());
                }
            }
            Err(_) => {
                if fn_args::is_type_i24(ln_no, &vname, true) {
                    return Ok(());
                }
            }
        },
        //
        "str" => match base_type {
            Ok(vt) => {
                if vt.starts_with("str,8") {
                    return Ok(());
                } else if vt.starts_with("str,16") || vt == "str" {
                    return Ok(());
                } else {
                    return errmsg(
                        ln_no,
                        &format!("Expected type `str`; got `{}`, type: `{}`.", vname, vt),
                    );
                }
            }
            Err(_) => {
                return errmsg(ln_no, &format!("Expected type `str`; got `{}`.", vname));
            }
        },
        //
        "str8" => match base_type {
            Ok(vt) => {
                if vt.starts_with("str,8") {
                    return Ok(());
                } else {
                    return errmsg(
                        ln_no,
                        &format!("Expected type `str8`; got `{}`, type: `{}`.", vname, vt),
                    );
                }
            }
            Err(_) => {
                return errmsg(ln_no, &format!("Expected type `str8`; got `{}`.", vname));
            }
        },
        //
        "str16" => match base_type {
            Ok(vt) => {
                if vt.starts_with("str,16") {
                    return Ok(());
                } else {
                    return errmsg(
                        ln_no,
                        &format!("Expected type `str16`; got `{}`, type: `{}`.", vname, vt),
                    );
                }
            }
            Err(_) => {
                return errmsg(ln_no, &format!("Expected type `str16`; got `{}`.", vname));
            }
        },
        //
        "str*" => match base_type {
            Ok(vt) => {
                if vt.starts_with("str,8") {
                    return Ok(());
                } else if vt.starts_with("str,16") || vt == "str" {
                    return Ok(());
                } else if vt == "slice,str" {
                    return Ok(());
                } else {
                    return errmsg(
                        ln_no,
                        &format!("Expected type `str*`; got `{}`, type: `{}`.", vname, vt),
                    );
                }
            }
            Err(_) => {
                return errmsg(ln_no, &format!("Expected type `str`; got `{}`.", vname));
            }
        },
        //
        "u8" => match base_type {
            Ok(vt) => {
                if vt == "u8" || vt == "u8:ptr" {
                    return Ok(());
                }
            }
            Err(_) => {
                if fn_args::is_type_u8(ln_no, &vname, true) {
                    return Ok(());
                }
            }
        },
        "u16" => match base_type {
            Ok(vt) => {
                if vt == "u16" || vt == "u16:ptr" {
                    return Ok(());
                }
            }
            Err(_) => {
                if fn_args::is_type_u16(ln_no, &vname, true) {
                    return Ok(());
                }
            }
        },
        "u24" => match base_type {
            Ok(vt) => {
                if vt == "u24" || vt == "u24:ptr" {
                    return Ok(());
                }
            }
            Err(_) => {
                if fn_args::is_type_u24(ln_no, &vname, true) {
                    return Ok(());
                }
            }
        },
        //
        "bool" => match base_type {
            Ok(vt) => {
                if vt == "bool" || vt == "bool:ptr" {
                    return Ok(());
                }
            }
            Err(_) => {
                if fn_args::is_type_bool(ln_no, &vname, true) {
                    return Ok(());
                }
            }
        },
        //
        _ => {
            return errmsg(
                ln_no,
                &format!("Unhandled type `{}` in variable_is_type_of().", vtype),
            );
        }
    }
    return errmsg(
        ln_no,
        &format!("Expected type `{}`; got value `{}`.", vtype, vname),
    );
}

pub fn indexable_elems_are_mut(varname: &str, ln_no: u64) -> Result<(), VError> {
    // check if an indexable supports mutation of elements
    match outputs::get_var_elems_are_mut(&varname) {
        Some(are_mut) => {
            if !are_mut {
                return errmsg(
                    ln_no,
                    &format!(
                        "Cannot use variable `{}` here; its elements are immutable.",
                        varname
                    ),
                );
            }
        }
        None => {
            return errmsg(
                ln_no,
                &format!("Unable to determine mutability of `{}`.", varname),
            );
        }
    }
    return Ok(());
}

pub fn loop_label_is_valid(label: &str, ln_no: u64, is_def: bool) -> Result<(), VError> {
    let lblname: String;
    if is_def {
        if !label.ends_with(":") {
            return errmsg(ln_no, "Valid loop labels must end with a `:`.");
        }
        if label.len() < 2 {
            return errmsg(
                ln_no,
                "Valid loop labels must have a format such as `a:` or `outer:`.",
            );
        }
        lblname = label[..label.len() - 1].to_string();
    } else {
        lblname = label.to_string();
    }

    if !evalpart::is_valid_loop_label(&lblname) {
        return errmsg(
            ln_no,
            &format!("Provided loop label `{}`, is invalid.", lblname),
        );
    }

    return Ok(());
}

fn mark_sliceof_invalid(varname: &str, ln_no: u64) {
    outputs::push_var_bind_event(&varname, ln_no, "invalid");

    for slice_of in outputs::get_slices_of_var_bind(&varname).into_iter() {
        mark_sliceof_invalid(&slice_of, ln_no);
    }
}

pub fn set_bind_def(varname_raw: &str, ln_no: u64) -> Result<(), VError> {
    let mut varname: String;
    if varname_raw.contains("[") {
        let split_pos = varname_raw.find("[").unwrap();
        varname = varname_raw[..split_pos].to_string();
    } else {
        varname = varname_raw.to_string();
    }
    if varname.starts_with("@") {
        varname = varname[1..].to_string();
    }

    let var_is_mut: bool = outputs::get_var_is_mut(&varname).unwrap();
    let var_state: BindingState = outputs::get_var_state(&varname).unwrap();
    if var_state.defined && !var_is_mut {
        return errmsg(
            ln_no,
            &format!(
                "Cannot reassign the value of immutable variable `{}`.",
                varname
            ),
        );
    }

    if var_state.locked {
        return errmsg(
            ln_no,
            &format!(
                "Variable `{}` is currently locked (starting on ln:{}) and cannot be used mutably.",
                varname, var_state.lock_ln,
            ),
        );
    }

    outputs::push_var_bind_event(&varname, ln_no, "def");

    for slice_of in outputs::get_slices_of_var_bind(&varname).into_iter() {
        mark_sliceof_invalid(&slice_of, ln_no);
    }

    return Ok(());
}

pub fn within_def_block(ln_no: u64) -> Result<(), VError> {
    if outputs::defblk_is_active() {
        return errmsg(
            ln_no,
            &format!("Only definitions are allowed within `def` blocks.",),
        );
    }
    return Ok(());
}

pub fn within_fn_block(ln_no: u64) -> Result<(), VError> {
    if outputs::get_active_fn() == "" {
        return errmsg(
            ln_no,
            &format!("This type of statement is only allowed within `fn` blocks.",),
        );
    }
    return Ok(());
}

pub fn top_level_code(ln_no: u64) -> Result<(), VError> {
    if outputs::get_active_fn() != ""
        || outputs::defblk_is_active()
        || outputs::globalblk_is_active()
    {
        return errmsg(
            ln_no,
            &format!("This type of statement is only allowed in top-level code.",),
        );
    }

    return Ok(());
}

pub fn line_termination(may_fail: bool, line: &str, ln_no: u64) -> Result<String, VError> {
    // Check for a valid line terminator. `;/?`
    let ln_term: String = match line_part::get_line_terminator(line) {
        Some(t) => t,
        None => {
            _ = errmsg(
                ln_no,
                &format!("Statements must end with a terminator; generally a `;`."),
            );
            return Err(VError::Handled);
        }
    };

    if may_fail {
        if !ln_term.starts_with("?") {
            _ = errmsg(
                ln_no,
                &format!("This statement may-fail; must use a `?-type` terminator."),
            );
            return Err(VError::Handled);
        }
        match &ln_term[..] {
            "?" => {}
            "?^" => {
                if outputs::get_active_fn() == "main" {
                    _ = errmsg(
                        ln_no,
                        &format!("Throw-error terminator `?^` not allowed within main function."),
                    );
                    return Err(VError::Handled);
                }
                outputs::set_can_fail_in_active_fn();
            }
            "?!" | "?!,1" => {
                outputs::set_on_fail_terminate(1);
            }
            "?!,2" => {
                outputs::set_on_fail_terminate(2);
            }
            "?!,3" => {
                outputs::set_on_fail_terminate(3);
            }
            "?!,4" => {
                outputs::set_on_fail_terminate(4);
            }
            "?!,5" => {
                outputs::set_on_fail_terminate(5);
            }
            "?!,6" => {
                outputs::set_on_fail_terminate(6);
            }
            "?!,7" => {
                outputs::set_on_fail_terminate(7);
            }
            "?!,8" => {
                outputs::set_on_fail_terminate(8);
            }
            "?!,9" => {
                outputs::set_on_fail_terminate(9);
            }
            _ => {
                _ = errmsg(
                    ln_no,
                    &format!("Unhandled may-fail terminator `{}`.", ln_term),
                );
                return Err(VError::Handled);
            }
        }
    } else {
        if !ln_term.starts_with(";") {
            _ = errmsg(
                ln_no,
                &format!("This statement can't fail; must use a `;` terminator."),
            );
            return Err(VError::Handled);
        }
    }
    return Ok(ln_term);
}
