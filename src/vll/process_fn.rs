use crate::vll::outputs;

use crate::vll::line_part::LinePart;

use crate::vll::errmsg::VError;

pub fn now(part: LinePart) -> Result<(), VError> {
    let fn_name = part.get_next().next;

    outputs::set_active_fn(&fn_name);

    return Ok(());
}
