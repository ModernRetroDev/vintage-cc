use crate::vhl::evalpart;
use crate::vhl::outputs;

use crate::vhl::binding::BindingState;
use crate::vhl::errmsg::errmsg;
use crate::vhl::errmsg::VError;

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

pub fn indexable_elems_are_mut(varname: &str, ln_no: u64) -> Result<(), VError> {
    // check if an indexable supports mutation of elements
    if !outputs::get_var_elems_are_mut(&varname).unwrap() {
        return errmsg(
            ln_no,
            &format!(
                "Cannot use variable `{}` here; its elements are immutable.",
                varname
            ),
        );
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
    let varname: String;
    if varname_raw.contains("[") {
        let split_pos = varname_raw.find("[").unwrap();
        varname = varname_raw[..split_pos].to_string();
    } else {
        varname = varname_raw.to_string();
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

pub fn not_in_global_block(ln_no: u64) -> Result<(), VError> {
    if outputs::globalblk_is_active() {
        return errmsg(
            ln_no,
            &format!(
                "Only let statements are allowed within global blocks.",
            ),
        );
    }
    return Ok(());
}
