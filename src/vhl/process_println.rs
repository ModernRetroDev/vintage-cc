use crate::vhl::array;
use crate::vhl::fn_args;
use crate::vhl::line_part;
use crate::vhl::outputs;
use crate::vhl::type_strings;

use crate::vhl::errmsg::errmsg;
use crate::vhl::line_part::LinePart;


fn as_type_newline(altmode: &Option<String>) -> bool {
    outputs::lines_main_push("    print__endl");
    match altmode {
        Some(amode) => {
            if amode == "writeln" {
                outputs::lines_main_push("    setout__default");
            }
        },
        None => {},
    }
    outputs::lines_main_push("");

    return false;
}

fn as_type_bool(bool_arg: &str) -> bool {
    outputs::lines_main_push(&format!("    print__bool {}", bool_arg));

    return false;
}

fn as_type_char(char_arg: &str) -> bool {
    outputs::lines_main_push(&format!("    print__char {}", char_arg));

    return false;
}

fn as_type_file(file_arg: &str) -> bool {
    outputs::lines_main_push(&format!("    print__file {}", file_arg));

    return false;
}

fn as_type_ptr(ptr_arg: &str) -> bool {
    outputs::lines_main_push(&format!("    print__ptr {}", ptr_arg));

    return false;
}

fn as_type_str(str_arg: &str) -> bool {
    outputs::lines_main_push(&format!("    print__str {}", str_arg));

    return false;
}

fn as_type_i8(i8_arg: &str) -> bool {
    outputs::lines_main_push(&format!("    print__i8 {}", i8_arg));

    return false;
}

fn as_type_i8_b(i8_arg: &str) -> bool {
    outputs::lines_main_push(&format!("    print__i8_b {}", i8_arg));

    return false;
}

fn as_type_i8ptr(i8_arg: &str) -> bool {
    outputs::lines_main_push(&format!("    print__i8ptr {}", i8_arg));

    return false;
}

fn as_type_i8ptr_b(i8_arg: &str) -> bool {
    outputs::lines_main_push(&format!("    print__i8ptr_b {}", i8_arg));

    return false;
}

fn as_type_i16(i16_arg: &str) -> bool {
    outputs::lines_main_push(&format!("    print__i16 {}", i16_arg));

    return false;
}

fn as_type_i16_b(i16_arg: &str) -> bool {
    outputs::lines_main_push(&format!("    print__i16_b {}", i16_arg));

    return false;
}

fn as_type_i16ptr(i16_arg: &str) -> bool {
    outputs::lines_main_push(&format!("    print__i16ptr {}", i16_arg));

    return false;
}

fn as_type_i16ptr_b(i16_arg: &str) -> bool {
    outputs::lines_main_push(&format!("    print__i16ptr_b {}", i16_arg));

    return false;
}

fn as_type_i24(i24_arg: &str) -> bool {
    outputs::lines_main_push(&format!("    print__i24 {}", i24_arg));

    return false;
}

fn as_type_i24_b(i24_arg: &str) -> bool {
    outputs::lines_main_push(&format!("    print__i24_b {}", i24_arg));

    return false;
}

fn as_type_i24ptr(i24_arg: &str) -> bool {
    outputs::lines_main_push(&format!("    print__i24ptr {}", i24_arg));

    return false;
}

fn as_type_i24ptr_b(i24_arg: &str) -> bool {
    outputs::lines_main_push(&format!("    print__i24ptr_b {}", i24_arg));

    return false;
}

fn as_type_u8(u8_arg: &str) -> bool {
    outputs::lines_main_push(&format!("    print__u8 {}", u8_arg));

    return false;
}

fn as_type_u8_b(u8_arg: &str) -> bool {
    outputs::lines_main_push(&format!("    print__u8_b {}", u8_arg));

    return false;
}

fn as_type_u8_x(u8_arg: &str) -> bool {
    outputs::lines_main_push(&format!("    print__u8_x {}", u8_arg));

    return false;
}

fn as_type_u8_xx(u8_arg: &str) -> bool {
    outputs::lines_main_push(&format!("    print__u8_xx {}", u8_arg));

    return false;
}

fn as_type_u8ptr(u8_arg: &str) -> bool {
    outputs::lines_main_push(&format!("    print__u8ptr {}", u8_arg));

    return false;
}

fn as_type_u8ptr_b(u8_arg: &str) -> bool {
    outputs::lines_main_push(&format!("    print__u8ptr_b {}", u8_arg));

    return false;
}

fn as_type_u8ptr_x(u8_arg: &str) -> bool {
    outputs::lines_main_push(&format!("    print__u8ptr_x {}", u8_arg));

    return false;
}

fn as_type_u8ptr_xx(u8_arg: &str) -> bool {
    outputs::lines_main_push(&format!("    print__u8ptr_xx {}", u8_arg));

    return false;
}

fn as_type_u16(u16_arg: &str) -> bool {
    outputs::lines_main_push(&format!("    print__u16 {}", u16_arg));

    return false;
}

fn as_type_u16_b(u16_arg: &str) -> bool {
    outputs::lines_main_push(&format!("    print__u16_b {}", u16_arg));

    return false;
}

fn as_type_u16_x(u16_arg: &str) -> bool {
    outputs::lines_main_push(&format!("    print__u16_x {}", u16_arg));

    return false;
}

fn as_type_u16_xx(u16_arg: &str) -> bool {
    outputs::lines_main_push(&format!("    print__u16_xx {}", u16_arg));

    return false;
}

fn as_type_u16ptr(u16_arg: &str) -> bool {
    outputs::lines_main_push(&format!("    print__u16ptr {}", u16_arg));

    return false;
}

fn as_type_u16ptr_b(u16_arg: &str) -> bool {
    outputs::lines_main_push(&format!("    print__u16ptr_b {}", u16_arg));

    return false;
}

fn as_type_u16ptr_x(u16_arg: &str) -> bool {
    outputs::lines_main_push(&format!("    print__u16ptr_x {}", u16_arg));

    return false;
}

fn as_type_u16ptr_xx(u16_arg: &str) -> bool {
    outputs::lines_main_push(&format!("    print__u16ptr_xx {}", u16_arg));

    return false;
}

fn as_type_u24(u24_arg: &str) -> bool {
    outputs::lines_main_push(&format!("    print__u24 {}", u24_arg));

    return false;
}

fn as_type_u24_b(u24_arg: &str) -> bool {
    outputs::lines_main_push(&format!("    print__u24_b {}", u24_arg));

    return false;
}

fn as_type_u24_x(u24_arg: &str) -> bool {
    outputs::lines_main_push(&format!("    print__u24_x {}", u24_arg));

    return false;
}

fn as_type_u24_xx(u24_arg: &str) -> bool {
    outputs::lines_main_push(&format!("    print__u24_xx {}", u24_arg));

    return false;
}

fn as_type_u24ptr(u24_arg: &str) -> bool {
    outputs::lines_main_push(&format!("    print__u24ptr {}", u24_arg));

    return false;
}

fn as_type_u24ptr_b(u24_arg: &str) -> bool {
    outputs::lines_main_push(&format!("    print__u24ptr_b {}", u24_arg));

    return false;
}

fn as_type_u24ptr_x(u24_arg: &str) -> bool {
    outputs::lines_main_push(&format!("    print__u24ptr_x {}", u24_arg));

    return false;
}

fn as_type_u24ptr_xx(u24_arg: &str) -> bool {
    outputs::lines_main_push(&format!("    print__u24ptr_xx {}", u24_arg));

    return false;
}

fn as_type_str8(str8_arg: &str) -> bool {
    if str8_arg.starts_with("\"") {
        outputs::lines_main_push(&format!("    print__str8 {}", str8_arg));
    } else {
        outputs::lines_main_push(&format!("    print__str8 {}", str8_arg));
    }

    return false;
}

fn as_type_str16(str16_arg: &str) -> bool {
    if str16_arg.starts_with("\"") {
        outputs::lines_main_push(&format!("    print__str16 {}", str16_arg));
    } else {
        outputs::lines_main_push(&format!("    print__str16 {}", str16_arg));
    }

    return false;
}

fn wrapup_call(incl_endl: bool, altmode: &Option<String>) {
    if incl_endl {
        outputs::lines_main_push("    print__endl");
    }    
    match altmode {
        Some(amode) => {
            if amode == "writeln" {
                outputs::lines_main_push("    setout__default");
            }
        },
        None => {},
    }
    outputs::lines_main_push("");
}

fn get_variable_name(part: &LinePart) -> Option<String> {
    let varname: String;

    if part.next.contains(".") {
        let dot_ind: usize = part.next.find('.').unwrap();
        varname = part.next[..dot_ind].to_string();

        return Some(varname);
    }
    return None;
}

fn check_supplied_arg(ln_no: u64, supplied: &str) -> bool {
    let varname: String;

    if array::arg_is_array(&supplied) {
        varname = match array::get_array_name(ln_no, &supplied) {
            Some(vname) => vname,
            None => {
                errmsg(ln_no, &format!(
                    "Unable to isolate array name from `{}`.", 
                    supplied));
                return true;
            }
        }
    } else if type_strings::arg_is_strings_index(&supplied) {
        return false;
    } else if outputs::get_vartype(supplied).is_some() {
        varname = supplied.to_string();
    } else {
        return false;
    }

    outputs::push_var_bind_event(
        &varname, 
        ln_no,
        "use",
    );

    match outputs::get_var_state(&varname) {
        Some(var_state) => {
            if !var_state.defined {
                if var_state.maybe_def {
                    errmsg(ln_no, &format!(
                        "Cannot use value of possibly undefined variable `{}`.", 
                        varname));
                    return true;
                } else {
                    errmsg(ln_no, &format!(
                        "Cannot use value of undefined variable `{}`.",
                        varname));
                    return true;
                }
            }
        },
        None => {},
    }

    return false;
}

fn resolve_supplied_arg(ln_no: u64, supplied: &str) -> Option<String> {
    let resolved_arg: String;

    if array::arg_is_array(&supplied) {
        match array::get_value(ln_no, &supplied) {
            Some(temp_var) => {
                resolved_arg = format!(".{}", temp_var);
            },
            None => { return None },
        }
    } else if type_strings::arg_is_strings_index(&supplied) {
        match type_strings::get_value(ln_no, &supplied) {
            Some(temp_var) => {
                resolved_arg = format!(".{}", temp_var);
            },
            None => { return None },
        }
    } else if outputs::varname_is_fn_arg_in_active_fn(supplied) {
        resolved_arg = format!(".{}",
            outputs::get_fn_arg_varname_in_active_fn(supplied));
    } else if outputs::get_vartype(supplied).is_some() {
        resolved_arg = format!(".{}", supplied);
    } else {
        resolved_arg = supplied.to_string();
    }

    return Some(resolved_arg);
}

fn get_supplied_basetype(ln_no: u64, supplied: &str) -> Option<String> {
    let mut basetype: String = "".to_string();

    if array::arg_is_array(supplied) {
        match array::get_arraytype_basetype(ln_no, supplied) {
            Some(btype) => {
                basetype = btype.clone();
            },
            None => {},
        }
    } else if type_strings::arg_is_strings_index(supplied) {
        basetype = "char".to_string();
    } else if outputs::varname_is_fn_arg_in_active_fn(supplied) {
        basetype = outputs::get_fn_arg_type_by_name(
            &outputs::get_active_fn(), supplied).unwrap().clone();
    } else {
        match outputs::get_vartype(supplied) {
            Some(vtype) => {
                basetype = vtype.clone();
            },
            None => {},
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

fn load_print_groups(
    grps: &mut Vec<String>, 
    resume: &mut usize, 
    part: &LinePart, 
    line: &str, 
    altmode: &Option<String>)
-> bool {
    //
    let     fn_args;
    let     search:   String;
    let mut is_first: bool = true;
    let mut lbracket: bool = false;
    let mut rbracket: bool = false;
    let mut escaped:  bool = false;
    let mut grp_next: String = "".to_string();
    let mut start_at: usize;

    match altmode {
        Some(amode) => {
            if amode == "writeln" {
                if part.next.ends_with(".writeln();") {
                    return false;
                }
            }
            search = ".writeln(".to_string();
        },
        None => {
            if part.next == "println();" {
                return false;
            }
            search = "println(".to_string();
        }
    }

    match line.find(&search) {
        Some(index) => {
            let start = index + search.len();
            start_at = start;
            fn_args = (line[start..]).to_string();
        },
        None => {
            println!("Skipping!!!");
            return true;
        }
    }

    for c in fn_args.chars() {
        start_at += 1;
        if is_first {
            if c == ')' {
                break;
            }
            if c != '"' {
                errmsg(part.ln_no, &format!(
                    "First arg of println must be format string literal."));
                return true;
            } else {
                is_first = false;
            }
            continue;
        }
        if lbracket {
            if c == '{' {
                if grp_next.len() == 0 {
                    grp_next.push('@');
                }
                grp_next.push('{');
                lbracket = false;
                continue;
            } else {
                if grp_next.len() == 0 {
                    grp_next = "$".to_string();
                } else {
                    grps.push(grp_next.clone());
                    grp_next = "$".to_string();
                }
                lbracket = false;
            }
        }
        if rbracket {
            if grp_next.starts_with("$") {
                grps.push(grp_next.clone());
                grp_next = "".to_string();
                rbracket = false;
                // falls through to normal handling now...
            }
            else if c == '}' {
                if grp_next.len() == 0 {
                    grp_next.push('@');
                }
                grp_next.push('}');
                rbracket = false;
                continue;
            }
        }
        if escaped {
            if grp_next.len() == 0 {
                grp_next.push('@');
            }
            grp_next.push('\\');
            grp_next.push(c);
            escaped = false;
            continue;
        }

        if c == '{' {
            lbracket = true;
            continue;
        } else if c == '}' {
            rbracket = true;
            continue;
        } else if c == '\\' {
            escaped = true;
            continue;
        } else if c == '"' {
            if grp_next.len() > 0 {
                grps.push(grp_next.clone());
            }
            break;
        } else {
            if grp_next.len() == 0 {
                grp_next.push('@');
            }
            grp_next.push(c);
        }
    }

    *resume = start_at;
    return false
}

fn load_follow_args(
    fargs: &mut Vec<String>, 
    part: &LinePart, 
    line: &str,
    resume: usize,
    _altmode: &Option<String>)
-> bool {
    let fn_args: String = (line[resume..]).to_string();
    let mut first: bool = true;
    // let mut expect_another: bool = false;
    let mut close_fn: bool = false;
    let mut in_arg: bool = false;
    let mut arg_next: String = "".to_string();

    for c in fn_args.chars() {
        if first {
            if c == ' ' {
                continue;
            } else if c == ',' {
                // expect_another = true;
                first = false;
                continue;
            } else if c == ')' {
                close_fn = true;
                first = false;
                continue;
            }
        }
        if close_fn {
            if c == ' ' {
                continue;
            } else if c == ';' {
                break;
            } else if c == '?' {
                break;
            } else {
                errmsg(part.ln_no, &format!(
                    "Function call is missing a line termination."));
                return true;
            }
        }

        if in_arg {
            // capturing chars for an arg...
            if c == ' ' {
                // skip over ws within args
                continue;
            } else if c == ')' {
                fargs.push(arg_next.clone());
                arg_next = "".to_string();
                close_fn = true;
            } else if c == ',' {
                fargs.push(arg_next.clone());
                arg_next = "".to_string();
                // expect_another = true;
            } else if c == ';' {
                errmsg(part.ln_no, &format!(
                    "Unexpected semicolon within arg."));
                return true;
            } else {
                arg_next.push(c);
            }

        } else {
            // waiting for an arg to start
            if c == ' ' {
                // skip over ws between args
                continue;
            } else if c == ')' {
                errmsg(part.ln_no, &format!(
                    "Expected another arg; got `{}` instead.", c));
                return true;
            } else if c == ',' {
                errmsg(part.ln_no, &format!(
                    "Expected another arg; got `{}` instead.", c));
                return true;
            } else if c == ';' {
                errmsg(part.ln_no, &format!(
                    "Expected another arg; got `{}` instead.", c));
                return true;
            } else {
                in_arg = true;
                arg_next.push(c);
            }
        }
    }

    return false;
}

pub fn now(part: LinePart, line: &str, altmode: Option<String>) -> bool {
    let     varname: String;
    let mut resume: usize = 0;
    let mut fmt_grps: Vec<String> = Vec::new();
    let mut flw_args: Vec<String> = Vec::new();
    let mut flw_arg_ctr: usize = 0;
    let mut include_endl: bool = true;
    let mut vars_expected: usize = 0;
    let mut vars_provided: usize;
    let mut resolved_arg: String;


    outputs::lines_main_push(&format!("    # {}", line.trim()));

    match &altmode {
        Some(amode) => {
            if amode == "writeln" {
                match get_variable_name(&part) {
                    Some(vname) => {
                        varname = vname.clone();
                    },
                    None => {
                        errmsg(part.ln_no, &format!(
                            "Unable to get variable name from method call."));
                        return true;
                    }
                }

                let varname_res: String;
                match fn_args::resolve_varname(part.ln_no, &varname) {
                    Some(res) => { varname_res = res.clone(); }
                    None => {
                        errmsg(part.ln_no, &format!(
                            "Unable to resolve variable name for {}.", varname));
                        return true;
                    }
                }
                outputs::lines_main_push(&format!("    setout__file .{}", varname_res));
            }
        },
        None => {
            // Check for a valid line terminator. `;/?`
            let ln_term: String = match line_part::get_line_terminator(line) {
                Some(t) => t,
                None    => {
                    errmsg(part.ln_no, &format!(
                        "Statements must end with a terminator; generally a `;`."));
                    return true;
                }
            };

            if ln_term != ";" {
                errmsg(part.ln_no, &format!(
                    "This statement can't fail; must use a `;` terminator."));
                return true;
            }
        },
    }

    if load_print_groups(&mut fmt_grps, &mut resume, &part, line, &altmode) {
        return true;
    }
    if load_follow_args(&mut flw_args, &part, line, resume, &altmode) {
        return true;
    }

    vars_provided = flw_args.len();
    for arg in &flw_args {
        if arg == "endl=false" {
            include_endl = false;
            vars_provided -= 1;
        } else if !include_endl {
            errmsg(part.ln_no, &format!(
                "Normal arguments not allowed after optional ones (e.g., endl=false)."));
            return true;
        }
    }

    if fmt_grps.len() == 0 {
        return as_type_newline(&altmode);
    }

    for grp in fmt_grps {
        if grp.starts_with("@") {
            // print out a string literal
            let str_lit_raw: String = format!(
                "\"{}\"", (grp[1..]).to_string());
            let str_lit_len = str_lit_raw.len() - 2;
            if str_lit_len <= 255 {
                if as_type_str8(&str_lit_raw) {
                    return true;
                }
            } else {
                println!("[TODO] ^^^ SUPER SIMPLE (STR16)");
            }
        } else if grp.starts_with("$") {
            // print out some sort of variable
            vars_expected += 1;
            if flw_arg_ctr >= flw_args.len() {
                errmsg(part.ln_no, &format!(
                    "Println expected more follow on arguments."));
                return true;
            }

            let mut single_arg: String = flw_args[flw_arg_ctr].clone();
            flw_arg_ctr += 1;

            if check_supplied_arg(part.ln_no, &single_arg) {
                return true;
            }

            match resolve_supplied_arg(part.ln_no, &single_arg) {
                Some(resolved) => {
                    resolved_arg = resolved;
                },
                None => {
                    errmsg(part.ln_no, &format!(
                        "Println: Unable to resolve `{}`.", single_arg));
                    return true;
                }
            };

            let var_is_ref: bool;
            if single_arg.starts_with("@") {
                var_is_ref = true;
                // println!("SINGLE ARG = `{}`", &single_arg);
                single_arg = single_arg[1..].to_string();
                // println!("SINGLE ARG2 = `{}`", &single_arg);

                match resolve_supplied_arg(part.ln_no, &single_arg) {
                    Some(resolved) => {
                        resolved_arg = resolved;
                    },
                    None => {
                        errmsg(part.ln_no, &format!(
                            "Println: Unable to resolve `{}`.", single_arg));
                        return true;
                    }
                };
            } else {
                var_is_ref = false;
                single_arg = single_arg.clone();
            }

            if var_is_ref {
                match get_supplied_basetype(part.ln_no, &single_arg) {
                    Some(vartype) => {
                        if !vartype.ends_with(":ptr") {
                            errmsg(part.ln_no, &format!(
                                "Reference addresses `@{}`can only be grabbed from pointers.",
                                single_arg));
                            return true;
                        }
                        if as_type_ptr(&resolved_arg) {
                            return true;
                        }
                    },
                    None => {
                        errmsg(part.ln_no, &format!(
                            "Unknown variable `{}` passed to println().",
                            single_arg));
                        return true;
                    }
                }
            } else {
                match get_supplied_basetype(part.ln_no, &single_arg) {
                    Some(vartype) => {
                        if vartype.starts_with("str,8") {
                            if as_type_str8(&resolved_arg) {
                                return true;
                            }
                        } else if vartype.starts_with("str,16") {
                            if as_type_str16(&resolved_arg) {
                                return true;
                            }
                        } else {
                            match &vartype[..] {
                                "bool" => {
                                    if as_type_bool(&resolved_arg) {
                                        return true;
                                    }
                                },
                                "char" => {
                                    if as_type_char(&resolved_arg) {
                                        return true;
                                    }
                                },
                                "file" => {
                                    if as_type_file(&resolved_arg) {
                                        return true;
                                    }
                                },
                                "str" => {
                                    if as_type_str(&resolved_arg) {
                                        return true;
                                    }
                                },
                                "i8" => {
                                    match &grp[..] {
                                        "$" => {
                                            if as_type_i8(&resolved_arg) {
                                                return true;
                                            }
                                        },
                                        "$:b" => {
                                            if as_type_i8_b(&resolved_arg) {
                                                return true;
                                            }
                                        },
                                        _ => {
                                            errmsg(part.ln_no, &format!(
                                                "Unsupported formatting `{}` provided for a i8 `{}`.",
                                                &grp[1..], single_arg));
                                            return true;
                                        }
                                    }
                                },
                                "i8:ptr" => {
                                    match &grp[..] {
                                        "$" => {
                                            if as_type_i8ptr(&resolved_arg) {
                                                return true;
                                            }
                                        },
                                        "$:b" => {
                                            if as_type_i8ptr_b(&resolved_arg) {
                                                return true;
                                            }
                                        },
                                        _ => {
                                            errmsg(part.ln_no, &format!(
                                                "Unsupported formatting `{}` provided for a i8ptr `{}`.",
                                                &grp[1..], single_arg));
                                            return true;
                                        }
                                    }
                                },
                                "i16" => {
                                    match &grp[..] {
                                        "$" => {
                                            if as_type_i16(&resolved_arg) {
                                                return true;
                                            }
                                        },
                                        "$:b" => {
                                            if as_type_i16_b(&resolved_arg) {
                                                return true;
                                            }
                                        },
                                        _ => {
                                            errmsg(part.ln_no, &format!(
                                                "Unsupported formatting `{}` provided for a i16 `{}`.",
                                                &grp[1..], single_arg));
                                            return true;
                                        }
                                    }
                                },
                                "i16:ptr" => {
                                    match &grp[..] {
                                        "$" => {
                                            if as_type_i16ptr(&resolved_arg) {
                                                return true;
                                            }
                                        },
                                        "$:b" => {
                                            if as_type_i16ptr_b(&resolved_arg) {
                                                return true;
                                            }
                                        },
                                        _ => {
                                            errmsg(part.ln_no, &format!(
                                                "Unsupported formatting `{}` provided for a i16ptr `{}`.",
                                                &grp[1..], single_arg));
                                            return true;
                                        }
                                    }
                                },
                                "i24" => {
                                    match &grp[..] {
                                        "$" => {
                                            if as_type_i24(&resolved_arg) {
                                                return true;
                                            }
                                        },
                                        "$:b" => {
                                            if as_type_i24_b(&resolved_arg) {
                                                return true;
                                            }
                                        },
                                        _ => {
                                            errmsg(part.ln_no, &format!(
                                                "Unsupported formatting `{}` provided for a i24 `{}`.",
                                                &grp[1..], single_arg));
                                            return true;
                                        }
                                    }
                                },
                                "i24:ptr" => {
                                    match &grp[..] {
                                        "$" => {
                                            if as_type_i24ptr(&resolved_arg) {
                                                return true;
                                            }
                                        },
                                        "$:b" => {
                                            if as_type_i24ptr_b(&resolved_arg) {
                                                return true;
                                            }
                                        },
                                        _ => {
                                            errmsg(part.ln_no, &format!(
                                                "Unsupported formatting `{}` provided for a i24ptr `{}`.",
                                                &grp[1..], single_arg));
                                            return true;
                                        }
                                    }
                                },
                                "u8" => {
                                    match &grp[..] {
                                        "$" => {
                                            if as_type_u8(&resolved_arg) {
                                                return true;
                                            }
                                        },
                                        "$:b" => {
                                            if as_type_u8_b(&resolved_arg) {
                                                return true;
                                            }
                                        },
                                        "$:x" => {
                                            if as_type_u8_x(&resolved_arg) {
                                                return true;
                                            }
                                        },
                                        "$:X" => {
                                            if as_type_u8_xx(&resolved_arg) {
                                                return true;
                                            }
                                        },
                                        _ => {
                                            errmsg(part.ln_no, &format!(
                                                "Unsupported formatting `{}` provided for a u8 `{}`.",
                                                &grp[1..], single_arg));
                                            return true;
                                        }
                                    }
                                },
                                "u8:ptr" => {
                                    match &grp[..] {
                                        "$" => {
                                            if as_type_u8ptr(&resolved_arg) {
                                                return true;
                                            }
                                        },
                                        "$:b" => {
                                            if as_type_u8ptr_b(&resolved_arg) {
                                                return true;
                                            }
                                        },
                                        "$:x" => {
                                            if as_type_u8ptr_x(&resolved_arg) {
                                                return true;
                                            }
                                        },
                                        "$:X" => {
                                            if as_type_u8ptr_xx(&resolved_arg) {
                                                return true;
                                            }
                                        },
                                        _ => {
                                            errmsg(part.ln_no, &format!(
                                                "Unsupported formatting `{}` provided for a u8ptr `{}`.",
                                                &grp[1..], single_arg));
                                            return true;
                                        }
                                    }
                                },
                                "u16" => {
                                    match &grp[..] {
                                        "$" => {
                                            if as_type_u16(&resolved_arg) {
                                                return true;
                                            }
                                        },
                                        "$:b" => {
                                            if as_type_u16_b(&resolved_arg) {
                                                return true;
                                            }
                                        },
                                        "$:x" => {
                                            if as_type_u16_x(&resolved_arg) {
                                                return true;
                                            }
                                        },
                                        "$:X" => {
                                            if as_type_u16_xx(&resolved_arg) {
                                                return true;
                                            }
                                        },
                                        _ => {
                                            errmsg(part.ln_no, &format!(
                                                "Unsupported formatting `{}` provided for a u16 `{}`.",
                                                &grp[1..], single_arg));
                                            return true;
                                        }
                                    }
                                },
                                "u16:ptr" => {
                                    match &grp[..] {
                                        "$" => {
                                            if as_type_u16ptr(&resolved_arg) {
                                                return true;
                                            }
                                        },
                                        "$:b" => {
                                            if as_type_u16ptr_b(&resolved_arg) {
                                                return true;
                                            }
                                        },
                                        "$:x" => {
                                            if as_type_u16ptr_x(&resolved_arg) {
                                                return true;
                                            }
                                        },
                                        "$:X" => {
                                            if as_type_u16ptr_xx(&resolved_arg) {
                                                return true;
                                            }
                                        },
                                        _ => {
                                            errmsg(part.ln_no, &format!(
                                                "Unsupported formatting `{}` provided for a u16ptr `{}`.",
                                                &grp[1..], single_arg));
                                            return true;
                                        }
                                    }
                                },
                                "u24" => {
                                    match &grp[..] {
                                        "$" => {
                                            if as_type_u24(&resolved_arg) {
                                                return true;
                                            }
                                        },
                                        "$:b" => {
                                            if as_type_u24_b(&resolved_arg) {
                                                return true;
                                            }
                                        },
                                        "$:x" => {
                                            if as_type_u24_x(&resolved_arg) {
                                                return true;
                                            }
                                        },
                                        "$:X" => {
                                            if as_type_u24_xx(&resolved_arg) {
                                                return true;
                                            }
                                        },
                                        _ => {
                                            errmsg(part.ln_no, &format!(
                                                "Unsupported formatting `{}` provided for a u24 `{}`.",
                                                &grp[1..], single_arg));
                                            return true;
                                        }
                                    }
                                },
                                "u24:ptr" => {
                                    match &grp[..] {
                                        "$" => {
                                            if as_type_u24ptr(&resolved_arg) {
                                                return true;
                                            }
                                        },
                                        "$:b" => {
                                            if as_type_u24ptr_b(&resolved_arg) {
                                                return true;
                                            }
                                        },
                                        "$:x" => {
                                            if as_type_u24ptr_x(&resolved_arg) {
                                                return true;
                                            }
                                        },
                                        "$:X" => {
                                            if as_type_u24ptr_xx(&resolved_arg) {
                                                return true;
                                            }
                                        },
                                        _ => {
                                            errmsg(part.ln_no, &format!(
                                                "Unsupported formatting `{}` provided for a u24ptr `{}`.",
                                                &grp[1..], single_arg));
                                            return true;
                                        }
                                    }
                                },
                                _ => {
                                    println!("[TODO] println(): Unsupported type `{}` for `{}`", 
                                        vartype, resolved_arg);
                                }
                            }
                        }
                    },
                    None => {
                        errmsg(part.ln_no, &format!(
                            "Unknown variable `{}` passed to println().",
                            single_arg));
                        return true;
                    }
                }
            }
        }
    }
    if vars_expected != vars_provided {
        errmsg(part.ln_no, &format!(
            "println() expected {} follow arguments; got `{}` instead.",
            vars_expected, vars_provided));
        return true;
    }

    wrapup_call(include_endl, &altmode);

    return false
}
