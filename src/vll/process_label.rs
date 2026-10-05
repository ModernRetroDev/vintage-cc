use crate::vll::outputs;

use crate::vll::line_part::LinePart;

use crate::vll::errmsg::errmsg;
use crate::vll::errmsg::VError;

pub fn now(part: LinePart) -> Result<(), VError> {
    let active_fn: String;
    let globname: String;
    let labelname: String;

    active_fn = outputs::get_active_fn();
    if active_fn.len() == 0 {
        return errmsg(part.ln_no, "label set outside of function.");
    }

    labelname = part.get_next().next;

    globname = format!("label__{}__{}", outputs::get_active_fn(), labelname);

    outputs::mainfn_append(&format!("   ; label {}", labelname));
    outputs::mainfn_append(&format!("{}:", globname));
    outputs::mainfn_append("");
    return Ok(());
}
