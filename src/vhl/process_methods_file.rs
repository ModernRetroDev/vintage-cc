use crate::vhl::check;
use crate::vhl::fn_args;
use crate::vhl::outputs;

use crate::vhl::errmsg::errmsg;
use crate::vhl::errmsg::VError;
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
        vec![methods::new_proto_arg("filename", "str8", false, false)],
        // ret_vals
        vec![],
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
            methods::new_proto_arg("filename", "str8", false, true),
            methods::new_proto_arg("filename", "**", false, true),
        ],
        // ret_vals
        vec![],
    );
}

pub fn now(part: LinePart, line: &str) -> Result<(), VError> {
    let methname = methods::get_method_name(&part, false)?;
    let varname = methods::get_variable_name(&part, false)?;

    check::variable(part.ln_no, &varname)?;

    match &methname[..] {
        "close" => {
            // we will need an `._error` var
            outputs::set_error_in_active_fn();

            outputs::lines_main_push(&format!("    # {} {}", part.next, part.rem));
            outputs::lines_main_push(&format!("    close__file .{}", varname));
            outputs::lines_main_push("");
        }
        "create" => {
            let all_text: String = format!("{}{}", part.next, part.rem);
            let paren_ind: usize = all_text.find('(').unwrap();

            // we will need an `._error` var
            outputs::set_error_in_active_fn();

            let combined = all_text[paren_ind + 1..].to_string();
            let fname_arg = fn_args::get_str_value_str(part.ln_no, &combined, false)?;

            if fname_arg.starts_with("\"") {
                outputs::lines_main_push(&format!("    # {}", line.trim()));
                match &outputs::get_platform()[..] {
                    "c64" => {
                        let fname_len = fname_arg.len();
                        outputs::lines_main_push(&format!(
                            "    setup__file .{} 'w' \"@0:{},S,W\"",
                            varname,
                            &fname_arg[1..fname_len - 1]
                        ));
                    }
                    "f256k" => {
                        outputs::lines_main_push(&format!(
                            "    setup__file .{} 'w' \"{}",
                            varname,
                            &fname_arg[1..]
                        ));
                    }
                    "x16" => {
                        outputs::lines_main_push(&format!(
                            "    setup__file .{} 'w' \"@:{}",
                            varname,
                            &fname_arg[1..]
                        ));
                    }
                    _ => {
                        return errmsg(part.ln_no, &format!("Unsupported platform."));
                    }
                }
                outputs::lines_main_push(&format!("    open__file .{}", varname));
                outputs::lines_main_push("");
            } else {
                println!(
                    "TODO: ln:{} file.{}() Load file from string argument.",
                    part.ln_no, methname
                );
                return Err(crate::vhl::errmsg::VError::Skipping);
            }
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
