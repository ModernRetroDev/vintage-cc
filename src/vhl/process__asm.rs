use crate::vhl::outputs;

use crate::vhl::errmsg::errmsg;
use crate::vhl::errmsg::VError;
use crate::vhl::line_part::LinePart;

fn get_first_str_arg(line: &str, ln_no: u64) -> Result<String, VError> {
    let mut next: String = "".to_string();
    let mut skip: bool = true;
    let mut first: bool = true;
    let mut in_str: bool = true;

    let trimmed = line.trim();

    for c in trimmed.chars() {
        if skip {
            if c == ' ' {
                continue;
            }
            if c.is_ascii_alphabetic() || c.is_ascii_digit() || c == '_' {
                continue;
            }
            if c == '(' {
                skip = false;
                first = true;
                continue;
            } else {
                _ = errmsg(ln_no, "Unable to extract assembly string.");
                return Err(VError::Handled);
            }
        }
        if first {
            // make sure the string starts with a double quote mark.
            if c != '"' {
                _ = errmsg(ln_no, "Unable to extract assembly string.");
                return Err(VError::Handled);
            }
            first = false;
            in_str = true;
            next.push(c);
        } else if in_str {
            // continue reading till the second double quote mark.
            next.push(c);
            if c == '"' {
                // in_str = false;
                break;
            }
        } else {
            next.push(c);
        }
    }

    return Ok(next);
}

fn as_simple(line: &str, ln_no: u64) -> Result<(), VError> {
    let value_str: String;

    value_str = get_first_str_arg(line, ln_no)?;

    outputs::lines_main_push(&format!("    lang_asm {}", value_str));

    return Ok(());
}

fn is_simple_line(line: &str, ln_no: u64) -> bool {
    let value_str: String;

    match get_first_str_arg(line, ln_no) {
        Ok(next_part) => {
            // println!("next_part = `{}`", next_part);
            value_str = next_part.clone();
        }
        Err(_) => {
            return false;
        }
    }

    match value_str.find("{}") {
        Some(_) => {
            return false;
        }
        None => {
            return true;
        }
    }
}

pub fn now(part: LinePart, line: &str) -> Result<(), VError> {
    if is_simple_line(&line, part.ln_no) {
        return as_simple(&line, part.ln_no);
    } else {
        return errmsg(
            part.ln_no,
            &format!("LANG_ASM: Unhandled function variant."),
        );
    }
}
