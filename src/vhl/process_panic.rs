use crate::vhl::check;
use crate::vhl::fn_args;
use crate::vhl::outputs;

use crate::vhl::errmsg::VError;
use crate::vhl::line_part::LinePart;

pub fn now(part: LinePart, line: &str) -> Result<(), VError> {
    // Check for a valid line terminator. `;/?`
    check::line_termination(false, line, part.ln_no)?;

    outputs::lines_main_push(&format!("    # {}", line.trim()));

    let panic_msg: String = match part.next == "panic;" {
        true => "".to_string(),
        false => {
            let str_part = part.get_next_str()?;
            let mut msg = fn_args::get_str_value_str(part.ln_no, &str_part.next, false)?;
            if msg.starts_with("\"") {
                let msg_len = msg.len();
                msg = msg[1..msg_len - 1].to_string();
            }
            msg
        }
    };

    outputs::set_can_term_in_active_fn();
    outputs::set_on_fail_terminate(9);
    outputs::handle_terminate_now(outputs::get_project_debug(), 9, &panic_msg);

    return Ok(());
}
