use crate::vhl::array;
use crate::vhl::check;
use crate::vhl::evalpart;
use crate::vhl::fn_args;
use crate::vhl::get;
use crate::vhl::outputs;
use crate::vhl::type_strings;

use crate::vhl::errmsg::errmsg;
use crate::vhl::errmsg::VError;
use crate::vhl::line_part::LinePart;

fn as_type_newline(altmode: &Option<String>) {
    outputs::lines_main_push("    print__endl");
    match altmode {
        Some(amode) => {
            if amode == "writeln" {
                outputs::lines_main_push("    setout__default");
            }
        }
        None => {}
    }
    outputs::lines_main_push("");
}

fn as_type_bool(bool_arg: &str) {
    outputs::lines_main_push(&format!("    print__bool {}", bool_arg));
}

fn as_type_char(char_arg: &str) {
    outputs::lines_main_push(&format!("    print__char {}", char_arg));
}

fn as_type_file(file_arg: &str) {
    outputs::lines_main_push(&format!("    print__file {}", file_arg));
}

fn as_type_ptr(ptr_arg: &str) {
    outputs::lines_main_push(&format!("    print__ptr {}", ptr_arg));
}

fn as_type_str(str_arg: &str) {
    outputs::lines_main_push(&format!("    print__str {}", str_arg));
}

fn as_type_i8(i8_arg: &str) {
    outputs::lines_main_push(&format!("    print__i8 {}", i8_arg));
}

fn as_type_i8_b(i8_arg: &str) {
    outputs::lines_main_push(&format!("    print__i8_b {}", i8_arg));
}

fn as_type_i8_x(i8_arg: &str) {
    outputs::lines_main_push(&format!("    print__i8_x {}", i8_arg));
}

fn as_type_i8_xx(i8_arg: &str) {
    outputs::lines_main_push(&format!("    print__i8_xx {}", i8_arg));
}

fn as_type_i8ptr(i8_arg: &str) {
    outputs::lines_main_push(&format!("    print__i8ptr {}", i8_arg));
}

fn as_type_i8ptr_b(i8_arg: &str) {
    outputs::lines_main_push(&format!("    print__i8ptr_b {}", i8_arg));
}

fn as_type_i8ptr_x(i8_arg: &str) {
    outputs::lines_main_push(&format!("    print__i8ptr_x {}", i8_arg));
}

fn as_type_i8ptr_xx(i8_arg: &str) {
    outputs::lines_main_push(&format!("    print__i8ptr_xx {}", i8_arg));
}

fn as_type_i16(i16_arg: &str) {
    outputs::lines_main_push(&format!("    print__i16 {}", i16_arg));
}

fn as_type_i16_b(i16_arg: &str) {
    outputs::lines_main_push(&format!("    print__i16_b {}", i16_arg));
}

fn as_type_i16_x(i16_arg: &str) {
    outputs::lines_main_push(&format!("    print__i16_x {}", i16_arg));
}

fn as_type_i16_xx(i16_arg: &str) {
    outputs::lines_main_push(&format!("    print__i16_xx {}", i16_arg));
}

fn as_type_i16ptr(i16_arg: &str) {
    outputs::lines_main_push(&format!("    print__i16ptr {}", i16_arg));
}

fn as_type_i16ptr_b(i16_arg: &str) {
    outputs::lines_main_push(&format!("    print__i16ptr_b {}", i16_arg));
}

fn as_type_i16ptr_x(i16_arg: &str) {
    outputs::lines_main_push(&format!("    print__i16ptr_x {}", i16_arg));
}

fn as_type_i16ptr_xx(i16_arg: &str) {
    outputs::lines_main_push(&format!("    print__i16ptr_xx {}", i16_arg));
}

fn as_type_i24(i24_arg: &str) {
    outputs::lines_main_push(&format!("    print__i24 {}", i24_arg));
}

fn as_type_i24_b(i24_arg: &str) {
    outputs::lines_main_push(&format!("    print__i24_b {}", i24_arg));
}

fn as_type_i24_x(i24_arg: &str) {
    outputs::lines_main_push(&format!("    print__i24_x {}", i24_arg));
}

fn as_type_i24_xx(i24_arg: &str) {
    outputs::lines_main_push(&format!("    print__i24_xx {}", i24_arg));
}

fn as_type_i24ptr(i24_arg: &str) {
    outputs::lines_main_push(&format!("    print__i24ptr {}", i24_arg));
}

fn as_type_i24ptr_b(i24_arg: &str) {
    outputs::lines_main_push(&format!("    print__i24ptr_b {}", i24_arg));
}

fn as_type_i24ptr_x(i24_arg: &str) {
    outputs::lines_main_push(&format!("    print__i24ptr_x {}", i24_arg));
}

fn as_type_i24ptr_xx(i24_arg: &str) {
    outputs::lines_main_push(&format!("    print__i24ptr_xx {}", i24_arg));
}

fn as_type_u8(u8_arg: &str) {
    outputs::lines_main_push(&format!("    print__u8 {}", u8_arg));
}

fn as_type_u8_b(u8_arg: &str) {
    outputs::lines_main_push(&format!("    print__u8_b {}", u8_arg));
}

fn as_type_u8_x(u8_arg: &str) {
    outputs::lines_main_push(&format!("    print__u8_x {}", u8_arg));
}

fn as_type_u8_xx(u8_arg: &str) {
    outputs::lines_main_push(&format!("    print__u8_xx {}", u8_arg));
}

fn as_type_u8ptr(u8_arg: &str) {
    outputs::lines_main_push(&format!("    print__u8ptr {}", u8_arg));
}

fn as_type_u8ptr_b(u8_arg: &str) {
    outputs::lines_main_push(&format!("    print__u8ptr_b {}", u8_arg));
}

fn as_type_u8ptr_x(u8_arg: &str) {
    outputs::lines_main_push(&format!("    print__u8ptr_x {}", u8_arg));
}

fn as_type_u8ptr_xx(u8_arg: &str) {
    outputs::lines_main_push(&format!("    print__u8ptr_xx {}", u8_arg));
}

fn as_type_u16(u16_arg: &str) {
    outputs::lines_main_push(&format!("    print__u16 {}", u16_arg));
}

fn as_type_u16_b(u16_arg: &str) {
    outputs::lines_main_push(&format!("    print__u16_b {}", u16_arg));
}

fn as_type_u16_x(u16_arg: &str) {
    outputs::lines_main_push(&format!("    print__u16_x {}", u16_arg));
}

fn as_type_u16_xx(u16_arg: &str) {
    outputs::lines_main_push(&format!("    print__u16_xx {}", u16_arg));
}

fn as_type_u16ptr(u16_arg: &str) {
    outputs::lines_main_push(&format!("    print__u16ptr {}", u16_arg));
}

fn as_type_u16ptr_b(u16_arg: &str) {
    outputs::lines_main_push(&format!("    print__u16ptr_b {}", u16_arg));
}

fn as_type_u16ptr_x(u16_arg: &str) {
    outputs::lines_main_push(&format!("    print__u16ptr_x {}", u16_arg));
}

fn as_type_u16ptr_xx(u16_arg: &str) {
    outputs::lines_main_push(&format!("    print__u16ptr_xx {}", u16_arg));
}

fn as_type_u24(u24_arg: &str) {
    outputs::lines_main_push(&format!("    print__u24 {}", u24_arg));
}

fn as_type_u24_b(u24_arg: &str) {
    outputs::lines_main_push(&format!("    print__u24_b {}", u24_arg));
}

fn as_type_u24_x(u24_arg: &str) {
    outputs::lines_main_push(&format!("    print__u24_x {}", u24_arg));
}

fn as_type_u24_xx(u24_arg: &str) {
    outputs::lines_main_push(&format!("    print__u24_xx {}", u24_arg));
}

fn as_type_u24ptr(u24_arg: &str) {
    outputs::lines_main_push(&format!("    print__u24ptr {}", u24_arg));
}

fn as_type_u24ptr_b(u24_arg: &str) {
    outputs::lines_main_push(&format!("    print__u24ptr_b {}", u24_arg));
}

fn as_type_u24ptr_x(u24_arg: &str) {
    outputs::lines_main_push(&format!("    print__u24ptr_x {}", u24_arg));
}

fn as_type_u24ptr_xx(u24_arg: &str) {
    outputs::lines_main_push(&format!("    print__u24ptr_xx {}", u24_arg));
}

fn as_type_str8(str8_arg: &str) {
    if str8_arg.starts_with("\"") {
        outputs::lines_main_push(&format!("    print__str8 {}", str8_arg));
    } else {
        outputs::lines_main_push(&format!("    print__str8 {}", str8_arg));
    }
}

fn as_type_str16(str16_arg: &str) {
    if str16_arg.starts_with("\"") {
        outputs::lines_main_push(&format!("    print__str16 {}", str16_arg));
    } else {
        outputs::lines_main_push(&format!("    print__str16 {}", str16_arg));
    }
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
        }
        None => {}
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

fn check_supplied_arg(ln_no: u64, supplied: &str) -> Result<(), VError> {
    let varname: String;
    let supplied_redux = match supplied.starts_with('@') {
        false => supplied.to_string(),
        true => supplied[1..].to_string(),
    };

    if array::arg_is_array(&supplied_redux) {
        varname = array::get_array_name(ln_no, &supplied_redux)?;
    } else if type_strings::arg_is_strings_index(&supplied_redux) {
        return Ok(());
    } else if outputs::get_vartype(&supplied_redux).is_some() {
        varname = supplied_redux.to_string();
    } else {
        return Ok(());
    }

    check::variable(ln_no, &varname)?;

    return Ok(());
}

fn load_print_groups(
    grps: &mut Vec<String>,
    resume: &mut usize,
    part: &LinePart,
    line: &str,
    altmode: &Option<String>,
) -> Result<(), VError> {
    //
    let fn_args;
    let search: String;
    let mut is_first: bool = true;
    let mut lbracket: bool = false;
    let mut rbracket: bool = false;
    let mut escaped: bool = false;
    let mut grp_next: String = "".to_string();
    let mut start_at: usize;
    let fn_name: String;

    match altmode {
        Some(amode) => {
            if amode == "writeln" {
                if part.next.ends_with(".writeln();") {
                    return Ok(());
                }
            }
            search = ".writeln(".to_string();
            fn_name = "writeln".to_string();
        }
        None => {
            if part.next == "println();" {
                return Ok(());
            }
            search = "println(".to_string();
            fn_name = "println".to_string();
        }
    }

    match line.find(&search) {
        Some(index) => {
            let start = index + search.len();
            start_at = start;
            fn_args = (line[start..]).to_string();
        }
        None => {
            println!("Skipping!!!");
            return Err(VError::Skipping);
        }
    }

    for c in fn_args.chars() {
        start_at += 1;
        if is_first {
            if c == ' ' {
                continue;
            }
            if c == ')' {
                break;
            }
            if c != '"' {
                return errmsg(
                    part.ln_no,
                    &format!("First arg of {fn_name} must be format string literal."),
                );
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
            } else if c == '}' {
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
    return Ok(());
}

fn load_follow_args(
    fargs: &mut Vec<String>,
    part: &LinePart,
    line: &str,
    resume: usize,
    _altmode: &Option<String>,
) -> Result<(), VError> {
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
                return errmsg(
                    part.ln_no,
                    &format!("Function call is missing a line termination."),
                );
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
                return errmsg(part.ln_no, &format!("Unexpected semicolon within arg."));
            } else {
                arg_next.push(c);
            }
        } else {
            // waiting for an arg to start
            if c == ' ' {
                // skip over ws between args
                continue;
            } else if c == ')' {
                return errmsg(
                    part.ln_no,
                    &format!("Expected another arg; got `{}` instead.", c),
                );
            } else if c == ',' {
                return errmsg(
                    part.ln_no,
                    &format!("Expected another arg; got `{}` instead.", c),
                );
            } else if c == ';' {
                return errmsg(
                    part.ln_no,
                    &format!("Expected another arg; got `{}` instead.", c),
                );
            } else {
                in_arg = true;
                arg_next.push(c);
            }
        }
    }

    return Ok(());
}

pub fn now(part: LinePart, line: &str, altmode: Option<String>) -> Result<(), VError> {
    let varname: String;
    let mut resume: usize = 0;
    let mut fmt_grps: Vec<String> = Vec::new();
    let mut flw_args: Vec<String> = Vec::new();
    let mut flw_arg_ctr: usize = 0;
    let mut include_endl: bool = true;
    let mut vars_expected: usize = 0;
    let mut vars_provided: usize;
    let mut resolved_arg: String;

    if altmode.is_none() {
        outputs::lines_main_push(&format!("    # {}", line.trim()));
    }

    match &altmode {
        Some(amode) => {
            if amode == "writeln" {
                match get_variable_name(&part) {
                    Some(vname) => {
                        varname = vname.clone();
                    }
                    None => {
                        return errmsg(
                            part.ln_no,
                            &format!("Unable to get variable name from method call."),
                        );
                    }
                }

                let varname_res = fn_args::resolve_varname(&varname);
                outputs::lines_main_push(&format!("    setout__file {}", varname_res));
            }
        }
        None => {
            check::line_termination(false, line, part.ln_no)?;
        }
    }

    load_print_groups(&mut fmt_grps, &mut resume, &part, line, &altmode)?;
    load_follow_args(&mut flw_args, &part, line, resume, &altmode)?;

    vars_provided = flw_args.len();
    for arg in &flw_args {
        if arg == "endl=false" {
            include_endl = false;
            vars_provided -= 1;
        } else if !include_endl {
            return errmsg(
                part.ln_no,
                &format!("Normal arguments not allowed after optional ones (e.g., endl=false)."),
            );
        }
    }

    if fmt_grps.len() == 0 {
        as_type_newline(&altmode);
        return Ok(());
    }

    for grp in fmt_grps {
        if grp.starts_with("@") {
            // print out a string literal
            let str_lit_raw: String = format!("\"{}\"", (grp[1..]).to_string());
            let str_lit_len = str_lit_raw.len() - 2;
            if str_lit_len <= 255 {
                as_type_str8(&str_lit_raw);
            } else {
                println!("[TODO] ^^^ SUPER SIMPLE (STR16)");
            }
        } else if grp.starts_with("$") {
            // print out some sort of variable
            vars_expected += 1;
            if flw_arg_ctr >= flw_args.len() {
                return errmsg(
                    part.ln_no,
                    &format!("Println expected more follow on arguments."),
                );
            }

            let mut single_arg: String = flw_args[flw_arg_ctr].clone();
            flw_arg_ctr += 1;

            check_supplied_arg(part.ln_no, &single_arg)?;

            resolved_arg = get::resolved_arg(part.ln_no, &single_arg)?;

            let var_is_ref: bool;
            if single_arg.starts_with("@") {
                var_is_ref = true;
                single_arg = single_arg[1..].to_string();

                resolved_arg = get::resolved_arg(part.ln_no, &single_arg)?
            } else if single_arg.ends_with("@") {
                var_is_ref = true;
                resolved_arg = fn_args::resolve_supplied_arg(part.ln_no, &single_arg, true)?;

                let part_stop = single_arg.len() - 1;
                let part_var = single_arg[..part_stop].to_string();
                outputs::push_var_bind_event(&part_var, part.ln_no, "use");

                outputs::set_array_ptr_in_active_fn();
                outputs::lines_main_push(&format!(
                    "    equals__ptr_dataaddr ._temp_ptr {}",
                    resolved_arg
                ));
                resolved_arg = "._temp_ptr".to_string();
            } else {
                var_is_ref = false;
                single_arg = single_arg.clone();
            }

            if var_is_ref {
                let vartype = evalpart::get_basetype(part.ln_no, &single_arg, true, false)?;
                if !(vartype == "addr:data" || vartype.ends_with(":ptr")) {
                    return errmsg(
                        part.ln_no,
                        &format!(
                            "Reference addresses `@{}`can only be grabbed from pointers.",
                            single_arg
                        ),
                    );
                }
                as_type_ptr(&resolved_arg);
            } else {
                match evalpart::get_basetype(part.ln_no, &single_arg, true, false) {
                    Ok(vartype) => {
                        if vartype.starts_with("str,8") {
                            as_type_str8(&resolved_arg);
                        } else if vartype.starts_with("str,16") || vartype == "slice,str" {
                            as_type_str16(&resolved_arg);
                        } else {
                            match &vartype[..] {
                                "bool" => {
                                    as_type_bool(&resolved_arg);
                                }
                                "char" => {
                                    as_type_char(&resolved_arg);
                                }
                                "file" => {
                                    as_type_file(&resolved_arg);
                                }
                                "str" => {
                                    as_type_str(&resolved_arg);
                                }
                                "i8" => match &grp[..] {
                                    "$" => {
                                        as_type_i8(&resolved_arg);
                                    }
                                    "$:b" => {
                                        as_type_i8_b(&resolved_arg);
                                    }
                                    "$:x" => {
                                        as_type_i8_x(&resolved_arg);
                                    }
                                    "$:X" => {
                                        as_type_i8_xx(&resolved_arg);
                                    }
                                    _ => {
                                        return errmsg(part.ln_no, &format!(
                                                "Unsupported formatting `{}` provided for a i8 `{}`.",
                                                &grp[1..], single_arg));
                                    }
                                },
                                "i8:ptr" => match &grp[..] {
                                    "$" => {
                                        as_type_i8ptr(&resolved_arg);
                                    }
                                    "$:b" => {
                                        as_type_i8ptr_b(&resolved_arg);
                                    }
                                    "$:x" => {
                                        as_type_i8ptr_x(&resolved_arg);
                                    }
                                    "$:X" => {
                                        as_type_i8ptr_xx(&resolved_arg);
                                    }
                                    _ => {
                                        return errmsg(part.ln_no, &format!(
                                                "Unsupported formatting `{}` provided for a i8ptr `{}`.",
                                                &grp[1..], single_arg));
                                    }
                                },
                                "i16" => match &grp[..] {
                                    "$" => {
                                        as_type_i16(&resolved_arg);
                                    }
                                    "$:b" => {
                                        as_type_i16_b(&resolved_arg);
                                    }
                                    "$:x" => {
                                        as_type_i16_x(&resolved_arg);
                                    }
                                    "$:X" => {
                                        as_type_i16_xx(&resolved_arg);
                                    }
                                    _ => {
                                        return errmsg(part.ln_no, &format!(
                                                "Unsupported formatting `{}` provided for a i16 `{}`.",
                                                &grp[1..], single_arg));
                                    }
                                },
                                "i16:ptr" => match &grp[..] {
                                    "$" => {
                                        as_type_i16ptr(&resolved_arg);
                                    }
                                    "$:b" => {
                                        as_type_i16ptr_b(&resolved_arg);
                                    }
                                    "$:x" => {
                                        as_type_i16ptr_x(&resolved_arg);
                                    }
                                    "$:X" => {
                                        as_type_i16ptr_xx(&resolved_arg);
                                    }
                                    _ => {
                                        return errmsg(part.ln_no, &format!(
                                                "Unsupported formatting `{}` provided for a i16ptr `{}`.",
                                                &grp[1..], single_arg));
                                    }
                                },
                                "i24" => match &grp[..] {
                                    "$" => {
                                        as_type_i24(&resolved_arg);
                                    }
                                    "$:b" => {
                                        as_type_i24_b(&resolved_arg);
                                    }
                                    "$:x" => {
                                        as_type_i24_x(&resolved_arg);
                                    }
                                    "$:X" => {
                                        as_type_i24_xx(&resolved_arg);
                                    }
                                    _ => {
                                        return errmsg(part.ln_no, &format!(
                                                "Unsupported formatting `{}` provided for a i24 `{}`.",
                                                &grp[1..], single_arg));
                                    }
                                },
                                "i24:ptr" => match &grp[..] {
                                    "$" => {
                                        as_type_i24ptr(&resolved_arg);
                                    }
                                    "$:b" => {
                                        as_type_i24ptr_b(&resolved_arg);
                                    }
                                    "$:x" => {
                                        as_type_i24ptr_x(&resolved_arg);
                                    }
                                    "$:X" => {
                                        as_type_i24ptr_xx(&resolved_arg);
                                    }
                                    _ => {
                                        return errmsg(part.ln_no, &format!(
                                                "Unsupported formatting `{}` provided for a i24ptr `{}`.",
                                                &grp[1..], single_arg));
                                    }
                                },
                                "u8" => match &grp[..] {
                                    "$" => {
                                        as_type_u8(&resolved_arg);
                                    }
                                    "$:b" => {
                                        as_type_u8_b(&resolved_arg);
                                    }
                                    "$:x" => {
                                        as_type_u8_x(&resolved_arg);
                                    }
                                    "$:X" => {
                                        as_type_u8_xx(&resolved_arg);
                                    }
                                    _ => {
                                        return errmsg(part.ln_no, &format!(
                                                "Unsupported formatting `{}` provided for a u8 `{}`.",
                                                &grp[1..], single_arg));
                                    }
                                },
                                "u8:ptr" => match &grp[..] {
                                    "$" => {
                                        as_type_u8ptr(&resolved_arg);
                                    }
                                    "$:b" => {
                                        as_type_u8ptr_b(&resolved_arg);
                                    }
                                    "$:x" => {
                                        as_type_u8ptr_x(&resolved_arg);
                                    }
                                    "$:X" => {
                                        as_type_u8ptr_xx(&resolved_arg);
                                    }
                                    _ => {
                                        return errmsg(part.ln_no, &format!(
                                                "Unsupported formatting `{}` provided for a u8ptr `{}`.",
                                                &grp[1..], single_arg));
                                    }
                                },
                                "u16" => match &grp[..] {
                                    "$" => {
                                        as_type_u16(&resolved_arg);
                                    }
                                    "$:b" => {
                                        as_type_u16_b(&resolved_arg);
                                    }
                                    "$:x" => {
                                        as_type_u16_x(&resolved_arg);
                                    }
                                    "$:X" => {
                                        as_type_u16_xx(&resolved_arg);
                                    }
                                    _ => {
                                        return errmsg(part.ln_no, &format!(
                                                "Unsupported formatting `{}` provided for a u16 `{}`.",
                                                &grp[1..], single_arg));
                                    }
                                },
                                "u16:ptr" => match &grp[..] {
                                    "$" => {
                                        as_type_u16ptr(&resolved_arg);
                                    }
                                    "$:b" => {
                                        as_type_u16ptr_b(&resolved_arg);
                                    }
                                    "$:x" => {
                                        as_type_u16ptr_x(&resolved_arg);
                                    }
                                    "$:X" => {
                                        as_type_u16ptr_xx(&resolved_arg);
                                    }
                                    _ => {
                                        return errmsg(part.ln_no, &format!(
                                                "Unsupported formatting `{}` provided for a u16ptr `{}`.",
                                                &grp[1..], single_arg));
                                    }
                                },
                                "u24" => match &grp[..] {
                                    "$" => {
                                        as_type_u24(&resolved_arg);
                                    }
                                    "$:b" => {
                                        as_type_u24_b(&resolved_arg);
                                    }
                                    "$:x" => {
                                        as_type_u24_x(&resolved_arg);
                                    }
                                    "$:X" => {
                                        as_type_u24_xx(&resolved_arg);
                                    }
                                    _ => {
                                        return errmsg(part.ln_no, &format!(
                                                "Unsupported formatting `{}` provided for a u24 `{}`.",
                                                &grp[1..], single_arg));
                                    }
                                },
                                "u24:ptr" => match &grp[..] {
                                    "$" => {
                                        as_type_u24ptr(&resolved_arg);
                                    }
                                    "$:b" => {
                                        as_type_u24ptr_b(&resolved_arg);
                                    }
                                    "$:x" => {
                                        as_type_u24ptr_x(&resolved_arg);
                                    }
                                    "$:X" => {
                                        as_type_u24ptr_xx(&resolved_arg);
                                    }
                                    _ => {
                                        return errmsg(part.ln_no, &format!(
                                                "Unsupported formatting `{}` provided for a u24ptr `{}`.",
                                                &grp[1..], single_arg));
                                    }
                                },
                                _ => {
                                    return errmsg(
                                        part.ln_no,
                                        &format!(
                                            "[TODO] println(): Unsupported type `{}` for `{}`.",
                                            vartype, resolved_arg
                                        ),
                                    );
                                }
                            }
                        }
                    }
                    Err(_) => {
                        return errmsg(
                            part.ln_no,
                            &format!("Unknown variable `{}` passed to println().", single_arg),
                        );
                    }
                }
            }
        }
    }
    if vars_expected != vars_provided {
        return errmsg(
            part.ln_no,
            &format!(
                "println() expected {} follow arguments; got `{}` instead.",
                vars_expected, vars_provided
            ),
        );
    }

    outputs::set_error_in_active_fn();
    wrapup_call(include_endl, &altmode);

    return Ok(());
}
