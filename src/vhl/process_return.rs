use crate::vhl::array;
use crate::vhl::fn_args;
use crate::vhl::outputs;

use crate::vhl::errmsg::errmsg;
use crate::vhl::line_part::LinePart;

fn is_direct_deref(epart: &str) -> bool {
    return epart.contains("@:");
}

fn check_evalpart(ln_no: u64, epart: &str) -> bool {
    let varname: String;

    if array::arg_is_array(epart) {
        varname = match array::get_array_name(ln_no, epart) {
            Some(vname) => vname,
            None => {
                errmsg(
                    ln_no,
                    &format!("Unable to isolate array name from `{}`.", epart),
                );
                return true;
            }
        }
    } else if epart.contains("@:") {
        return false;
    } else {
        match outputs::get_var_state(&epart) {
            Some(_) => {
                varname = epart.to_string();
            }
            None => {
                return false;
            }
        }
    }

    outputs::push_var_bind_event(&varname, ln_no, "use");

    match outputs::get_var_state(&varname) {
        Some(var_state) => {
            if var_state.maybe_def {
                errmsg(
                    ln_no,
                    &format!(
                        "Cannot use value of possibly undefined variable `{}`.",
                        varname
                    ),
                );
                return true;
            } else if !var_state.defined {
                errmsg(
                    ln_no,
                    &format!("Cannot use value of undefined variable `{}`.", varname),
                );
                return true;
            }
        }
        None => {}
    }

    return false;
}

fn get_evalpart_basetype(ln_no: u64, epart: &str) -> Option<String> {
    if array::arg_is_array(epart) {
        match array::get_arraytype_basetype(ln_no, epart) {
            Some(btype) => {
                return Some(btype);
            }
            None => {
                return None;
            }
        }
    } else if epart.contains("@:") {
        match epart.find("@:") {
            Some(stop_ind) => {
                return Some(epart[..stop_ind].to_string());
            }
            None => {
                return None;
            }
        }
    } else {
        match outputs::get_vartype(epart) {
            Some(vtype) => {
                return Some(vtype);
            }
            None => {
                return None;
            }
        }
    }
}

fn get_return_vals(line: &str, ln_no: u64) -> Option<Vec<String>> {
    let mut fn_rets: Vec<String> = Vec::new();

    let mut multi: bool = false;
    let mut first: bool = true;
    let mut next_retval: String = "".to_string();
    let mut capture: String = "retval".to_string();
    let mut skip: bool = true;

    let trimmed = line.trim();

    for c in trimmed.chars() {
        if skip {
            if c == 'n' {
                // start checking after the `n` from `return`.
                skip = false;
            }
            continue;
        }
        // else:
        if first {
            if c == ' ' || c == '\t' {
                continue;
            } else if c == '{' {
                return Some(fn_rets);
            }
            // else
            first = false;
        }

        if capture == "retval" {
            if c == ' ' || c == '\t' {
                if next_retval == "" {
                    // leading whitespace
                    continue;
                } else if multi {
                    errmsg(ln_no, &format!(
                        "RETURN: Multi-return values must be separated by a `,` between each value."));
                    return None;
                } else {
                    fn_rets.push(next_retval.clone());
                    capture = "terminator".to_string();
                    first = true;
                    continue;
                }
            } else if c == ';' {
                if multi {
                    errmsg(
                        ln_no,
                        &format!(
                        "RETURN: Unexpected terminator in multi-value return; must end with `);`."),
                    );
                    return None;
                } else {
                    if next_retval == "" {
                        // this return has no return values
                        capture = "terminated".to_string();
                        break;
                    }
                    // end of a single return type
                    fn_rets.push(next_retval.clone());
                    capture = "terminated".to_string();
                    break;
                }
            } else if c == '(' {
                multi = true;
                if next_retval != "" {
                    errmsg(
                        ln_no,
                        &format!("RETURN: For multi-return values; the `(` must occur first."),
                    );
                    return None;
                }
                continue;
            } else if c == ',' {
                if !multi {
                    errmsg(
                        ln_no,
                        &format!("RETURN: Unexpected comma; multi-return values start with a `(`."),
                    );
                    return None;
                } else if next_retval == "" {
                    errmsg(
                        ln_no,
                        &format!("RETURN: Empty/blank return value type provided."),
                    );
                    return None;
                } else {
                    // this should be a fine return value
                    fn_rets.push(next_retval.clone());
                    next_retval = "".to_string();
                    first = true;
                }
            } else if c == ')' {
                if !multi {
                    errmsg(
                        ln_no,
                        &format!("RETURN: Unexpected `)`; only used for multi-return values."),
                    );
                    return None;
                } else if next_retval == "" {
                    errmsg(
                        ln_no,
                        &format!("RETURN: Empty/blank argument type provided."),
                    );
                    return None;
                } else {
                    // the final type of a multi-return function
                    fn_rets.push(next_retval.clone());
                    capture = "terminator".to_string();
                    first = true;
                    continue;
                }
            } else {
                next_retval.push(c);
            }
        } else if capture == "terminator" {
            if c != ';' {
                errmsg(ln_no, &format!("RETURN: Misisng line terminator."));
                return None;
            }
            capture = "terminated".to_string();
            break;
        }
    }
    if capture != "terminated" {
        errmsg(ln_no, &format!("RETURN: Misisng line terminator."));
        return None;
    }

    return Some(fn_rets);
}

pub fn now(part: LinePart, line: &str) -> bool {
    let ln_no: u64 = part.ln_no;
    let fn_name: String;
    let fn_rets: Vec<String>;

    let trimmed = line.trim();

    fn_name = outputs::get_active_fn();
    if fn_name == "".to_string() {
        errmsg(ln_no, &format!("Return can only be run within a function."));
        return true;
    }

    fn_rets = match get_return_vals(line, ln_no) {
        Some(rets) => rets,
        None => {
            return true;
        }
    };

    let provided_rets_count: u8 = fn_rets.len().try_into().unwrap();

    match outputs::get_required_fn_rets_count(&fn_name) {
        Some(req_rets) => {
            if req_rets != provided_rets_count {
                errmsg(
                    ln_no,
                    &format!(
                        "RETURN: Function `{}` returns {} value(s); got {}.",
                        fn_name, req_rets, provided_rets_count
                    ),
                );
                return true;
            }
        }
        None => {
            errmsg(
                ln_no,
                &format!(
                    "RETURN: Failed to determine return vars for Function `{}`.",
                    fn_name
                ),
            );
            return true;
        }
    }

    for retval in &fn_rets {
        if check_evalpart(ln_no, retval) {
            return true;
        }
    }

    outputs::lines_main_push(&format!("    # {}", trimmed));

    if provided_rets_count == 0 {
        outputs::lines_main_push("    return");
        outputs::lines_main_push("");
    } else {
        // println!("SET RETURN VALUES in FN `{}`", fn_name);
        let mut retvar_pos: usize = 0;
        while retvar_pos < provided_rets_count.into() {
            let ret_type = outputs::get_fn_ret_type_by_pos(&fn_name, retvar_pos).unwrap();

            let req_elem_sz: u8;
            if ret_type.starts_with("~") {
                // this is a slice type
                req_elem_sz = 0;
            } else {
                req_elem_sz = match &ret_type[..] {
                    "u8" | "i8" | "bool" | "char" => 1,
                    "u16" | "i16" | "ptr" => 2,
                    "u24" | "i24" => 3,
                    _ => {
                        errmsg(
                            ln_no,
                            &format!("RETURN: Unsupported vartype `{}` in return.", ret_type),
                        );
                        return true;
                    }
                };
            }

            // get the evaluated return part and its associated type
            let epart: String = fn_rets[retvar_pos].clone();
            let epart_type: Option<String> = get_evalpart_basetype(ln_no, &epart);
            let epart_ptr_str = match is_direct_deref(&epart) {
                true => "ptr".to_string(),
                false => match epart_type {
                    Some(ref epart_str) => {
                        if epart_str.ends_with(":ptr") {
                            "ptr".to_string()
                        } else {
                            "".to_string()
                        }
                    }
                    None => "".to_string(),
                },
            };

            if ret_type.starts_with("~") {
                let origin_var = outputs::get_slice_origin_var(&epart);
                if !outputs::varname_is_fn_arg_in_active_fn(&origin_var) {
                    errmsg(
                        ln_no,
                        &format!("Returned slices cannot be of local variables; `{}` is a slice of `{}`.",
                            epart, origin_var),
                    );
                    return true;
                }
                let old_origin_var = match outputs::get_ret_var_sliceof_by_pos(&fn_name, retvar_pos)
                {
                    Some(ovar) => ovar,
                    None => {
                        errmsg(
                            ln_no,
                            &format!(
                                "Unable to determine slice_of for ret_var #{} `{}`.",
                                retvar_pos, epart
                            ),
                        );
                        return true;
                    }
                };
                if old_origin_var != "" {
                    if old_origin_var != origin_var {
                        errmsg(
                            ln_no,
                            &format!("Returned slice has an ambiguous origin; may be a slice of `{}` or `{}`.",
                                old_origin_var, origin_var),
                        );
                        return true;
                    }
                } else {
                    outputs::set_ret_var_sliceof_by_pos(&fn_name, retvar_pos, &origin_var);
                }

                outputs::lines_main_push(&format!(
                    "    equals__slice16_slice16 ._ret_{} .{}",
                    retvar_pos, epart
                ));

                retvar_pos += 1;
                continue;
            }

            match &ret_type[..] {
                "i8" | "i8:ptr" | "i16" | "i16:ptr" | "i24" | "i24:ptr" => {
                    //--------------------------------------------------------//
                    // Signed value                                           //
                    //--------------------------------------------------------//
                    match epart_type {
                        Some(vtype) => {
                            let resolved_arg: String;
                            if vtype == "i8" || vtype == "i8:ptr" {
                                if vtype == "i8:ptr" {
                                    resolved_arg = format!(".{epart}");
                                } else {
                                    match fn_args::get_i8_value_str(ln_no, &epart, true) {
                                        Some(i8val) => {
                                            resolved_arg = i8val.clone();
                                        }
                                        None => {
                                            errmsg(
                                                ln_no,
                                                &format!(
                                                    "RETURN: Failed to get i8 value of `{}`.",
                                                    epart
                                                ),
                                            );
                                            return true;
                                        }
                                    }
                                }

                                if req_elem_sz == 1 {
                                    outputs::lines_main_push(&format!(
                                        "    equals__i8_i8{} ._ret_{} {}",
                                        epart_ptr_str, retvar_pos, resolved_arg
                                    ));
                                } else if req_elem_sz == 2 {
                                    outputs::lines_main_push(&format!(
                                        "    equals__i16_i8{} ._ret_{} {}",
                                        epart_ptr_str, retvar_pos, resolved_arg
                                    ));
                                } else if req_elem_sz == 3 {
                                    outputs::lines_main_push(&format!(
                                        "    equals__i24_i8{} ._ret_{} {}",
                                        epart_ptr_str, retvar_pos, resolved_arg
                                    ));
                                } else {
                                    errmsg(
                                        ln_no,
                                        &format!(
                                            "RETURN of element size `{}` not currently supported.",
                                            req_elem_sz
                                        ),
                                    );
                                    return true;
                                }
                            } else if vtype == "i16" || vtype == "i16:ptr" {
                                if vtype == "i16:ptr" {
                                    resolved_arg = format!(".{epart}");
                                } else {
                                    match fn_args::get_i16_value_str(ln_no, &epart, true) {
                                        Some(i16val) => {
                                            resolved_arg = i16val.clone();
                                        }
                                        None => {
                                            errmsg(
                                                ln_no,
                                                &format!(
                                                    "RETURN: Failed to get i16 value of `{}`.",
                                                    epart
                                                ),
                                            );
                                            return true;
                                        }
                                    }
                                }

                                if req_elem_sz == 2 {
                                    outputs::lines_main_push(&format!(
                                        "    equals__i16_i16{} ._ret_{} {}",
                                        epart_ptr_str, retvar_pos, resolved_arg
                                    ));
                                } else if req_elem_sz == 3 {
                                    outputs::lines_main_push(&format!(
                                        "    equals__i24_i16{} ._ret_{} {}",
                                        epart_ptr_str, retvar_pos, resolved_arg
                                    ));
                                } else {
                                    errmsg(
                                        ln_no,
                                        &format!(
                                            "RETURN of element size `{}` not currently supported.",
                                            req_elem_sz
                                        ),
                                    );
                                    return true;
                                }
                            } else if vtype == "i24" || vtype == "i24:ptr" {
                                if vtype == "i24:ptr" {
                                    resolved_arg = format!(".{epart}");
                                } else {
                                    match fn_args::get_i24_value_str(ln_no, &epart, true) {
                                        Some(i24val) => {
                                            resolved_arg = i24val.clone();
                                        }
                                        None => {
                                            errmsg(
                                                ln_no,
                                                &format!(
                                                    "RETURN: Failed to get i24 value of `{}`.",
                                                    epart
                                                ),
                                            );
                                            return true;
                                        }
                                    }
                                }

                                if req_elem_sz == 3 {
                                    outputs::lines_main_push(&format!(
                                        "    equals__i24_i24{} ._ret_{} {}",
                                        epart_ptr_str, retvar_pos, resolved_arg
                                    ));
                                } else {
                                    errmsg(
                                        ln_no,
                                        &format!(
                                            "RETURN of element size `{}` not currently supported.",
                                            req_elem_sz
                                        ),
                                    );
                                    return true;
                                }
                            } else {
                                errmsg(
                                    ln_no,
                                    &format!(
                                        "RETURN: Unhandled vartype `{}` for `{}`.",
                                        vtype, &epart
                                    ),
                                );
                                return true;
                            }
                        }
                        None => {
                            if fn_args::is_type_i8(ln_no, &epart, true) {
                                if req_elem_sz == 1 {
                                    outputs::lines_main_push(&format!(
                                        "    equals__i8_i8 ._ret_{} {}",
                                        retvar_pos, epart
                                    ));
                                } else if req_elem_sz == 2 {
                                    outputs::lines_main_push(&format!(
                                        "    equals__i16_i8 ._ret_{} {}",
                                        retvar_pos, epart
                                    ));
                                } else if req_elem_sz == 3 {
                                    outputs::lines_main_push(&format!(
                                        "    equals__i24_i8 ._ret_{} {}",
                                        retvar_pos, epart
                                    ));
                                } else {
                                    errmsg(
                                        ln_no,
                                        &format!(
                                            "RETURN of element size `{}` not currently supported.",
                                            req_elem_sz
                                        ),
                                    );
                                    return true;
                                }
                            } else if fn_args::is_type_i16(ln_no, &epart, true) {
                                if req_elem_sz == 2 {
                                    outputs::lines_main_push(&format!(
                                        "    equals__i16_i16 ._ret_{} {}",
                                        retvar_pos, epart
                                    ));
                                } else if req_elem_sz == 3 {
                                    outputs::lines_main_push(&format!(
                                        "    equals__i24_i16 ._ret_{} {}",
                                        retvar_pos, epart
                                    ));
                                } else {
                                    errmsg(
                                        ln_no,
                                        &format!(
                                            "RETURN of element size `{}` not currently supported.",
                                            req_elem_sz
                                        ),
                                    );
                                    return true;
                                }
                            } else if fn_args::is_type_i24(ln_no, &epart, true) {
                                if req_elem_sz == 3 {
                                    outputs::lines_main_push(&format!(
                                        "    equals__i24_i24 ._ret_{} {}",
                                        retvar_pos, epart
                                    ));
                                } else {
                                    errmsg(
                                        ln_no,
                                        &format!(
                                            "RETURN of element size `{}` not currently supported.",
                                            req_elem_sz
                                        ),
                                    );
                                    return true;
                                }
                            } else {
                                errmsg(
                                    ln_no,
                                    &format!(
                                        "RETURN: Unsupported variable/value `{}` in eval.",
                                        epart
                                    ),
                                );
                                return true;
                            }
                        }
                    }
                }
                "u8" | "u8:ptr" | "u16" | "u16:ptr" | "u24" | "u24:ptr" | "bool" | "bool:ptr"
                | "char" | "char:ptr" => {
                    //--------------------------------------------------------//
                    // Unsigned value                                         //
                    //--------------------------------------------------------//
                    match epart_type {
                        Some(vtype) => {
                            let resolved_arg: String;
                            if vtype == "u8"
                                || vtype == "u8:ptr"
                                || vtype == "char"
                                || vtype == "char:ptr"
                            {
                                if vtype == "u8:ptr" || vtype == "char:ptr" {
                                    resolved_arg = format!(".{epart}");
                                } else {
                                    match fn_args::get_u8_value_str(ln_no, &epart, true) {
                                        Some(u8val) => {
                                            resolved_arg = u8val.clone();
                                        }
                                        None => {
                                            errmsg(
                                                ln_no,
                                                &format!(
                                                    "RETURN: Failed to get u8 value of `{}`.",
                                                    epart
                                                ),
                                            );
                                            return true;
                                        }
                                    }
                                }

                                if req_elem_sz == 1 {
                                    outputs::lines_main_push(&format!(
                                        "    equals__u8_u8{} ._ret_{} {}",
                                        epart_ptr_str, retvar_pos, resolved_arg
                                    ));
                                } else if req_elem_sz == 2 {
                                    outputs::lines_main_push(&format!(
                                        "    equals__u16_u8{} ._ret_{} {}",
                                        epart_ptr_str, retvar_pos, resolved_arg
                                    ));
                                } else if req_elem_sz == 3 {
                                    outputs::lines_main_push(&format!(
                                        "    equals__u24_u8{} ._ret_{} {}",
                                        epart_ptr_str, retvar_pos, resolved_arg
                                    ));
                                } else {
                                    errmsg(
                                        ln_no,
                                        &format!(
                                            "RETURN of element size `{}` not currently supported.",
                                            req_elem_sz
                                        ),
                                    );
                                    return true;
                                }
                            } else if vtype == "u16" || vtype == "u16:ptr" {
                                if vtype == "u16:ptr" {
                                    resolved_arg = format!(".{epart}");
                                } else {
                                    match fn_args::get_u16_value_str(ln_no, &epart, true) {
                                        Some(u16val) => {
                                            resolved_arg = u16val.clone();
                                        }
                                        None => {
                                            errmsg(
                                                ln_no,
                                                &format!(
                                                    "RETURN: Failed to get u16 value of `{}`.",
                                                    epart
                                                ),
                                            );
                                            return true;
                                        }
                                    }
                                }

                                if req_elem_sz == 2 {
                                    outputs::lines_main_push(&format!(
                                        "    equals__u16_u16{} ._ret_{} {}",
                                        epart_ptr_str, retvar_pos, resolved_arg
                                    ));
                                } else if req_elem_sz == 3 {
                                    outputs::lines_main_push(&format!(
                                        "    equals__u24_u16{} ._ret_{} {}",
                                        epart_ptr_str, retvar_pos, resolved_arg
                                    ));
                                } else {
                                    errmsg(
                                        ln_no,
                                        &format!(
                                            "RETURN of element size `{}` not currently supported.",
                                            req_elem_sz
                                        ),
                                    );
                                    return true;
                                }
                            } else if vtype == "u24" || vtype == "u24:ptr" {
                                if vtype == "u24:ptr" {
                                    resolved_arg = format!(".{epart}");
                                } else {
                                    match fn_args::get_u24_value_str(ln_no, &epart, true) {
                                        Some(u24val) => {
                                            resolved_arg = u24val.clone();
                                        }
                                        None => {
                                            errmsg(
                                                ln_no,
                                                &format!(
                                                    "RETURN: Failed to get u24 value of `{}`.",
                                                    epart
                                                ),
                                            );
                                            return true;
                                        }
                                    }
                                }

                                if req_elem_sz == 3 {
                                    outputs::lines_main_push(&format!(
                                        "    equals__u24_u24{} ._ret_{} {}",
                                        epart_ptr_str, retvar_pos, resolved_arg
                                    ));
                                } else {
                                    errmsg(
                                        ln_no,
                                        &format!(
                                            "RETURN of element size `{}` not currently supported.",
                                            req_elem_sz
                                        ),
                                    );
                                    return true;
                                }
                            } else {
                                errmsg(
                                    ln_no,
                                    &format!(
                                        "RETURN: Unhandled vartype `{}` for `{}`.",
                                        vtype, &epart
                                    ),
                                );
                                return true;
                            }
                        }
                        None => {
                            if fn_args::is_type_u8(ln_no, &epart, true) {
                                if req_elem_sz == 1 {
                                    outputs::lines_main_push(&format!(
                                        "    equals__u8_u8 ._ret_{} {}",
                                        retvar_pos, epart
                                    ));
                                } else if req_elem_sz == 2 {
                                    outputs::lines_main_push(&format!(
                                        "    equals__u16_u8 ._ret_{} {}",
                                        retvar_pos, epart
                                    ));
                                } else if req_elem_sz == 3 {
                                    outputs::lines_main_push(&format!(
                                        "    equals__u24_u8 ._ret_{} {}",
                                        retvar_pos, epart
                                    ));
                                } else {
                                    errmsg(
                                        ln_no,
                                        &format!(
                                            "RETURN of element size `{}` not currently supported.",
                                            req_elem_sz
                                        ),
                                    );
                                    return true;
                                }
                            } else if fn_args::is_type_u16(ln_no, &epart, true) {
                                if req_elem_sz == 2 {
                                    outputs::lines_main_push(&format!(
                                        "    equals__u16_u16 ._ret_{} {}",
                                        retvar_pos, epart
                                    ));
                                } else if req_elem_sz == 3 {
                                    outputs::lines_main_push(&format!(
                                        "    equals__u24_u16 ._ret_{} {}",
                                        retvar_pos, epart
                                    ));
                                } else {
                                    errmsg(
                                        ln_no,
                                        &format!(
                                            "RETURN of element size `{}` not currently supported.",
                                            req_elem_sz
                                        ),
                                    );
                                    return true;
                                }
                            } else if fn_args::is_type_u24(ln_no, &epart, true) {
                                if req_elem_sz == 3 {
                                    outputs::lines_main_push(&format!(
                                        "    equals__u24_u24 ._ret_{} {}",
                                        retvar_pos, epart
                                    ));
                                } else {
                                    errmsg(
                                        ln_no,
                                        &format!(
                                            "RETURN of element size `{}` not currently supported.",
                                            req_elem_sz
                                        ),
                                    );
                                    return true;
                                }
                            } else if fn_args::is_type_bool(ln_no, &epart, true) {
                                if req_elem_sz == 1 {
                                    outputs::lines_main_push(&format!(
                                        "    equals__bool_bool ._ret_{} {}",
                                        retvar_pos, epart
                                    ));
                                // } else if req_elem_sz == 2 {
                                //     outputs::lines_main_push(&format!(
                                //         "    equals__u16_bool ._ret_{} {}",
                                //         retvar_pos, epart
                                //     ));
                                // } else if req_elem_sz == 3 {
                                //     outputs::lines_main_push(&format!(
                                //         "    equals__u24_bool ._ret_{} {}",
                                //         retvar_pos, epart
                                //     ));
                                } else {
                                    errmsg(
                                        ln_no,
                                        &format!(
                                            "RETURN of element size `{}` not currently supported.",
                                            req_elem_sz
                                        ),
                                    );
                                    return true;
                                }
                            } else if fn_args::is_type_char(ln_no, &epart, true) {
                                let charval = match fn_args::get_char_value_str(ln_no, &epart, true)
                                {
                                    Some(val) => val,
                                    None => {
                                        errmsg(
                                            ln_no,
                                            &format!(
                                                "RETURN failed to get char value of `{}`.",
                                                epart
                                            ),
                                        );
                                        return true;
                                    }
                                };
                                if req_elem_sz == 1 {
                                    outputs::lines_main_push(&format!(
                                        "    equals__char_char ._ret_{} {}",
                                        retvar_pos, charval
                                    ));
                                // } else if req_elem_sz == 2 {
                                //     outputs::lines_main_push(&format!(
                                //         "    equals__u16_u8 ._ret_{} {}",
                                //         retvar_pos, charval
                                //     ));
                                // } else if req_elem_sz == 3 {
                                //     outputs::lines_main_push(&format!(
                                //         "    equals__u24_u8 ._ret_{} {}",
                                //         retvar_pos, charval
                                //     ));
                                } else {
                                    errmsg(
                                        ln_no,
                                        &format!(
                                            "RETURN of element size `{}` not currently supported.",
                                            req_elem_sz
                                        ),
                                    );
                                    return true;
                                }
                            } else {
                                errmsg(
                                    ln_no,
                                    &format!(
                                        "RETURN: Unsupported variable/value `{}` in eval.",
                                        epart
                                    ),
                                );
                                return true;
                            }
                        }
                    }
                }
                _ => {
                    errmsg(
                        ln_no,
                        &format!("RETURN: Unsupported vartype `{}` in return.", ret_type),
                    );
                    return true;
                }
            }

            retvar_pos += 1;
        }
        outputs::lines_main_push("    return");
        outputs::lines_main_push("");
    }

    return false;
}
