use crate::vhl::check;
use crate::vhl::outputs;

use crate::vhl::errmsg::errmsg;
use crate::vhl::errmsg::VError;
use crate::vhl::fn_args;
use crate::vhl::line_part;
use crate::vhl::line_part::LinePart;

use crate::vhl::process_eval_eq_rpn::get_lhs_vars;

fn get_slice_part(slicedef: &LinePart, desired: &str) -> Result<String, VError> {
    let ln_no: u64 = slicedef.ln_no;
    let mut varname: String = "".to_string();
    let mut start: String = "".to_string();
    let mut stop: String = "".to_string();
    let mut srange: String = "".to_string();
    let mut collect: bool = false;

    for c in slicedef.next.chars() {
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
        _ = errmsg(
            ln_no,
            "Slice descriptions must follow a valid variable name.",
        );
        return Err(VError::Handled);
    }

    for (rngind, rngval) in srange.split("..").enumerate() {
        match rngind {
            0 => start = rngval.to_string(),
            1 => stop = rngval.to_string(),
            _ => {
                _ = errmsg(ln_no, "Only a single set of `..` is allowed in a slice.");
                return Err(VError::Handled);
            }
        }
    }

    match desired {
        "varname" => return Ok(varname),
        "rng_start" => return Ok(start),
        "rng_stop" => return Ok(stop),
        _ => {
            _ = errmsg(ln_no, "Unsupported desired part of slice `{}`, provided.");
            return Err(VError::Handled);
        }
    }
}

fn get_index_value_str(ln_no: u64, index_val: &str) -> Result<Vec<String>, VError> {
    let mut val_and_typ: Vec<String> = vec![];

    if index_val == "" {
        val_and_typ.push("".to_string());
        val_and_typ.push("".to_string());
        return Ok(val_and_typ);
    }

    match outputs::get_vartype(index_val) {
        Some(vtype) => {
            check::variable(ln_no, index_val)?;

            match &vtype[..] {
                "u8" | "u16" | "i8" | "i16" => {}
                _ => {
                    _ = errmsg(
                        ln_no,
                        &format!(
                            "Slice index value `{}` is of an unsupported type `{}`.",
                            index_val, vtype
                        ),
                    );
                    return Err(VError::Handled);
                }
            }

            val_and_typ.push(format!(".{index_val}"));
            val_and_typ.push(vtype);
            return Ok(val_and_typ);
        }
        None => {
            if fn_args::is_type_u8(ln_no, index_val, false) {
                val_and_typ.push(fn_args::get_u8_value_str(ln_no, index_val, false)?);
                val_and_typ.push("u8".to_string());
                return Ok(val_and_typ);
                //
            } else if fn_args::is_type_u16(ln_no, index_val, false) {
                val_and_typ.push(fn_args::get_u16_value_str(ln_no, index_val, false)?);
                val_and_typ.push("u16".to_string());
                return Ok(val_and_typ);
                //
            } else if fn_args::is_type_i8(ln_no, index_val, false) {
                val_and_typ.push(fn_args::get_i8_value_str(ln_no, index_val, false)?);
                val_and_typ.push("i8".to_string());
                return Ok(val_and_typ);
                //
            } else if fn_args::is_type_i16(ln_no, index_val, false) {
                val_and_typ.push(fn_args::get_i16_value_str(ln_no, index_val, false)?);
                val_and_typ.push("i16".to_string());
                return Ok(val_and_typ);
                //
            } else {
                _ = errmsg(
                    ln_no,
                    &format!(
                        "Slice index value `{}`; cannot fit within u16/i16 value range.",
                        index_val
                    ),
                );
                return Err(VError::Handled);
            }
        }
    }
}

pub fn as_slice(part: &LinePart, line: &str) -> Result<(), VError> {
    let mut next: LinePart;
    let ln_no: u64 = part.ln_no;
    let lhsvar_name: String;
    let rng_start_typ: String;
    let rng_stop_typ: String;

    let lhs_vars = match get_lhs_vars(line, ln_no, false) {
        Some(vars) => vars,
        None => {
            return errmsg(ln_no, "Unable to extract LHS variables.");
        }
    };
    let req_rets = lhs_vars.len();
    if req_rets > 1 {
        return errmsg(ln_no, "Slicing returns only a single value; not multiple.");
    }
    lhsvar_name = lhs_vars[0].clone();

    next = part.get_next()?;
    loop {
        let mut is_lhs_var: bool = false;
        for lhsvar in &lhs_vars {
            let next_str = &next.next;
            if next_str.find(lhsvar).is_some() {
                is_lhs_var = true;
                break;
            }
        }
        if is_lhs_var {
            next = next.get_next()?;
            continue;
        }

        match &next.next[..] {
            "=" => {}
            _ => {
                return errmsg(
                    ln_no,
                    &format!("Slicing can only be used with an `=`, not `{}`.", next.next),
                );
            }
        }
        break;
    }

    let trimmed: String = line.trim().to_string();
    outputs::lines_main_push(&format!("    # {}", trimmed));

    let slicedef = next.get_next()?;

    let varname = get_slice_part(&slicedef, "varname")?;
    let mut rng_start = get_slice_part(&slicedef, "rng_start")?;
    let mut rng_stop = get_slice_part(&slicedef, "rng_stop")?;

    check::set_bind_def(&lhsvar_name, ln_no)?;
    // Mark slice as a reference of the other value
    outputs::push_var_bind_event(&lhsvar_name, ln_no, &format!("sliceof {varname}"));
    check::variable(ln_no, &varname)?;

    let val_and_typ = get_index_value_str(part.ln_no, &rng_start)?;
    rng_start = val_and_typ[0].clone();
    rng_start_typ = val_and_typ[1].clone();

    let val_and_typ = get_index_value_str(part.ln_no, &rng_stop)?;
    rng_stop = val_and_typ[0].clone();
    rng_stop_typ = val_and_typ[1].clone();

    let from_i: String = match &rng_start_typ[..] {
        "i8" | "i16" => "i".to_string(),
        _ => "".to_string(),
    };
    let to_i: String = match &rng_stop_typ[..] {
        "i8" | "i16" => "i".to_string(),
        _ => "".to_string(),
    };

    let mut slice_may_fail: bool = true;

    let lhs_res = fn_args::resolve_varname(&lhsvar_name);
    let rhs_res = fn_args::resolve_varname(&varname);

    match (&rng_start[..], &rng_stop[..]) {
        ("", "") => {
            slice_may_fail = false;
            outputs::lines_main_push(&format!("    slice_all {} {}", lhs_res, rhs_res));
        }
        (_, "") => {
            outputs::lines_main_push(&format!(
                "    slice_from{} {} {} {}",
                from_i, lhs_res, rhs_res, rng_start
            ));
        }
        ("", _) => {
            outputs::lines_main_push(&format!(
                "    slice_to{} {} {} {}",
                to_i, lhs_res, rhs_res, rng_stop
            ));
        }
        (_, _) => {
            outputs::lines_main_push(&format!(
                "    slice_x{}y{} {} {} {} {}",
                from_i, to_i, lhs_res, rhs_res, rng_start, rng_stop
            ));
        }
    }

    //------------------------------------------------------------------------//
    // Check for a valid line terminator. `;/?`                               //
    //------------------------------------------------------------------------//
    let ln_term: String = match line_part::get_line_terminator(line) {
        Some(t) => t,
        None => {
            return errmsg(
                part.ln_no,
                &format!("Statements must end with a terminator; generally a `;`."),
            );
        }
    };

    if slice_may_fail {
        //--------------------------------------------------------------------//
        // Slicing may fail; if it does the program will panic.               //
        //--------------------------------------------------------------------//
        if !ln_term.starts_with(";") {
            return errmsg(
                part.ln_no,
                &format!("This statement can't recoverably fail; must use a `;` terminator."),
            );
        }

        // we will need a `._error` var for this type of slice
        outputs::set_can_term_in_active_fn();
        outputs::set_on_fail_terminate(9);
        outputs::handle_terminate_on_fail(true, 9, "Slice Index Out of Bounds");
    } else {
        if !ln_term.starts_with(";") {
            return errmsg(
                part.ln_no,
                &format!("This statement can't fail; must use a `;` terminator."),
            );
        }
    }
    outputs::lines_main_push("");

    return Ok(());
}
