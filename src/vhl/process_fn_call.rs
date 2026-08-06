use crate::vhl::array;
use crate::vhl::check;
use crate::vhl::line_part;
use crate::vhl::outputs;

use crate::vhl::errmsg::errmsg;
use crate::vhl::line_part::LinePart;

fn get_supplied_basetype(ln_no: u64, supplied: &str) -> Option<String> {
    let mut basetype: String = "".to_string();

    if array::arg_is_array(supplied) {
        match array::get_arraytype_basetype(ln_no, supplied) {
            Some(btype) => {
                basetype = btype.clone();
            }
            None => {}
        }
    } else if outputs::varname_is_fn_arg_in_active_fn(supplied) {
        basetype = outputs::get_fn_arg_type_by_name(&outputs::get_active_fn(), supplied)
            .unwrap()
            .clone();
    } else {
        match outputs::get_vartype(supplied) {
            Some(vtype) => {
                basetype = vtype.clone();
            }
            None => {}
        }
    }

    if basetype != "" {
        return Some(basetype);
    }

    if supplied.parse::<u8>().is_ok() {
        return Some("u8".to_string());
    } else if supplied.parse::<u16>().is_ok() {
        return Some("u16".to_string());
    }

    return None;
}

fn check_variable(ln_no: u64, epart: &str) -> bool {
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
            if !var_state.defined {
                if var_state.maybe_def {
                    errmsg(
                        ln_no,
                        &format!(
                            "Cannot use value of possibly undefined variable `{}`.",
                            varname
                        ),
                    );
                    return true;
                } else {
                    errmsg(
                        ln_no,
                        &format!("Cannot use value of undefined variable `{}`.", varname),
                    );
                    return true;
                }
            }
        }
        None => {}
    }

    return false;
}

fn resolve_supplied_arg(ln_no: u64, supplied: &str, no_deref: bool) -> Option<String> {
    let resolved_arg: String;

    if no_deref {
        if array::arg_is_array(&supplied) {
            resolved_arg = format!(".{}", supplied);
        } else if outputs::varname_is_fn_arg_in_active_fn(supplied) {
            resolved_arg = format!(".{}", outputs::get_fn_arg_varname_in_active_fn(supplied));
        } else if outputs::get_vartype(supplied).is_some() {
            if check_variable(ln_no, &supplied) {
                return None;
            }
            resolved_arg = format!(".{}", supplied);
        } else {
            resolved_arg = supplied.to_string();
        }
    } else {
        if array::arg_is_array(&supplied) {
            if check_variable(ln_no, &supplied) {
                return None;
            }
            match array::get_value(ln_no, &supplied) {
                Some(temp_var) => {
                    resolved_arg = format!(".{}", temp_var);
                }
                None => return None,
            }
        } else if outputs::varname_is_fn_arg_in_active_fn(supplied) {
            resolved_arg = format!(".{}", outputs::get_fn_arg_varname_in_active_fn(supplied));
        } else if outputs::get_vartype(supplied).is_some() {
            if check_variable(ln_no, &supplied) {
                return None;
            }
            resolved_arg = format!(".{}", supplied);
        } else {
            resolved_arg = supplied.to_string();
        }
    }

    return Some(resolved_arg);
}

fn fn_has_single_bool_return(fn_name: &str) -> bool {
    let req_rets: usize = 1;
    match outputs::get_required_fn_rets_count(&fn_name) {
        Some(provided_rets_count) => {
            if req_rets != provided_rets_count.into() {
                return false;
            }
        }
        None => return false,
    }

    match outputs::get_fn_ret_type_by_pos(&fn_name, 0) {
        Some(rtype) => {
            if rtype == "bool" {
                return true;
            }
        }
        None => {}
    }
    return false;
}

pub fn is_simple_fn_call(part: &LinePart) -> bool {
    let mut first_part: String = "".to_string();
    let mut first_char: bool = false;
    let mut expect_paren: bool = false;

    for c in part.next.chars() {
        if first_char {
            if !c.is_ascii_alphabetic() {
                return false;
            }
            first_part.push(c);
            first_char = false;
            continue;
        } else if expect_paren {
            if c != ')' {
                return false;
            }
            // else
            return true;
        }

        // else
        if c.is_ascii_alphabetic() || c.is_ascii_digit() || c == '_' {
            first_part.push(c);
            continue;
        }
        // else
        if c == '(' {
            first_part.push(c);
            expect_paren = true;
            continue;
        } else {
            return false;
        }
    }
    return false;
}

pub fn is_fn_call_with_args(part: &LinePart) -> bool {
    let mut first_part: String = "".to_string();
    let mut first_arg: String = "".to_string();
    let mut first_char: bool = true;
    let mut expect_args: bool = false;

    for c in part.next.chars() {
        if first_char {
            if !c.is_ascii_alphabetic() {
                return false;
            }
            first_part.push(c);
            first_char = false;
            continue;
        } else if expect_args {
            if c == ')' {
                if first_arg.len() == 0 {
                    return false;
                }
                return true;
            }
            // else
            first_arg.push(c);
            continue;
        }

        // else
        if c.is_ascii_alphabetic() || c.is_ascii_digit() || c == '_' {
            first_part.push(c);
            continue;
        }
        // else
        if c == '(' {
            first_part.push(c);
            expect_args = true;
            continue;
        } else {
            return false;
        }
    }

    if first_arg.len() != 0 {
        return true;
    }
    return false;
}

pub fn as_simple_fn_call(
    part: &LinePart,
    line: &str,
    trailing_newline: bool,
    as_cond: bool,
) -> bool {
    let mut fn_call_name: String = "".to_string();
    let mut first_char: bool = false;
    let mut ln_term: String = "".to_string();

    for c in part.next.chars() {
        if first_char {
            if !c.is_ascii_alphabetic() {
                errmsg(
                    part.ln_no,
                    &format!("FN_CALL: fn_names must start with alpha char; got `{}`.", c),
                );
                return true;
            }
            fn_call_name.push(c);
            first_char = false;
            continue;
        }

        // else
        if c.is_ascii_alphabetic() || c.is_ascii_digit() || c == '_' {
            fn_call_name.push(c);
            continue;
        }
        // else
        if c == '(' {
            // end of function name
            break;
        } else {
            errmsg(
                part.ln_no,
                &format!("FN_CALL: Unexpected char `{}` in fn_name.", c),
            );
            return true;
        }
    }

    if !outputs::fn_is_defined(&fn_call_name) {
        errmsg(
            part.ln_no,
            &format!("FN_CALL: Function `{}` is undefined.", fn_call_name),
        );
        return true;
    }

    let active_fn: String = outputs::get_active_fn();
    if active_fn == fn_call_name {
        errmsg(
            part.ln_no,
            &format!("FN_CALL: Recursive function calls not allowed."),
        );
        return true;
    }
    match outputs::get_required_fn_arg_count(&fn_call_name) {
        Some(req_args) => {
            if req_args != 0 {
                errmsg(
                    part.ln_no,
                    &format!(
                        "FN_CALL: Function `{}` requires {} args; got 0.",
                        fn_call_name, req_args
                    ),
                );
                return true;
            }
        }
        None => {
            errmsg(
                part.ln_no,
                &format!(
                    "FN_CALL: Failed to determine required args for Function `{}`.",
                    fn_call_name
                ),
            );
            return true;
        }
    }

    // Check if this function is one that can fail
    let fn_call_may_fail = match outputs::get_fn_may_fail(&fn_call_name) {
        Some(may_fail) => may_fail,
        None => {
            errmsg(
                part.ln_no,
                &format!(
                    "Unable to determine `may-fail` status of fn `{}`.",
                    fn_call_name
                ),
            );
            return true;
        }
    };

    if as_cond {
        if fn_call_may_fail {
            errmsg(
                part.ln_no,
                &format!(
                    "Cannot use `may-fail` fn `{}` within a condition.",
                    fn_call_name
                ),
            );
        }
        if !fn_has_single_bool_return(&fn_call_name) {
            errmsg(
                part.ln_no,
                "Only functions which return a single bool can be used within a condition.",
            );
        }
    } else {
        // Check for a valid line terminator. `;/?`
        ln_term = match line_part::get_line_terminator(line) {
            Some(t) => t,
            None => {
                errmsg(
                    part.ln_no,
                    &format!("Statements must end with a terminator; generally a `;`."),
                );
                return true;
            }
        };
        if fn_call_may_fail {
            if !ln_term.starts_with("?") {
                errmsg(
                    part.ln_no,
                    &format!("This statement may-fail; must use a `?-type` terminator."),
                );
                return true;
            }
            match &ln_term[..] {
                "?" => {}
                "?^" => {
                    if active_fn == "main" {
                        errmsg(
                            part.ln_no,
                            &format!(
                                "Throw-error terminator `?^` not allowed within main function."
                            ),
                        );
                        return true;
                    }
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
                    errmsg(
                        part.ln_no,
                        &format!("Unhandled may-fail terminator `{}`.", ln_term),
                    );
                    return true;
                }
            }
        } else {
            if !ln_term.starts_with(";") {
                errmsg(
                    part.ln_no,
                    &format!("This statement can't fail; must use a `;` terminator."),
                );
                return true;
            }
        }
    }

    // Check if this function is one that can terminate the program
    let fn_call_may_term = match outputs::get_fn_may_term(&fn_call_name) {
        Some(may_term) => may_term,
        None => {
            errmsg(
                part.ln_no,
                &format!(
                    "Unable to determine `may-terminate` status of fn `{}`.",
                    fn_call_name
                ),
            );
            return true;
        }
    };

    // otherwise we should be good to go.
    outputs::lines_main_push(&format!("    call {}", fn_call_name));
    if fn_call_may_fail {
        outputs::set_error_in_active_fn();
        outputs::lines_main_push(&format!(
            "    equals__bool_bool ._error .{fn_call_name}._error"
        ));
        // println!("fn `{}`, may-fail; ln_term = `{}`", fn_call_name, ln_term);
        if ln_term == "?^" {
            if active_fn != "main" {
                // Make sure that calling function is marked as `may-fail`
                let fn_may_fail = match outputs::get_fn_may_fail(&active_fn) {
                    Some(mf) => mf,
                    None => {
                        errmsg(
                            part.ln_no,
                            &format!("Unable to determine if function `may-fail`."),
                        );
                        return true;
                    }
                };

                let fn_def_ln_no = match outputs::get_fn_def_ln_no(&active_fn) {
                    Some(mf) => mf,
                    None => {
                        errmsg(
                            part.ln_no,
                            &format!("Unable to determine def line of function `{}`.", active_fn),
                        );
                        return true;
                    }
                };

                if !fn_may_fail {
                    errmsg(
                        fn_def_ln_no,
                        &format!(
                            "Function `{}` may fail; define using `fn?` instead of `fn`.",
                            active_fn
                        ),
                    );
                    return true;
                }
            }

            // mark the function as one that can fail
            outputs::set_can_fail_in_active_fn();
            //
            outputs::lines_main_push("    if ._error");
            outputs::lines_main_push("        return");
            outputs::lines_main_push("    endif");
        } else if ln_term.starts_with("?!") {
            // mark the function as one that can terminate the program
            outputs::set_can_term_in_active_fn();
        }
    } else if fn_call_may_term {
        outputs::set_error_in_active_fn();
        outputs::lines_main_push(&format!(
            "    equals__bool_bool ._error .{fn_call_name}._error"
        ));

        // mark the function as one that can terminate the program
        outputs::set_can_term_in_active_fn();
        outputs::lines_main_push("    # fn call can terminate");
        //
        outputs::lines_main_push("    if ._error");
        outputs::lines_main_push("        return");
        outputs::lines_main_push("    endif");
    }
    if trailing_newline {
        outputs::lines_main_push("");
    }

    return false;
}

pub fn as_fn_call_with_args(
    line: &str,
    ln_no: u64,
    skip_lhs: bool,
    trailing_newline: bool,
    as_cond: bool,
) -> Option<Vec<String>> {
    let mut fn_call_name: String = "".to_string();
    let mut next_arg: String = "".to_string();
    let mut first_char: bool = false;
    let mut expect_arg: bool = false;
    let trimmed: String;
    let mut fn_args: Vec<String> = Vec::new();
    let mut ln_term: String = "".to_string();

    if skip_lhs {
        // if this is a case like `x = fn_return()`; skip over the lhs & `=`.
        let ltrim = line.trim();
        if ltrim.starts_with("}") || ltrim.starts_with("if") {
            match line.find("if") {
                Some(index) => {
                    let start = index + 2;
                    let rhs = (line[start..]).to_string();
                    trimmed = rhs.trim().to_string();
                }
                None => {
                    println!("Skipping!!!");
                    return None;
                }
            }
        } else if ltrim.starts_with("while") {
            match line.find("while") {
                Some(index) => {
                    let start = index + 5;
                    let rhs = (line[start..]).to_string();
                    trimmed = rhs.trim().to_string();
                }
                None => {
                    println!("Skipping!!!");
                    return None;
                }
            }
        } else {
            match line.find("=") {
                Some(index) => {
                    let start = index + 1;
                    let rhs = (line[start..]).to_string();
                    trimmed = rhs.trim().to_string();
                }
                None => {
                    println!("Skipping!!!");
                    return None;
                }
            }
        }
    } else {
        trimmed = line.trim().to_string();
    }

    for c in trimmed.chars() {
        if first_char {
            if !c.is_ascii_alphabetic() {
                errmsg(
                    ln_no,
                    &format!("FN_CALL: fn_names must start with alpha char; got `{}`.", c),
                );
                return None;
            }
            fn_call_name.push(c);
            first_char = false;
            continue;
        } else if expect_arg {
            if c == ',' {
                let trimmed_arg = next_arg.trim();
                if trimmed_arg.len() == 0 {
                    errmsg(ln_no, &format!("FN_CALL: Expected argument, got `,`."));
                    return None;
                }
                // else:
                fn_args.push(trimmed_arg.to_string());
                next_arg = "".to_string();
                continue;
            } else if c == ')' {
                let trimmed_arg = next_arg.trim();
                if trimmed_arg.len() == 0 {
                    errmsg(ln_no, &format!("FN_CALL: Expected argument, got `)`."));
                    return None;
                }
                // else:
                fn_args.push(trimmed_arg.to_string());
                break;
            }
            // else:
            next_arg.push(c);
            continue;
        }

        // else
        if c.is_ascii_alphabetic() || c.is_ascii_digit() || c == '_' {
            fn_call_name.push(c);
            continue;
        }
        // else
        if c == '(' {
            // end of function name
            expect_arg = true;
            continue;
        } else {
            errmsg(
                ln_no,
                &format!("FN_CALL: Unexpected char `{}` in fn_name.", c),
            );
            return None;
        }
    }

    if !outputs::fn_is_defined(&fn_call_name) {
        errmsg(
            ln_no,
            &format!("FN_CALL: Function `{}` is undefined.", fn_call_name),
        );
        return None;
    }

    let active_fn: String = outputs::get_active_fn();
    if active_fn == fn_call_name {
        errmsg(
            ln_no,
            &format!("FN_CALL: Recursive function calls not allowed."),
        );
        return None;
    }

    let provided_arg_count: u8 = fn_args.len().try_into().unwrap();

    match outputs::get_required_fn_arg_count(&fn_call_name) {
        Some(req_args) => {
            if req_args != provided_arg_count {
                errmsg(
                    ln_no,
                    &format!(
                        "FN_CALL: Function `{}` requires {} args; got {}.",
                        fn_call_name, req_args, provided_arg_count
                    ),
                );
                return None;
            }
        }
        None => {
            errmsg(
                ln_no,
                &format!(
                    "FN_CALL: Failed to determine required args for Function `{}`.",
                    fn_call_name
                ),
            );
            return None;
        }
    }

    // Check if this function is one that can fail
    let fn_call_may_fail = match outputs::get_fn_may_fail(&fn_call_name) {
        Some(may_fail) => may_fail,
        None => {
            errmsg(
                ln_no,
                &format!(
                    "Unable to determine `may-fail` status of fn `{}`.",
                    fn_call_name
                ),
            );
            return None;
        }
    };

    if as_cond {
        if fn_call_may_fail {
            errmsg(
                ln_no,
                &format!(
                    "Cannot use `may-fail` fn `{}` within a condition.",
                    fn_call_name
                ),
            );
        }
        if !fn_has_single_bool_return(&fn_call_name) {
            errmsg(
                ln_no,
                "Only functions which return a single bool can be used within a condition.",
            );
        }
    } else {
        // Check for a valid line terminator. `;/?`
        ln_term = match line_part::get_line_terminator(line) {
            Some(t) => t,
            None => {
                errmsg(
                    ln_no,
                    &format!("Statements must end with a terminator; generally a `;`."),
                );
                return None;
            }
        };
        if fn_call_may_fail {
            if !ln_term.starts_with("?") {
                errmsg(
                    ln_no,
                    &format!("This statement may-fail; must use a `?-type` terminator."),
                );
                return None;
            }
            match &ln_term[..] {
                "?" => {}
                "?^" => {
                    if active_fn == "main" {
                        errmsg(
                            ln_no,
                            &format!(
                                "Throw-error terminator `?^` not allowed within main function."
                            ),
                        );
                        return None;
                    }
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
                    errmsg(
                        ln_no,
                        &format!("Unhandled may-fail terminator `{}`.", ln_term),
                    );
                    return None;
                }
            }
        } else {
            if !ln_term.starts_with(";") {
                errmsg(
                    ln_no,
                    &format!("This statement can't fail; must use a `;` terminator."),
                );
                return None;
            }
        }
    }

    // Check if this function is one that can terminate the program
    let fn_call_may_term = match outputs::get_fn_may_term(&fn_call_name) {
        Some(may_term) => may_term,
        None => {
            errmsg(
                ln_no,
                &format!(
                    "Unable to determine `may-terminate` status of fn `{}`.",
                    fn_call_name
                ),
            );
            return None;
        }
    };

    let mut arg_ctr: usize = 0;
    for arg in &fn_args {
        let mut supplied_arr_type: String = "".to_string();
        let supplied_type: String;

        if array::arg_is_array(arg) {
            supplied_arr_type = match get_supplied_basetype(ln_no, arg) {
                Some(btype) => {
                    format!("[]{btype}")
                }
                None => {
                    errmsg(
                        ln_no,
                        &format!("FN_CALL: Unable to determine type for `{}`.", arg),
                    );
                    return None;
                }
            };

            supplied_type = match array::get_array_index_size(ln_no, arg) {
                Some(sz) => {
                    if sz == "u8" {
                        "arr8".to_string()
                    } else if sz == "u16" {
                        "arr16".to_string()
                    } else {
                        errmsg(
                            ln_no,
                            &format!("Unsupported array size of `{}` for arg `{}`.", sz, arg),
                        );
                        return None;
                    }
                }
                None => {
                    errmsg(
                        ln_no,
                        &format!("Unable to determine array size of arg `{}`.", arg),
                    );
                    return None;
                }
            }
        } else {
            supplied_type = match get_supplied_basetype(ln_no, arg) {
                Some(btype) => {
                    if btype.starts_with("str,8") {
                        "str".to_string()
                    } else if btype.starts_with("str,16") {
                        "str".to_string()
                    } else if btype == "slice,str" {
                        "str".to_string()
                    } else {
                        btype
                    }
                }
                None => {
                    errmsg(
                        ln_no,
                        &format!("FN_CALL: Unable to determine type for `{}`.", arg),
                    );
                    return None;
                }
            };
        }
        let supplied_is_mut = match outputs::get_var_is_mut(arg) {
            Some(is_mut) => is_mut,
            None => false,
        };

        let fn_argname: String =
            outputs::get_fn_arg_varname_by_pos(&fn_call_name, arg_ctr).unwrap();
        let mut next_argtype: String =
            outputs::get_fn_arg_type_by_pos(&fn_call_name, arg_ctr).unwrap();
        let next_mutable: bool =
            outputs::get_fn_arg_mutable_by_pos(&fn_call_name, arg_ctr).unwrap();

        if next_mutable {
            if !supplied_is_mut {
                errmsg(
                    ln_no,
                    &format!(
                    "Arg #{} of fn `{}` requires a mutable variable; but an immutable was provided.",
                    arg_ctr, fn_call_name),
                );
                return None;
            }
            if check::indexable_elems_are_mut(&arg, ln_no) {
                return None;
            }
        }

        let resolved_arg: String;
        if next_argtype.starts_with("[]") {
            if next_argtype != supplied_arr_type {
                errmsg(
                    ln_no,
                    &format!(
                        "Arg #{} of fn `{}` expected type `{}`; got `{}`.",
                        arg_ctr, fn_call_name, next_argtype, supplied_arr_type
                    ),
                );
                return None;
            }

            next_argtype = "ptr".to_string();
            resolved_arg = resolve_supplied_arg(ln_no, arg, true).unwrap();
        } else {
            resolved_arg = resolve_supplied_arg(ln_no, arg, false).unwrap();
        }
        outputs::push_var_bind_event(arg, ln_no, "use");
        if next_mutable {
            outputs::push_var_bind_event(arg, ln_no, "def");
        }

        outputs::lines_main_push(&format!(
            "    equals__{}_{} .{}.{} {}",
            next_argtype, supplied_type, fn_call_name, fn_argname, resolved_arg
        ));
        arg_ctr += 1;
    }

    // otherwise we should be good to go.
    outputs::lines_main_push(&format!("    call {}", fn_call_name));
    if fn_call_may_fail {
        outputs::set_error_in_active_fn();
        outputs::lines_main_push(&format!(
            "    equals__bool_bool ._error .{fn_call_name}._error"
        ));
        // println!("fn `{}`, may-fail; ln_term = `{}`", fn_call_name, ln_term);
        if ln_term == "?^" {
            if active_fn != "main" {
                // Make sure that calling function is marked as `may-fail`
                let fn_may_fail = match outputs::get_fn_may_fail(&active_fn) {
                    Some(mf) => mf,
                    None => {
                        errmsg(
                            ln_no,
                            &format!("Unable to determine if function `may-fail`."),
                        );
                        return None;
                    }
                };

                let fn_def_ln_no = match outputs::get_fn_def_ln_no(&active_fn) {
                    Some(mf) => mf,
                    None => {
                        errmsg(
                            ln_no,
                            &format!("Unable to determine def line of function `{}`.", active_fn),
                        );
                        return None;
                    }
                };

                if !fn_may_fail {
                    errmsg(
                        fn_def_ln_no,
                        &format!(
                            "Function `{}` may fail; define using `fn?` instead of `fn`.",
                            active_fn
                        ),
                    );
                    return None;
                }
            }

            // mark the function as one that can fail
            outputs::set_can_fail_in_active_fn();
            //
            outputs::lines_main_push("    if ._error");
            outputs::lines_main_push("        return");
            outputs::lines_main_push("    endif");
        } else if ln_term.starts_with("?!") {
            // mark the function as one that can terminate the program
            outputs::set_can_term_in_active_fn();
        }
    } else if fn_call_may_term {
        outputs::set_error_in_active_fn();
        outputs::lines_main_push(&format!(
            "    equals__bool_bool ._error .{fn_call_name}._error"
        ));

        // mark the function as one that can terminate the program
        outputs::set_can_term_in_active_fn();
        outputs::lines_main_push("    # fn call can terminate");
        //
        outputs::lines_main_push("    if ._error");
        outputs::lines_main_push("        return");
        outputs::lines_main_push("    endif");
    }
    if trailing_newline {
        outputs::lines_main_push("");
    }

    return Some(fn_args);
}

pub fn now(part: LinePart, line: &str) -> bool {
    outputs::lines_main_push(&format!("    # {}", line.trim()));

    if is_simple_fn_call(&part) {
        return as_simple_fn_call(&part, line, true, false);
    } else if is_fn_call_with_args(&part) {
        if as_fn_call_with_args(line, part.ln_no, false, true, false).is_some() {
            return false;
        } else {
            return true;
        }
    } else {
        errmsg(
            part.ln_no,
            &format!("FN_CALL: Unsupported type of function call."),
        );
        return true;
    }
}
