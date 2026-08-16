use crate::vhl::outputs;

use crate::vhl::errmsg::errmsg;
use crate::vhl::errmsg::VError;
use crate::vhl::line_part::LinePart;

pub fn now(part: LinePart) -> Result<(), VError> {
    let next: LinePart;

    next = part.clone();
    if next.next != "continue;" {
        return errmsg(
            part.ln_no,
            &format!("Expected `continue` got `{}`.", next.next),
        );
    }

    //------------------------------------------------------------------------//
    // Make sure that we are within at least one loop construct.              //
    //------------------------------------------------------------------------//
    if !outputs::blktypes_has_loop() {
        return errmsg(
            part.ln_no,
            &format!("Keyword `continue` can not be used outside of a loop."),
        );
    }

    outputs::lines_main_push(&format!("    # continue {}", part.rem));
    outputs::lines_main_push("    continue");
    outputs::lines_main_push("");

    return Ok(());
}
