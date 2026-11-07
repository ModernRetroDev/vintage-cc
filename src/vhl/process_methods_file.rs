use crate::vhl::builtins;
use crate::vhl::check;
use crate::vhl::evalpart;
use crate::vhl::fn_args;
use crate::vhl::outputs;

use crate::vhl::errmsg::errmsg;
use crate::vhl::errmsg::VError;
use crate::vhl::line_part;
use crate::vhl::line_part::LinePart;
use crate::vhl::methods;
use crate::vhl::process_println;

pub fn init() {
    methods::declare_prototype(
        "file",
        "close",
        "",
        // may_fail
        true,
        // mut_req
        true,
        //
        //
        // meth_args
        vec![],
        // ret_vals
        vec![],
    );
    methods::declare_prototype(
        "file",
        "create",
        "",
        // may_fail
        true,
        // mut_req
        true,
        //
        //
        // meth_args
        vec![methods::new_proto_arg(
            "filename", "str8", false, false, false,
        )],
        // ret_vals
        vec![],
    );
    methods::declare_prototype(
        "file",
        "open",
        "",
        // may_fail
        true,
        // mut_req
        true,
        //
        //
        // meth_args
        vec![methods::new_proto_arg(
            "filename", "str8", false, false, false,
        )],
        // ret_vals
        vec![],
    );
    methods::declare_prototype(
        "file",
        "read",
        "",
        // may_fail
        true,
        // mut_req
        true,
        //
        //
        // meth_args
        vec![methods::new_proto_arg(
            "n_chars", "u16", false, false, false,
        )],
        // ret_vals
        vec![methods::new_proto_arg(
            "res_str", "str", false, false, true,
        )],
    );
    methods::declare_prototype(
        "file",
        "readchar",
        "_readchar",
        // may_fail
        true,
        // mut_req
        true,
        //
        //
        // meth_args
        vec![],
        // ret_vals
        vec![methods::new_proto_arg("", "char", false, false, false)],
    );
    methods::declare_prototype(
        "file",
        "readln",
        "",
        // may_fail
        true,
        // mut_req
        true,
        //
        //
        // meth_args
        vec![],
        // ret_vals
        vec![methods::new_proto_arg(
            "res_str", "str", false, false, true,
        )],
    );
    methods::declare_prototype(
        "file",
        "writeln",
        "",
        // may_fail
        true,
        // mut_req
        true,
        //
        //
        // meth_args
        vec![
            methods::new_proto_arg("filename", "str8", false, true, false),
            methods::new_proto_arg("lineargs", "**", false, true, false),
        ],
        // ret_vals
        vec![],
    );
}

fn as_create(part: &LinePart, methname: &str, varname: &str) -> Result<(), VError> {
    let all_text: String = format!("{}{}", part.next, part.rem);
    let paren_ind: usize = all_text.find('(').unwrap();

    // we will need an `._error` var
    outputs::set_error_in_active_fn();

    let combined = all_text[paren_ind + 1..].to_string();

    let mut fname_arg: String;
    let mut fname_as_str: Option<String> = None;
    if combined.starts_with("\"") {
        fname_arg = fn_args::get_str_value_str(part.ln_no, &combined, false)?;
        fname_as_str = Some(fname_arg.clone());
        let fname_len = fname_arg.len();
        fname_arg = format!("{}", &fname_arg[1..fname_len - 1]);
    } else {
        let methargs = methods::get_method_args(&part)?;

        if methargs.len() != 1 {
            return errmsg(
                part.ln_no,
                &format!(
                    "Method `file.{methname}()` expects exactly one argument; got {}.",
                    methargs.len()
                ),
            );
        }
        let metharg0: String = methargs[0].clone();
        let metharg: String = metharg0.clone();

        let arg_btype = evalpart::get_basetype(part.ln_no, &metharg, true, false)?;
        if arg_btype.starts_with("str,8") {
            // okay
        } else if arg_btype.starts_with("str,16") {
            // okay
        } else if arg_btype == "slice,str" {
            // okay
        } else {
            return errmsg(
                part.ln_no,
                &format!("Unsupported vartype `{}`; expected a `str`.", arg_btype),
            );
        }

        check::variable(part.ln_no, &metharg)?;

        fname_arg = format!(".{metharg}");
    }

    match &outputs::get_platform()[..] {
        "c64" => {
            outputs::lines_main_push(&format!(
                "    setup__file .{} 'w' \"@0:{},S,W\"",
                varname, &fname_arg
            ));
            outputs::lines_main_push(&format!("    open__file .{}", varname));
        }
        "f256k" => {
            outputs::lines_main_push(&format!(
                "    setup__file .{} 'w' \"{}\"",
                varname, &fname_arg
            ));
            outputs::lines_main_push(&format!("    open__file .{}", varname));
        }
        "x16" => {
            outputs::mark_hidden_global_variable("    var__bool _file_error");
            outputs::mark_hidden_global_variable("    var__u8 _file_channel");
            outputs::mark_hidden_global_variable("    arr8__u8,13 _file_channels");
            outputs::mark_hidden_global_variable("    var__str8,110 _file_name_buf");
            builtins::mark_as_used("x16/get_free_file_channel");

            outputs::lines_main_push(&format!("    call _get_free_file_channel"));
            outputs::lines_main_push(&format!("    ifnot .._._file_error"));

            outputs::lines_main_push(&format!("        copy__str8 .._._file_name_buf \"@:\""));
            outputs::lines_main_push(&format!("        ifnot ._error"));

            match fname_as_str {
                Some(fname_str) => {
                    outputs::lines_main_push(&format!(
                        "            concat__str8 .._._file_name_buf {}",
                        &fname_str
                    ));
                }
                None => {
                    outputs::lines_main_push(&format!(
                        "            concat__str8 .._._file_name_buf {}",
                        &fname_arg
                    ));
                }
            }
            outputs::lines_main_push(&format!("            ifnot ._error"));
            outputs::lines_main_push(&format!(
                "                concat__str8 .._._file_name_buf \",S,W\""
            ));
            outputs::lines_main_push(&format!("                ifnot ._error"));

            outputs::lines_main_push(&format!(
                "                    setup__file .{} 'w' .._._file_channel .._._file_name_buf",
                varname,
            ));
            outputs::lines_main_push(&format!("                    open__file .{}", varname));
            outputs::lines_main_push(&format!("                endif"));
            outputs::lines_main_push(&format!("            endif"));
            outputs::lines_main_push(&format!("        endif"));
            outputs::lines_main_push(&format!("    else"));
            outputs::lines_main_push(&format!("        equals__bool_bool ._error true"));
            outputs::lines_main_push(&format!("    endif"));
        }
        _ => {
            return errmsg(part.ln_no, &format!("Unsupported platform."));
        }
    }
    outputs::lines_main_push("");
    return Ok(());
}

fn as_open(part: &LinePart, methname: &str, varname: &str) -> Result<(), VError> {
    let all_text: String = format!("{}{}", part.next, part.rem);
    let paren_ind: usize = all_text.find('(').unwrap();

    // we will need an `._error` var
    outputs::set_error_in_active_fn();

    let combined = all_text[paren_ind + 1..].to_string();

    let mut fname_arg: String;
    let mut fname_as_str: Option<String> = None;
    if combined.starts_with("\"") {
        fname_arg = fn_args::get_str_value_str(part.ln_no, &combined, false)?;
        fname_as_str = Some(fname_arg.clone());
        let fname_len = fname_arg.len();
        fname_arg = format!("{}", &fname_arg[1..fname_len - 1]);
    } else {
        let methargs = methods::get_method_args(&part)?;

        if methargs.len() != 1 {
            return errmsg(
                part.ln_no,
                &format!(
                    "Method `file.{methname}()` expects exactly one arguments; got {}.",
                    methargs.len()
                ),
            );
        }
        let metharg0: String = methargs[0].clone();
        let metharg: String = metharg0.clone();

        let arg_btype = evalpart::get_basetype(part.ln_no, &metharg, true, false)?;
        if arg_btype.starts_with("str,8") {
            // okay
        } else if arg_btype.starts_with("str,16") {
            // okay
        } else if arg_btype == "slice,str" {
            // okay
        } else {
            return errmsg(
                part.ln_no,
                &format!("Unsupported vartype `{}`; expected a `str`.", arg_btype),
            );
        }

        check::variable(part.ln_no, &metharg)?;

        fname_arg = format!(".{metharg}");
    }

    match &outputs::get_platform()[..] {
        "c64" => {
            outputs::lines_main_push(&format!(
                "    setup__file .{} 'r' \"@0:{},S,W\"",
                varname, &fname_arg
            ));
            outputs::lines_main_push(&format!("    open__file .{}", varname));
        }
        "f256k" => {
            outputs::lines_main_push(&format!(
                "    setup__file .{} 'r' \"{}\"",
                varname, &fname_arg
            ));
            outputs::lines_main_push(&format!("    open__file .{}", varname));
        }
        "x16" => {
            outputs::mark_hidden_global_variable("    var__bool _file_error");
            outputs::mark_hidden_global_variable("    var__u8 _file_channel");
            outputs::mark_hidden_global_variable("    arr8__u8,13 _file_channels");
            outputs::mark_hidden_global_variable("    var__str8,110 _file_name_buf");
            builtins::mark_as_used("x16/get_free_file_channel");

            outputs::lines_main_push(&format!("    call _get_free_file_channel"));
            outputs::lines_main_push(&format!("    ifnot .._._file_error"));

            outputs::lines_main_push(&format!("        copy__str8 .._._file_name_buf \"@:\""));
            outputs::lines_main_push(&format!("        ifnot ._error"));

            match fname_as_str {
                Some(fname_str) => {
                    outputs::lines_main_push(&format!(
                        "            concat__str8 .._._file_name_buf {}",
                        &fname_str
                    ));
                }
                None => {
                    outputs::lines_main_push(&format!(
                        "            concat__str8 .._._file_name_buf {}",
                        &fname_arg
                    ));
                }
            }
            outputs::lines_main_push(&format!("            ifnot ._error"));
            outputs::lines_main_push(&format!(
                "                concat__str8 .._._file_name_buf \",S,R\""
            ));
            outputs::lines_main_push(&format!("                ifnot ._error"));

            outputs::lines_main_push(&format!(
                "                    setup__file .{} 'r' .._._file_channel .._._file_name_buf",
                varname,
            ));
            outputs::lines_main_push(&format!("                    open__file .{}", varname));
            outputs::lines_main_push(&format!("                endif"));
            outputs::lines_main_push(&format!("            endif"));
            outputs::lines_main_push(&format!("        endif"));
            outputs::lines_main_push(&format!("    else"));
            outputs::lines_main_push(&format!("        equals__bool_bool ._error true"));
            outputs::lines_main_push(&format!("    endif"));
        }
        _ => {
            return errmsg(part.ln_no, &format!("Unsupported platform."));
        }
    }
    outputs::lines_main_push("");
    return Ok(());
}

fn as_read(
    part: &LinePart,
    methname: &str,
    varname: &str,
    lhs_vars: Option<Vec<String>>,
) -> Result<(), VError> {
    let ln_no = part.ln_no;
    // we will need an `._error` var
    outputs::set_error_in_active_fn();

    let ret_str: String = match lhs_vars {
        Some(vars) => {
            let n_vars = vars.len();
            if n_vars == 1 {
                vars[0].clone()
            } else {
                return errmsg(
                    ln_no,
                    &format!("Expected exactly 1 return value; got {}.", n_vars),
                );
            }
        }
        None => {
            return errmsg(
                ln_no,
                &format!("This method returns a value but there is none to receive it."),
            );
        }
    };
    check::variable_is_of_type(ln_no, &ret_str, "str")?;
    let ret_str_res = fn_args::resolve_varname(&ret_str);

    let methargs = methods::get_method_args(&part)?;

    if methargs.len() != 1 {
        return errmsg(
            part.ln_no,
            &format!(
                "Method `file.{methname}()` expects exactly one argument; got {}.",
                methargs.len()
            ),
        );
    }
    let metharg0: String = methargs[0].clone();
    let metharg: String = metharg0.clone();

    evalpart::check(ln_no, &metharg)?;

    let metharg_res = fn_args::resolve_varname(&metharg);
    //
    let metharg_type = evalpart::get_basetype(ln_no, &metharg, true, true);
    match metharg_type {
        Ok(vtype) => {
            if vtype == "u16" || vtype == "u16:ptr" {
            } else {
                return errmsg(
                    part.ln_no,
                    &format!(
                        "Incorrect value for `n_chars`; expected a `u16`; got `{}`.",
                        vtype,
                    ),
                );
            }
        }
        Err(_) => {
            if fn_args::is_type_u16(ln_no, &metharg, true) {
            } else {
                _ = errmsg(
                    ln_no,
                    &format!(
                        "Undeclared-variable/Unsupported-value `{}`; expected a u16.",
                        &metharg
                    ),
                );
                return Err(VError::Handled);
            }
        }
    }

    outputs::lines_main_push(&format!("    setin__file .{varname}"));
    outputs::lines_main_push(&format!("    ifnot ._error"));
    outputs::lines_main_push(&format!("        read {ret_str_res} {metharg_res}"));
    outputs::lines_main_push(&format!("    endif"));
    outputs::lines_main_push(&format!("    setin__default"));
    outputs::lines_main_push(&format!(""));
    return Ok(());
}

fn as_read_ln(
    part: &LinePart,
    meth_name: &str,
    var_name: &str,
    lhs_vars: Option<Vec<String>>,
) -> Result<(), VError> {
    let ln_no = part.ln_no;
    // we will need an `._error` var
    outputs::set_error_in_active_fn();

    let ret_str: String = match lhs_vars {
        Some(vars) => {
            let n_vars = vars.len();
            if n_vars == 1 {
                vars[0].clone()
            } else {
                return errmsg(
                    ln_no,
                    &format!("Expected exactly 1 return value; got {}.", n_vars),
                );
            }
        }
        None => {
            return errmsg(
                ln_no,
                &format!("This method returns a value but there is none to receive it."),
            );
        }
    };
    check::variable_is_of_type(ln_no, &ret_str, "str")?;
    let ret_str_res = fn_args::resolve_varname(&ret_str);

    outputs::lines_main_push(&format!("    setin__file .{var_name}"));
    outputs::lines_main_push(&format!("    ifnot ._error"));
    outputs::lines_main_push(&format!("        readln {ret_str_res}"));
    outputs::lines_main_push(&format!("    endif"));
    outputs::lines_main_push(&format!("    setin__default"));
    outputs::lines_main_push(&format!(""));
    return Ok(());
}

fn as_readchar(_part: &LinePart, methname: &str, varname: &str) -> Result<(), VError> {
    // we will need an `._error` var
    outputs::set_error_in_active_fn();

    let retval: String = format!("_{methname}__ret_0");
    outputs::mark_temptype_in_active_fn(&format!("var__char {retval}"));

    outputs::lines_main_push(&format!("    setin__file .{varname}"));
    outputs::lines_main_push(&format!("    ifnot ._error"));
    outputs::lines_main_push(&format!("        readchar .{retval}"));
    outputs::lines_main_push(&format!("    endif"));
    outputs::lines_main_push(&format!("    setin__default"));
    outputs::lines_main_push(&format!(""));
    return Ok(());
}

pub fn now(part: LinePart, line: &str, lhs_vars: Option<Vec<String>>) -> Result<(), VError> {
    let methname = methods::get_method_name(&part, false)?;
    let varname = methods::get_variable_name(&part, false)?;

    check::variable(part.ln_no, &varname)?;

    // Check if this method is one that can fail
    let method_may_fail = methods::get_method_may_fail(&part)?;

    // Check for a valid line terminator. `;/?`
    let ln_term: String = match line_part::get_line_terminator(line) {
        Some(t) => t,
        None => {
            return errmsg(
                part.ln_no,
                &format!("Statements must end with a terminator; generally a `;`."),
            );
        }
    };

    if method_may_fail {
        if !ln_term.starts_with("?") {
            return errmsg(
                part.ln_no,
                &format!("This statement may-fail; must use a `?-type` terminator."),
            );
        }
        match &ln_term[..] {
            "?" => {}
            "?^" => {}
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
                return errmsg(
                    part.ln_no,
                    &format!("Unhandled may-fail terminator `{}`.", ln_term),
                );
            }
        }
    } else {
        if !ln_term.starts_with(";") {
            return errmsg(
                part.ln_no,
                &format!("This statement can't fail; must use a `;` terminator."),
            );
        }
    }

    match &methname[..] {
        "close" => {
            // we will need an `._error` var
            outputs::set_error_in_active_fn();

            outputs::lines_main_push(&format!("    close__file .{}", varname));
            outputs::lines_main_push("");
        }
        "create" => {
            return as_create(&part, &methname, &varname);
        }
        "open" => {
            return as_open(&part, &methname, &varname);
        }
        "readchar" => {
            return as_readchar(&part, &methname, &varname);
        }
        "read" => {
            return as_read(&part, &methname, &varname, lhs_vars);
        }
        "readln" => {
            return as_read_ln(&part, &methname, &varname, lhs_vars);
        }
        "writeln" => {
            // we will need an `._error` var
            outputs::set_error_in_active_fn();

            return process_println::now(part, line, Some("writeln".to_string()));
        }
        _ => {
            return errmsg(
                part.ln_no,
                &format!("Unsupported method `{}` for type file.", methname),
            );
        }
    }
    return Ok(());
}
