use crate::vll::outputs;

use crate::vll::line_part::LinePart;

use crate::vll::errmsg::errmsg;
use crate::vll::errmsg::VError;

pub fn now(part: LinePart) -> Result<(), VError> {
    let loopblk_lbl: String;

    match outputs::loopblocks_peek() {
        Some(loopblk_name) => {
            loopblk_lbl = loopblk_name.to_string();

            outputs::mainfn_append("   ; continue");
            outputs::mainfn_append(&format!("   jmp {}", loopblk_lbl));
        }
        None => {
            return errmsg(part.ln_no, "`continue` found outside of a `loop` block.");
        }
    }

    return Ok(());
}
