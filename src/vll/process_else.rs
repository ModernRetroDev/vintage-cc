use crate::vll::outputs;

use crate::vll::line_part::LinePart;

use crate::vll::errmsg::errmsg;
use crate::vll::errmsg::VError;

pub fn now(part: LinePart) -> Result<(), VError> {
    let ifblk_else: String;
    let ifblk_out: String;

    match outputs::ifblocks_peek() {
        Some(ifblk_name) => {
            if outputs::ifblock_has_else(&ifblk_name) {
                return errmsg(part.ln_no, "Second `else` found within an `if` block.");
            }

            outputs::ifblock_set_else(&ifblk_name);
            ifblk_else = format!("{}_else", &ifblk_name);
            ifblk_out = format!("{}_out", &ifblk_name);

            outputs::mainfn_append("   ; endif (skip to out)");
            outputs::mainfn_append(&format!("   jmp {}", ifblk_out));
            outputs::mainfn_append("");
            outputs::mainfn_append(&format!("{}:", ifblk_else));
        }
        None => {
            return errmsg(part.ln_no, "`else` found outside of an `if` block.");
        }
    }

    return Ok(());
}
