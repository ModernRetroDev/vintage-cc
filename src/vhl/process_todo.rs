use crate::vhl::check;
use crate::vhl::outputs;

use crate::vhl::errmsg::VError;
use crate::vhl::line_part::LinePart;

pub fn now(part: LinePart, line: &str) -> Result<(), VError> {
    // Check for a valid line terminator. `;/?`
    check::line_termination(false, line, part.ln_no)?;

    outputs::lines_main_push(&format!("    # {}", line.trim()));

    outputs::set_can_term_in_active_fn();
    outputs::set_on_fail_terminate(9);
    outputs::handle_terminate_now(outputs::get_project_debug(), 9, "Unimplemented Code");

    return Ok(());
}
