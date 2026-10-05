use crate::vll::outputs;

use crate::vll::line_part::LinePart;

use crate::vll::errmsg::errmsg;
use crate::vll::errmsg::VError;

pub fn now(part: LinePart) -> Result<(), VError> {
    let fn_name = part.get_next().next;

    // make sure that the named function exists
    if !outputs::fn_is_defined(&fn_name) {
        return errmsg(
            part.ln_no,
            &format!("Named function `{}` is not defined.", fn_name),
        );
    }

    outputs::mainfn_append(&format!("   ; call {}", fn_name));
    outputs::mainfn_append(&format!("   jsr fn_{}", fn_name));
    outputs::mainfn_append("");

    return Ok(());
}
