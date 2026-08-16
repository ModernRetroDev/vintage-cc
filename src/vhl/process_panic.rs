use crate::vhl::line_part;
use crate::vhl::outputs;

use crate::vhl::errmsg::errmsg;
use crate::vhl::errmsg::VError;
use crate::vhl::line_part::LinePart;

fn load_panic_msg(part: LinePart) -> Result<String, VError> {
    //----------------------------------------------------------------//
    // Walk through the line finding the start and end quote location //
    //----------------------------------------------------------------//
    let mut escaped_char: bool = false;
    let mut start_copy: bool = true;
    let mut copy_chars: bool = false;
    let mut value_str: String = "".to_string();

    if part.next == "panic;" {
        return Ok("".to_string());
    }

    for c in part.rem.chars() {
        if start_copy {
            if c == '"' {
                copy_chars = true;
                start_copy = false;
                continue;
            }
        } else {
            if !escaped_char {
                match c {
                    '\\' => {
                        escaped_char = true;
                    }
                    '"' => {
                        // end of the string
                        break;
                    }
                    _ => {}
                }
                if c == '\\' {
                    escaped_char = true;
                }
            }
        }

        if copy_chars {
            value_str.push(c)
        }
    }

    return Ok(value_str);
}

pub fn now(part: LinePart, line: &str) -> Result<(), VError> {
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
    if ln_term != ";" {
        return errmsg(
            part.ln_no,
            &format!("This statement can't recoverably fail; must use a `;` terminator."),
        );
    }

    outputs::lines_main_push(&format!("    # {}", line.trim()));

    let panic_msg = load_panic_msg(part)?;

    outputs::set_can_term_in_active_fn();
    outputs::set_on_fail_terminate(9);
    outputs::handle_terminate_now(true, 9, &panic_msg);

    return Ok(());
}
