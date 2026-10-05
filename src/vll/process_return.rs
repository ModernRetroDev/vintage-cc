use crate::vll::outputs;

use crate::vll::line_part::LinePart;

use crate::vll::errmsg::errmsg;
use crate::vll::errmsg::VError;

pub fn now(part: LinePart) -> Result<(), VError> {
    let globname: String;

    if part.next != "return" {
        return errmsg(
            part.ln_no,
            &format!("Expected `return`; got `{}`.", part.next),
        );
    }

    globname = format!("out_fn_{}", outputs::get_active_fn());

    outputs::mainfn_append(&format!("   ; return"));
    outputs::mainfn_append(&format!("   jmp {}", globname));

    return Ok(());
}
