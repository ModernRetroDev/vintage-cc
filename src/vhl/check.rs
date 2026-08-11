use crate::vhl::evalpart;
use crate::vhl::outputs;

use crate::vhl::binding::BindingState;
use crate::vhl::errmsg::errmsg;

pub fn variable(ln_no: u64, epart: &str) -> bool {
    match outputs::get_var_state(&epart) {
        Some(var_state) => {
            if var_state.maybe_def {
                errmsg(
                    ln_no,
                    &format!(
                        "Cannot use value of possibly undefined variable `{}`.",
                        epart
                    ),
                );
                return true;
            } else if !var_state.defined {
                errmsg(
                    ln_no,
                    &format!("Cannot use value of undefined variable `{}`.", epart),
                );
                return true;
            } else if !var_state.valid {
                errmsg(
                    ln_no,
                    &format!(
                        "Cannot use value of variable `{}`; it has been invalidated.",
                        epart
                    ),
                );
                return true;
            } else if var_state.maybe_valid {
                errmsg(
                    ln_no,
                    &format!(
                        "Cannot use value of variable `{}`; it is possibly invalidated.",
                        epart
                    ),
                );
                return true;
            }
            // else; everything is okay; mark as used...
            outputs::push_var_bind_event(epart, ln_no, "use");
        }
        None => {
            errmsg(
                ln_no,
                &format!(
                    "Unable to determine state of `{}`; is this a variable?",
                    epart
                ),
            );
            return true;
        }
    }
    return false;
}

pub fn indexable_elems_are_mut(varname: &str, ln_no: u64) -> bool {
    // check if an indexable supports mutation of elements
    if !outputs::get_var_elems_are_mut(&varname).unwrap() {
        errmsg(
            ln_no,
            &format!(
                "Cannot use variable `{}` here; its elements are immutable.",
                varname
            ),
        );
        return true;
    }
    return false;
}

pub fn loop_label_is_valid(label: &str, ln_no: u64, is_def: bool) -> bool {
    let lblname: String;
    if is_def {
        if !label.ends_with(":") {
            errmsg(ln_no, "Valid loop labels must end with a `:`.");
            return false;
        }
        if label.len() < 2 {
            errmsg(
                ln_no,
                "Valid loop labels must have a format such as `a:` or `outer:`.",
            );
            return false;
        }
        lblname = label[..label.len() - 1].to_string();
    } else {
        lblname = label.to_string();
    }

    if !evalpart::is_valid_loop_label(&lblname) {
        errmsg(
            ln_no,
            &format!("Provided loop label `{}`, is invalid.", lblname),
        );
    }

    return true;
}

fn mark_sliceof_invalid(varname: &str, ln_no: u64) {
    outputs::push_var_bind_event(&varname, ln_no, "invalid");

    for slice_of in outputs::get_slices_of_var_bind(&varname).into_iter() {
        mark_sliceof_invalid(&slice_of, ln_no);
    }
}

pub fn set_bind_def(varname: &str, ln_no: u64) -> bool {
    let var_is_mut: bool = outputs::get_var_is_mut(&varname).unwrap();
    let var_state: BindingState = outputs::get_var_state(&varname).unwrap();
    if var_state.defined && !var_is_mut {
        errmsg(
            ln_no,
            &format!(
                "Cannot reassign the value of immutable variable `{}`.",
                varname
            ),
        );
        return true;
    }

    if var_state.locked {
        errmsg(
            ln_no,
            &format!(
                "Variable `{}` is currently locked (starting on ln:{}) and cannot be used mutably.",
                varname, var_state.lock_ln,
            ),
        );
        return true;
    }

    outputs::push_var_bind_event(&varname, ln_no, "def");

    for slice_of in outputs::get_slices_of_var_bind(&varname).into_iter() {
        mark_sliceof_invalid(&slice_of, ln_no);
    }

    return false;
}
