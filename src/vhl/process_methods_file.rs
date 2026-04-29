use crate::vhl::outputs;

use crate::vhl::errmsg::errmsg;
use crate::vhl::line_part::LinePart;
use crate::vhl::methods;
use crate::vhl::process_println;


pub fn init() {
    methods::declare_prototype("file", "close", "",
        // arg_names
        vec!(),
        // arg_types
        vec!(),
        // arg_is_opt
        vec!(),
        // ret_types
        vec!(),
        // may_fail
        true,
    );
    methods::declare_prototype("file", "create", "",
        // arg_names
        vec!("filename".to_string()),
        // arg_types
        vec!("str8".to_string()),
        // arg_is_opt
        vec!(false),
        // ret_types
        vec!(),
        // may_fail
        true,
    );
}

fn get_string_arg(line: &str, _ln_no: u64, start: usize) -> Option<String> {
    let mut escaped:    bool   = false;
    let mut expect_var: bool   = false;
    let mut is_first:   bool   = true;
    let mut str_arg:    String = "".to_string();

    for c in line[start..].chars() {
        if is_first {
            if c != '"' {
                expect_var = true;
                break;
            }
            str_arg.push(c);
            is_first = false;
            continue;
        }
        if escaped {
            str_arg.push('\\');
            str_arg.push(c);
            escaped = false;
            continue;
        }

        if c == '\\' {
            escaped = true;
            continue;
        } else if c == '"' {
            str_arg.push(c);
            return Some(str_arg);
        } else {
            str_arg.push(c);
        }
    }

    if expect_var {
        for c in line[start..].chars() {
            let var_stop: bool;
            match c {
                ' '  => { var_stop = true; },
                ','  => { var_stop = true; },
                ')'  => { var_stop = true; },
                '\t' => { var_stop = true; },
                _    => { var_stop = false },
            }
            if var_stop {
                return Some(str_arg);
            }

            if escaped {
                str_arg.push('\\');
                str_arg.push(c);
                escaped = false;
                continue;
            }

            if c == '\\' {
                escaped = true;
                continue;
            } else if c == '"' {
                str_arg.push(c);
                return Some(str_arg);
            } else {
                str_arg.push(c);
            }
        }
    }

    return None
}

pub fn now(part: LinePart, line: &str) -> bool {
    let methname: String = match methods::get_method_name(&part) {
        Some(m) => m,
        None    => {
            errmsg(part.ln_no, &format!(
                "Unable to get method name from method call."));
            return true;
        }
    };
    let varname: String = match methods::get_variable_name(&part) {
        Some(v) => v,
        None    => {
            errmsg(part.ln_no, &format!(
                "Unable to get variable name from method call."));
            return true;
        }
    };

    match &methname[..] {
        "close" => {
            outputs::lines_main_push(
                &format!("    close__file .{}", varname));
        },
        "create" => {
            let all_text: String = format!("{}{}", part.next, part.rem);
            let paren_ind: usize = all_text.find('(').unwrap();
            let fname_arg: String;

            match get_string_arg(&all_text, part.ln_no, paren_ind+1) {
                Some(str_arg) => {
                    fname_arg = str_arg.clone();
                },
                None => {
                    errmsg(part.ln_no, &format!(
                        "Failed to get leading string argument."));
                    return true;
                }
            }

            if fname_arg.starts_with("\"") {
                outputs::lines_main_push(&format!("    # {}", line.trim()));
                match &outputs::get_platform()[..] {
                    "c64" => {
                        let fname_len = fname_arg.len();
                        outputs::lines_main_push(
                            &format!("    setup__file .{} 'w' \"@0:{},S,W\"", 
                                varname, &fname_arg[1..fname_len-1]));
                    },
                    "f256k" => {
                        outputs::lines_main_push(
                            &format!("    setup__file .{} 'w' \"{}", 
                                varname, &fname_arg[1..]));
                    },
                    "x16" => {
                        outputs::lines_main_push(
                            &format!("    setup__file .{} 'w' \"@:{}", 
                                varname, &fname_arg[1..]));
                    },
                    _ => {
                        errmsg(part.ln_no, &format!(
                            "Unsupported platform."));
                        return true;
                    }
                }
                outputs::lines_main_push(
                    &format!("    open__file .{}", varname));
                outputs::lines_main_push("");
            } else {
                println!(
                    "TODO: ln:{} file.{}() Load file from string argument.",
                    part.ln_no, methname);
                return true;
            }
        },
        "writeln" => {
            return process_println::now(part, line, Some("writeln".to_string()));
        },
        _ => {
            errmsg(part.ln_no, &format!(
                "Unsupported method `{}` for type file.", methname));
            return true;
        }
    }
    return false;
}

