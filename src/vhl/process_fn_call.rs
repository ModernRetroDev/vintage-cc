use crate::vhl::array;
use crate::vhl::check;
use crate::vhl::evalpart;
use crate::vhl::fn_args;
use crate::vhl::outputs;

use crate::vhl::errmsg::errmsg;
use crate::vhl::errmsg::VError;
use crate::vhl::line_part::LinePart;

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
    skip_lhs: bool,
    trailing_newline: bool,
    as_cond: bool,
) -> Result<(), VError> {
    let mut fn_call_name: String = "".to_string();
    let ln_no: u64;
    let trimmed: String;
    let mut ln_term: String = "".to_string();
    let mut post_call: String = "".to_string();
    let mut read_mode: String = "FirstChar".to_string();

    ln_no = part.ln_no;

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
                    return Err(VError::Skipping);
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
                    return Err(VError::Skipping);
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
                    return Err(VError::Skipping);
                }
            }
        }
    } else {
        trimmed = line.trim().to_string();
    }

    for c in trimmed.chars() {
        match &read_mode[..] {
            "FirstChar" => {
                if !c.is_ascii_alphabetic() {
                    _ = errmsg(
                        ln_no,
                        &format!("FN_CALL: fn_names must start with alpha char; got `{}`.", c),
                    );
                    return Err(VError::Handled);
                }
                fn_call_name.push(c);
                read_mode = "FnName".to_string();
                continue;
            }
            "FnName" => {
                // else
                if c.is_ascii_alphabetic() || c.is_ascii_digit() || c == '_' {
                    fn_call_name.push(c);
                    continue;
                }
                // else
                if c == '(' {
                    // end of function name
                    read_mode = "ExpectArg".to_string();
                    continue;
                } else {
                    _ = errmsg(
                        ln_no,
                        &format!("FN_CALL: Unexpected char `{}` in fn_name.", c),
                    );
                    return Err(VError::Handled);
                }
            }
            "ExpectArg" => {
                if c == ')' {
                    read_mode = "PostCall".to_string();
                }
                // else:
                continue;
            }
            "PostCall" => {
                post_call.push(c);
            }
            _ => unreachable!(),
        }
    }
    post_call = post_call.trim().to_string();

    if as_cond {
        if post_call.starts_with("! ") {
            let post_call_rem = post_call[2..].trim();
            if post_call_rem != "{" {
                _ = errmsg(
                    ln_no,
                    &format!("Expected a trailing `{{`; got `{}`.", post_call_rem),
                );
                return Err(VError::Handled);
            }
        } else if post_call.trim() != "{" {
            _ = errmsg(
                ln_no,
                &format!("Expected either `!` or `{{`; got `{}`.", post_call),
            );
            return Err(VError::Handled);
        }
    } else {
        match post_call.trim().chars().nth(0) {
            Some(c) => match c {
                ';' | '?' => {}
                _ => {
                    _ = errmsg(
                        ln_no,
                        &format!("Expected either `;` or `?`; got `{}`.", post_call),
                    );
                    return Err(VError::Handled);
                }
            },
            _ => unreachable!(),
        }
    }

    if !outputs::fn_is_defined(&fn_call_name) {
        _ = errmsg(
            ln_no,
            &format!("FN_CALL: Function `{}` is undefined.", fn_call_name),
        );
        return Err(VError::Handled);
    }

    let active_fn: String = outputs::get_active_fn();
    if active_fn == fn_call_name {
        _ = errmsg(
            ln_no,
            &format!("FN_CALL: Recursive function calls not allowed."),
        );
        return Err(VError::Handled);
    }
    match outputs::get_required_fn_arg_count(&fn_call_name) {
        Some(req_args) => {
            if req_args != 0 {
                _ = errmsg(
                    ln_no,
                    &format!(
                        "FN_CALL: Function `{}` requires {} args; got 0.",
                        fn_call_name, req_args
                    ),
                );
                return Err(VError::Handled);
            }
        }
        None => {
            _ = errmsg(
                ln_no,
                &format!(
                    "FN_CALL: Failed to determine required args for Function `{}`.",
                    fn_call_name
                ),
            );
            return Err(VError::Handled);
        }
    }

    // Check if this function is one that can fail
    let fn_call_may_fail = match outputs::get_fn_may_fail(&fn_call_name) {
        Some(may_fail) => may_fail,
        None => {
            _ = errmsg(
                ln_no,
                &format!(
                    "Unable to determine `may-fail` status of fn `{}`.",
                    fn_call_name
                ),
            );
            return Err(VError::Handled);
        }
    };

    if as_cond {
        if fn_call_may_fail {
            _ = errmsg(
                ln_no,
                &format!(
                    "Cannot use `may-fail` fn `{}` within a condition.",
                    fn_call_name
                ),
            );
            return Err(VError::Handled);
        }
        if !fn_has_single_bool_return(&fn_call_name) {
            _ = errmsg(
                ln_no,
                "Only functions which return a single bool can be used within a condition.",
            );
            return Err(VError::Handled);
        }
    } else {
        // Check for a valid line terminator. `;/?`
        ln_term = check::line_termination(fn_call_may_fail, line, ln_no)?;
    }

    // Check if this function is one that can terminate the program
    let fn_call_may_term = match outputs::get_fn_may_term(&fn_call_name) {
        Some(may_term) => may_term,
        None => {
            _ = errmsg(
                ln_no,
                &format!(
                    "Unable to determine `may-terminate` status of fn `{}`.",
                    fn_call_name
                ),
            );
            return Err(VError::Handled);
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
                        _ = errmsg(
                            ln_no,
                            &format!("Unable to determine if function `may-fail`."),
                        );
                        return Err(VError::Handled);
                    }
                };

                let fn_def_ln_no = match outputs::get_fn_def_ln_no(&active_fn) {
                    Some(mf) => mf,
                    None => {
                        _ = errmsg(
                            ln_no,
                            &format!("Unable to determine def line of function `{}`.", active_fn),
                        );
                        return Err(VError::Handled);
                    }
                };

                if !fn_may_fail {
                    _ = errmsg(
                        fn_def_ln_no,
                        &format!(
                            "Function `{}` may fail; define using `fn?` instead of `fn`.",
                            active_fn
                        ),
                    );
                    return Err(VError::Handled);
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
        // mark the function as one that can terminate the program
        outputs::set_can_term_in_active_fn();
        outputs::lines_main_push(&format!(
            "    equals__bool_bool ._terminate .{fn_call_name}._terminate"
        ));
        outputs::handle_traceback_on_fail();
    }
    if trailing_newline {
        outputs::lines_main_push("");
    }

    return Ok(());
}

pub fn as_fn_call_with_args(
    line: &str,
    ln_no: u64,
    skip_lhs: bool,
    trailing_newline: bool,
    as_cond: bool,
) -> Result<Vec<String>, VError> {
    let mut fn_call_name: String = "".to_string();
    let mut next_arg: String = "".to_string();
    let mut post_call: String = "".to_string();
    let mut read_mode: String = "FirstChar".to_string();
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
                    return Err(VError::Skipping);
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
                    return Err(VError::Skipping);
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
                    return Err(VError::Skipping);
                }
            }
        }
    } else {
        trimmed = line.trim().to_string();
    }

    for c in trimmed.chars() {
        match &read_mode[..] {
            "FirstChar" => {
                if !c.is_ascii_alphabetic() {
                    _ = errmsg(
                        ln_no,
                        &format!("FN_CALL: fn_names must start with alpha char; got `{}`.", c),
                    );
                    return Err(VError::Handled);
                }
                fn_call_name.push(c);
                read_mode = "FnName".to_string();
                continue;
            }
            "FnName" => {
                // else
                if c.is_ascii_alphabetic() || c.is_ascii_digit() || c == '_' {
                    fn_call_name.push(c);
                    continue;
                }
                // else
                if c == '(' {
                    // end of function name
                    read_mode = "ExpectArg".to_string();
                    continue;
                } else {
                    _ = errmsg(
                        ln_no,
                        &format!("FN_CALL: Unexpected char `{}` in fn_name.", c),
                    );
                    return Err(VError::Handled);
                }
            }
            "ExpectArg" => {
                if c == ',' {
                    let trimmed_arg = next_arg.trim();
                    if trimmed_arg.len() == 0 {
                        _ = errmsg(ln_no, &format!("FN_CALL: Expected argument, got `,`."));
                        return Err(VError::Handled);
                    }
                    // else:
                    fn_args.push(trimmed_arg.to_string());
                    next_arg = "".to_string();
                    continue;
                } else if c == ')' {
                    let trimmed_arg = next_arg.trim();
                    if trimmed_arg.len() == 0 {
                        _ = errmsg(ln_no, &format!("FN_CALL: Expected argument, got `)`."));
                        return Err(VError::Handled);
                    }
                    // else:
                    fn_args.push(trimmed_arg.to_string());
                    read_mode = "PostCall".to_string();
                    continue;
                }
                // else:
                next_arg.push(c);
                continue;
            }
            "PostCall" => {
                post_call.push(c);
            }
            _ => unreachable!(),
        }
    }
    post_call = post_call.trim().to_string();

    if as_cond {
        if post_call.starts_with("! ") {
            let post_call_rem = post_call[2..].trim();
            if post_call_rem != "{" {
                _ = errmsg(
                    ln_no,
                    &format!("Expected a trailing `{{`; got `{}`.", post_call_rem),
                );
                return Err(VError::Handled);
            }
        } else if post_call.trim() != "{" {
            _ = errmsg(
                ln_no,
                &format!("Expected either `!` or `{{`; got `{}`.", post_call),
            );
            return Err(VError::Handled);
        }
    } else {
        match post_call.trim().chars().nth(0) {
            Some(c) => match c {
                ';' | '?' => {}
                _ => {
                    _ = errmsg(
                        ln_no,
                        &format!("Expected either `;` or `?`; got `{}`.", post_call),
                    );
                    return Err(VError::Handled);
                }
            },
            _ => unreachable!(),
        }
    }

    if !outputs::fn_is_defined(&fn_call_name) {
        _ = errmsg(
            ln_no,
            &format!("FN_CALL: Function `{}` is undefined.", fn_call_name),
        );
        return Err(VError::Handled);
    }

    let active_fn: String = outputs::get_active_fn();
    if active_fn == fn_call_name {
        _ = errmsg(
            ln_no,
            &format!("FN_CALL: Recursive function calls not allowed."),
        );
        return Err(VError::Handled);
    }

    let provided_arg_count: u8 = fn_args.len().try_into().unwrap();

    match outputs::get_required_fn_arg_count(&fn_call_name) {
        Some(req_args) => {
            if req_args != provided_arg_count {
                _ = errmsg(
                    ln_no,
                    &format!(
                        "FN_CALL: Function `{}` requires {} args; got {}.",
                        fn_call_name, req_args, provided_arg_count
                    ),
                );
                return Err(VError::Handled);
            }
        }
        None => {
            _ = errmsg(
                ln_no,
                &format!(
                    "FN_CALL: Failed to determine required args for Function `{}`.",
                    fn_call_name
                ),
            );
            return Err(VError::Handled);
        }
    }

    // Check if this function is one that can fail
    let fn_call_may_fail = match outputs::get_fn_may_fail(&fn_call_name) {
        Some(may_fail) => may_fail,
        None => {
            _ = errmsg(
                ln_no,
                &format!(
                    "Unable to determine `may-fail` status of fn `{}`.",
                    fn_call_name
                ),
            );
            return Err(VError::Handled);
        }
    };

    if as_cond {
        if fn_call_may_fail {
            _ = errmsg(
                ln_no,
                &format!(
                    "Cannot use `may-fail` fn `{}` within a condition.",
                    fn_call_name
                ),
            );
            return Err(VError::Handled);
        }
        if !fn_has_single_bool_return(&fn_call_name) {
            _ = errmsg(
                ln_no,
                "Only functions which return a single bool can be used within a condition.",
            );
            return Err(VError::Handled);
        }
    } else {
        // Check for a valid line terminator. `;/?`
        ln_term = check::line_termination(fn_call_may_fail, line, ln_no)?;
    }

    // Check if this function is one that can terminate the program
    let fn_call_may_term = match outputs::get_fn_may_term(&fn_call_name) {
        Some(may_term) => may_term,
        None => {
            _ = errmsg(
                ln_no,
                &format!(
                    "Unable to determine `may-terminate` status of fn `{}`.",
                    fn_call_name
                ),
            );
            return Err(VError::Handled);
        }
    };

    let mut arg_ctr: usize = 0;
    for arg in &fn_args {
        let mut supplied_arr_type: String = "".to_string();
        let supplied_type: String;

        let fn_argname: String =
            outputs::get_fn_arg_varname_by_pos(&fn_call_name, arg_ctr).unwrap();
        let mut next_argtype: String =
            outputs::get_fn_arg_type_by_pos(&fn_call_name, arg_ctr).unwrap();
        let next_mutable: bool =
            outputs::get_fn_arg_mutable_by_pos(&fn_call_name, arg_ctr).unwrap();

        if array::arg_is_array(arg) {
            let btype = evalpart::get_basetype(ln_no, arg, true, false)?;
            supplied_arr_type = format!("[]{btype}");

            let arr_vtype = outputs::get_vartype(arg).unwrap();

            if arr_vtype.starts_with("[]") {
                supplied_type = "ptr".to_string();
            } else {
                let sz = array::get_array_index_size(ln_no, arg)?;
                supplied_type = match &sz[..] {
                    "u8" => "arr8".to_string(),
                    "u16" => "arr16".to_string(),
                    _ => {
                        _ = errmsg(
                            ln_no,
                            &format!("Unsupported array size of `{}` for arg `{}`.", sz, arg),
                        );
                        return Err(VError::Handled);
                    }
                }
            }
        } else {
            supplied_type = match evalpart::get_basetype(ln_no, arg, true, true) {
                Ok(bt) => {
                    if bt.starts_with("str,8") {
                        "str".to_string()
                    } else if bt.starts_with("str,16") {
                        "str".to_string()
                    } else if bt == "slice,str" {
                        "str".to_string()
                    } else {
                        bt
                    }
                }
                Err(_) => {
                    match &next_argtype[..] {
                        "bool" => {
                            if fn_args::is_type_bool(ln_no, arg, true) {
                                next_argtype.clone()
                            } else {
                                _ = fn_args::get_bool_value_str(ln_no, arg, true);
                                return Err(VError::Handled);
                            }
                        }
                        "char" => {
                            if fn_args::is_type_char(ln_no, arg, true) {
                                next_argtype.clone()
                            } else {
                                _ = fn_args::get_char_value_str(ln_no, arg, true);
                                return Err(VError::Handled);
                            }
                        }
                        //----------------------------------------------------//
                        "i8" => {
                            if fn_args::is_type_i8(ln_no, arg, true) {
                                next_argtype.clone()
                            } else {
                                _ = fn_args::get_i8_value_str(ln_no, arg, true);
                                return Err(VError::Handled);
                            }
                        }
                        "i16" => {
                            if fn_args::is_type_i16(ln_no, arg, true) {
                                next_argtype.clone()
                            } else {
                                _ = fn_args::get_i16_value_str(ln_no, arg, true);
                                return Err(VError::Handled);
                            }
                        }
                        "i24" => {
                            if fn_args::is_type_i24(ln_no, arg, true) {
                                next_argtype.clone()
                            } else {
                                _ = fn_args::get_i24_value_str(ln_no, arg, true);
                                return Err(VError::Handled);
                            }
                        }
                        //----------------------------------------------------//
                        "u8" => {
                            if fn_args::is_type_u8(ln_no, arg, true) {
                                next_argtype.clone()
                            } else {
                                _ = fn_args::get_u8_value_str(ln_no, arg, true);
                                return Err(VError::Handled);
                            }
                        }
                        "u16" => {
                            if fn_args::is_type_u16(ln_no, arg, true) {
                                next_argtype.clone()
                            } else {
                                _ = fn_args::get_u16_value_str(ln_no, arg, true);
                                return Err(VError::Handled);
                            }
                        }
                        "u24" => {
                            if fn_args::is_type_u24(ln_no, arg, true) {
                                next_argtype.clone()
                            } else {
                                _ = fn_args::get_u24_value_str(ln_no, arg, true);
                                return Err(VError::Handled);
                            }
                        }
                        _ => {
                            _ = errmsg(
                                ln_no,
                                &format!(
                                    "Arg #{} of fn `{}` expected type `{}`; got value `{}`.",
                                    arg_ctr, fn_call_name, next_argtype, arg
                                ),
                            );
                            return Err(VError::Handled);
                        }
                    }
                }
            };
        }
        let supplied_is_mut = match outputs::get_var_is_mut(arg) {
            Some(is_mut) => is_mut,
            None => false,
        };

        if next_mutable {
            if !supplied_is_mut {
                _ = errmsg(
                    ln_no,
                    &format!(
                    "Arg #{} of fn `{}` requires a mutable variable; but an immutable was provided.",
                    arg_ctr, fn_call_name),
                );
                return Err(VError::Handled);
            }
            check::indexable_elems_are_mut(&arg, ln_no)?;
        }

        let resolved_arg: String;
        if next_argtype.starts_with("[]") {
            if next_argtype != supplied_arr_type {
                _ = errmsg(
                    ln_no,
                    &format!(
                        "Arg #{} of fn `{}` expected type `{}`; got `{}`.",
                        arg_ctr, fn_call_name, next_argtype, supplied_arr_type
                    ),
                );
                return Err(VError::Handled);
            }

            next_argtype = "ptr".to_string();
            resolved_arg = fn_args::resolve_supplied_arg(ln_no, arg, true)?;
        } else {
            resolved_arg = fn_args::resolve_supplied_arg(ln_no, arg, false)?;
        }
        outputs::push_var_bind_event(arg, ln_no, "use");
        if next_mutable {
            // mark as defined twice; to ignore `set only once` warnings.
            outputs::push_var_bind_event(arg, ln_no, "def");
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
        if ln_term == "?^" {
            if active_fn != "main" {
                // Make sure that calling function is marked as `may-fail`
                let fn_may_fail = match outputs::get_fn_may_fail(&active_fn) {
                    Some(mf) => mf,
                    None => {
                        _ = errmsg(
                            ln_no,
                            &format!("Unable to determine if function `may-fail`."),
                        );
                        return Err(VError::Handled);
                    }
                };

                let fn_def_ln_no = match outputs::get_fn_def_ln_no(&active_fn) {
                    Some(mf) => mf,
                    None => {
                        _ = errmsg(
                            ln_no,
                            &format!("Unable to determine def line of function `{}`.", active_fn),
                        );
                        return Err(VError::Handled);
                    }
                };

                if !fn_may_fail {
                    _ = errmsg(
                        fn_def_ln_no,
                        &format!(
                            "Function `{}` may fail; define using `fn?` instead of `fn`.",
                            active_fn
                        ),
                    );
                    return Err(VError::Handled);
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
        // mark the function as one that can terminate the program
        outputs::set_can_term_in_active_fn();
        outputs::lines_main_push(&format!(
            "    equals__bool_bool ._terminate .{fn_call_name}._terminate"
        ));
        outputs::handle_traceback_on_fail();
    }
    if trailing_newline {
        outputs::lines_main_push("");
    }

    return Ok(fn_args);
}

pub fn now(part: LinePart, line: &str) -> Result<(), VError> {
    outputs::lines_main_push(&format!("    # {}", line.trim()));

    if is_simple_fn_call(&part) {
        as_simple_fn_call(&part, line, false, true, false)?;
        return Ok(());
    } else if is_fn_call_with_args(&part) {
        as_fn_call_with_args(line, part.ln_no, false, true, false)?;
        return Ok(());
    } else {
        return errmsg(
            part.ln_no,
            &format!("FN_CALL: Unsupported type of function call."),
        );
    }
}
