use crate::vhl::binding;
use crate::vhl::outputs;

use crate::vhl::errmsg::errmsg;
use crate::vhl::line_part::LinePart;

fn get_fn_args(line: &str, ln_no: u64) -> Option<Vec<outputs::FnArg>> {
    let mut fn_args: Vec<outputs::FnArg> = Vec::new();

    let mut arg_ind: u8 = 0;
    let mut first: bool = true;
    let mut next_arg_name: String = "".to_string();
    let mut next_arg_type: String = "".to_string();
    let mut next_arg_mutable: bool = false;
    let mut capture: String = "arg_name".to_string();
    let mut skip: bool = true;

    let trimmed = line.trim();

    for c in trimmed.chars() {
        if skip {
            if c == '(' {
                skip = false;
            }
            continue;
        }
        // else:
        if first {
            if c == ' ' || c == '\t' {
                continue;
            }
            // else
            first = false;
        }

        if capture == "arg_name" {
            if c == ':' {
                if next_arg_name == "" {
                    errmsg(ln_no, &format!("Function argument provided with no name."));
                    return None;
                }
                // else
                capture = "arg_type".to_string();
                next_arg_type = "".to_string();
                first = true;
            } else {
                next_arg_name.push(c);
            }
        } else if capture == "arg_type" {
            if c == ' ' {
                if next_arg_type == "mut" {
                    next_arg_mutable = true;
                    next_arg_type = "".to_string();
                    continue;
                } else {
                    errmsg(
                        ln_no,
                        &format!("Unexpected space within function argument type."),
                    );
                    return None;
                }
            }
            if c == ',' {
                if next_arg_type == "" {
                    errmsg(ln_no, &format!("Function argument provided with no type."));
                    return None;
                }
                // else
                fn_args.push(outputs::new_fn_arg(
                    arg_ind,
                    &next_arg_name,
                    &next_arg_type,
                    next_arg_mutable,
                ));
                arg_ind += 1;
                capture = "arg_name".to_string();
                next_arg_name = "".to_string();
                first = true;
                next_arg_mutable = false;
            } else if c == ')' {
                if next_arg_type == "" {
                    errmsg(ln_no, &format!("Function argument provided with no type."));
                    return None;
                }
                // else
                fn_args.push(outputs::new_fn_arg(
                    arg_ind,
                    &next_arg_name,
                    &next_arg_type,
                    next_arg_mutable,
                ));
                break;
            } else {
                next_arg_type.push(c);
            }
        }
    }

    return Some(fn_args);
}

fn get_fn_returns(line: &str, ln_no: u64) -> Option<Vec<outputs::FnArg>> {
    let mut fn_rets: Vec<outputs::FnArg> = Vec::new();
    let mut arg_ind: u8 = 0;
    let mut multi: bool = false;
    let mut first: bool = true;
    let mut next_arg_type: String = "".to_string();
    let mut capture: String = "arrow".to_string();
    let mut skip: bool = true;

    let trimmed = line.trim();

    for c in trimmed.chars() {
        if skip {
            if c == ')' {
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

        if capture == "arrow" {
            if c != '-' {
                errmsg(
                    ln_no,
                    &format!("Function return start after `->`; got `{}`.", c),
                );
                return None;
            }
            capture = "arrow2".to_string();
            continue;
        } else if capture == "arrow2" {
            if c != '>' {
                errmsg(
                    ln_no,
                    &format!("Function return start after `->`; got `-{}`.", c),
                );
                return None;
            }
            capture = "arg_type".to_string();
            first = true;
            continue;
        } else if capture == "arg_type" {
            if c == ' ' || c == '\t' {
                if next_arg_type == "" {
                    // leading whitespace
                    continue;
                } else if !multi {
                    // end of a single return type
                    fn_rets.push(outputs::new_fn_arg(
                        arg_ind,
                        &format!("_ret_{}", arg_ind),
                        &next_arg_type,
                        true,
                    ));
                    capture = "open_curly".to_string();
                    first = true;
                    continue;
                } else {
                    errmsg(
                        ln_no,
                        &format!(
                        "FN: Multi-return values must be separated by a `,` between each value."),
                    );
                    return None;
                }
            } else if c == '(' {
                multi = true;
                if next_arg_type != "" {
                    errmsg(
                        ln_no,
                        &format!("FN: For multi-return values; the `(` must occur first."),
                    );
                    return None;
                }
                continue;
            } else if c == ',' {
                if !multi {
                    errmsg(
                        ln_no,
                        &format!("FN: Unexpected comma; multi-return values start with a `(`."),
                    );
                    return None;
                } else if next_arg_type == "" {
                    errmsg(ln_no, &format!("FN: Empty/blank argument type provided."));
                    return None;
                } else {
                    // this should be a fine variable type
                    fn_rets.push(outputs::new_fn_arg(
                        arg_ind,
                        &format!("_ret_{}", arg_ind),
                        &next_arg_type,
                        true,
                    ));
                    arg_ind += 1;
                    next_arg_type = "".to_string();
                    first = true;
                }
            } else if c == ')' {
                if !multi {
                    errmsg(
                        ln_no,
                        &format!("FN: Unexpected `)`; only used for multi-return values."),
                    );
                    return None;
                } else if next_arg_type == "" {
                    errmsg(ln_no, &format!("FN: Empty/blank argument type provided."));
                    return None;
                } else {
                    // the final type of a multi-return function
                    fn_rets.push(outputs::new_fn_arg(
                        arg_ind,
                        &format!("_ret_{}", arg_ind),
                        &next_arg_type,
                        true,
                    ));
                    capture = "open_curly".to_string();
                    first = true;
                    continue;
                }
            } else {
                next_arg_type.push(c);
            }
        } else if capture == "open_curly" {
            if c != '{' {
                errmsg(ln_no, &format!("FN: Expected `{{`; got `{}`.", c));
                return None;
            }
            break;
        }
    }

    return Some(fn_rets);
}

fn check_fn_args(ln_no: u64, fn_args: &Vec<outputs::FnArg>) -> bool {
    for fn_arg in fn_args {
        let is_mut: bool = fn_arg.arg_mutable;

        if is_mut {
            if fn_arg.arg_type.starts_with("[]") {
                // arrays are pass by reference; no issues with mutability
                continue;
            }
            // else: we need to check for mutability issues
            match &fn_arg.arg_type[..] {
                "bool" | "u8" | "u16" | "u24" => {
                    // these are pass by value; an error.
                    errmsg(
                        ln_no,
                        &format!(
                            "Fn args with pass-by-value types such as `{}`, cannot be mutable.",
                            fn_arg.arg_type
                        ),
                    );
                    return true;
                }
                "file" | "str" => {} // these are pass by reference; okay.
                _ => {
                    errmsg(
                        ln_no,
                        &format!(
                            "Unhandled vartype `{}` provided as fn argument.",
                            fn_arg.arg_type
                        ),
                    );
                    return true;
                }
            }
        }
    }
    return false;
}

pub fn now(part: LinePart, line: &str) -> bool {
    let ln_no: u64 = part.ln_no;
    let fn_name: String;
    let fn_name_raw = part.get_next().next;
    let fn_may_fail: bool;

    match fn_name_raw.find("(") {
        Some(index) => {
            fn_name = (fn_name_raw[0..index]).to_string();
        }
        None => return true,
    }

    if part.next.ends_with("?") {
        fn_may_fail = true;
    } else {
        fn_may_fail = false;
    }

    if outputs::fn_is_defined(&fn_name) {
        let prev_def_ln = outputs::get_fn_def_ln_no(&fn_name).unwrap();
        errmsg(
            ln_no,
            &format!(
                "Function `{}` previously defined on ln {}; cannot be redefined.",
                fn_name, prev_def_ln
            ),
        );
        return true;
    }
    if binding::bind_name_is_reserved(&fn_name) {
        errmsg(
            ln_no,
            &format!(
                "Reserved word `{}` cannot be used as a function name.",
                fn_name
            ),
        );
        return true;
    }

    outputs::set_active_fn(&fn_name, ln_no, fn_may_fail);
    outputs::blktypes_push("fn");

    match get_fn_args(line, ln_no) {
        Some(fn_args) => {
            if check_fn_args(ln_no, &fn_args) {
                return true;
            }

            for fn_arg in &fn_args {
                // fn_arg.show();
                let mut mutable_elems: bool = false;

                match &fn_arg.arg_type[..] {
                    "bool" => {
                        outputs::lines_vardecl_push(&format!(
                            "    var__bool _arg_{}__{}",
                            fn_arg.arg_pos, fn_arg.arg_name
                        ));
                    }
                    "u8" => {
                        outputs::lines_vardecl_push(&format!(
                            "    var__u8 _arg_{}__{}",
                            fn_arg.arg_pos, fn_arg.arg_name
                        ));
                    }
                    "u16" => {
                        outputs::lines_vardecl_push(&format!(
                            "    var__u16 _arg_{}__{}",
                            fn_arg.arg_pos, fn_arg.arg_name
                        ));
                    }
                    "u24" => {
                        outputs::lines_vardecl_push(&format!(
                            "    var__u24 _arg_{}__{}",
                            fn_arg.arg_pos, fn_arg.arg_name
                        ));
                    }
                    "file" => {
                        outputs::lines_vardecl_push(&format!(
                            "    ptr__file _arg_{}__{}",
                            fn_arg.arg_pos, fn_arg.arg_name
                        ));
                    }
                    "str" => {
                        outputs::lines_vardecl_push(&format!(
                            "    ptr__str _arg_{}__{}",
                            fn_arg.arg_pos, fn_arg.arg_name
                        ));
                    }
                    "[]u8" => {
                        if fn_arg.arg_mutable {
                            mutable_elems = true;
                        }
                        outputs::lines_vardecl_push(&format!(
                            "    ptr__arr16__u8 _arg_{}__{}",
                            fn_arg.arg_pos, fn_arg.arg_name
                        ));
                    }
                    "[]u16" => {
                        if fn_arg.arg_mutable {
                            mutable_elems = true;
                        }
                        outputs::lines_vardecl_push(&format!(
                            "    ptr__arr16__u16 _arg_{}__{}",
                            fn_arg.arg_pos, fn_arg.arg_name
                        ));
                    }
                    "[]u24" => {
                        if fn_arg.arg_mutable {
                            mutable_elems = true;
                        }
                        outputs::lines_vardecl_push(&format!(
                            "    ptr__arr16__u24 _arg_{}__{}",
                            fn_arg.arg_pos, fn_arg.arg_name
                        ));
                    }
                    _ => {
                        errmsg(
                            ln_no,
                            &format!(
                                "FN: Unhandled vartype `{}` as fn argument.",
                                fn_arg.arg_type
                            ),
                        );
                        return true;
                    }
                }

                if outputs::push_binding(
                    &fn_arg.arg_name,
                    ln_no,
                    &fn_arg.arg_type[..],
                    fn_arg.arg_mutable,
                    mutable_elems,
                    false,
                ) {
                    return true;
                }
                outputs::push_var_bind_event(&fn_arg.arg_name, ln_no, "decl/def");
            }

            outputs::set_fn_args_in_active_fn(fn_args);
        }
        None => {
            return true;
        }
    }

    match get_fn_returns(line, ln_no) {
        Some(fn_returns) => {
            for ret_arg in &fn_returns {
                if ret_arg.arg_type.starts_with("[]") {
                    // arrays are pass by reference; not allowed as a return value
                    errmsg(
                        ln_no,
                        &format!(
                        "Fn args with pass-by-reference types such as `{}`, cannot be returned.",
                        ret_arg.arg_type),
                    );
                    return true;
                }

                match &ret_arg.arg_type[..] {
                    "bool" | "char" => {
                        outputs::lines_vardecl_push(&format!(
                            "    var__{} _ret_{}",
                            ret_arg.arg_type, ret_arg.arg_pos
                        ));
                    }
                    "i8" | "i16" | "i24" => {
                        outputs::lines_vardecl_push(&format!(
                            "    var__{} _ret_{}",
                            ret_arg.arg_type, ret_arg.arg_pos
                        ));
                    }
                    "u8" | "u16" | "u24" => {
                        outputs::lines_vardecl_push(&format!(
                            "    var__{} _ret_{}",
                            ret_arg.arg_type, ret_arg.arg_pos
                        ));
                    }
                    "~str" => {
                        outputs::lines_vardecl_push(&format!(
                            "    var__slice16__str _ret_{}",
                            ret_arg.arg_pos
                        ));
                    }
                    "~[]u8" | "~[]u16" | "~[]u24" => {
                        let slice_type = ret_arg.arg_type[3..].to_string();
                        outputs::lines_vardecl_push(&format!(
                            "    var__slice16__{} _ret_{}",
                            slice_type, ret_arg.arg_pos
                        ));
                    }
                    "file" | "str" => {
                        errmsg(ln_no, &format!(
                            "Fn args with pass-by-reference types such as `{}`, cannot be returned.",
                            ret_arg.arg_type));
                        return true;
                    }
                    _ => {
                        errmsg(
                            ln_no,
                            &format!("FN: Unhandled vartype `{}` as fn return.", ret_arg.arg_type),
                        );
                        return true;
                    }
                }
            }

            outputs::set_fn_returns_in_active_fn(fn_returns);
        }
        None => {
            return true;
        }
    }

    return false;
}
