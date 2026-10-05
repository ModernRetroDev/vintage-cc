use crate::vll::outputs;

use crate::vll::line_part::LinePart;

use crate::vll::errmsg::errmsg;
use crate::vll::errmsg::VError;

pub fn now(part: LinePart) -> Result<(), VError> {
    let loopblk_out: String;

    match outputs::loopblocks_pop() {
        Some(loopblk_name) => {
            loopblk_out = format!("{}_out", &loopblk_name);

            outputs::mainfn_append("   ; endloop");
            outputs::mainfn_append(&format!("   jmp {}", loopblk_name));
            outputs::mainfn_append(&format!("{}:", loopblk_out));
        }
        None => {
            return errmsg(part.ln_no, "`endloop` found without corresponding `loop`.");
        }
    }

    return Ok(());
}
