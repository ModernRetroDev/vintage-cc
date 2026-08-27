use crate::vhl::fn_args;
use crate::vhl::line_part;
use crate::vhl::outputs;

use crate::vhl::errmsg::errmsg;
use crate::vhl::errmsg::VError;
use crate::vhl::line_part::LinePart;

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

    let str_part = part.get_next_str()?;
    let mut panic_msg = fn_args::get_str_value_str(part.ln_no, &str_part.next, false)?;
    if panic_msg.starts_with("\"") {
        let msg_len = panic_msg.len();
        panic_msg = panic_msg[1..msg_len - 1].to_string();
    }

    outputs::set_can_term_in_active_fn();
    outputs::set_on_fail_terminate(9);
    outputs::handle_terminate_now(true, 9, &panic_msg);

    return Ok(());
}
