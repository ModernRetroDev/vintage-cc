use crate::vll::outputs;

use crate::vll::line_part::LinePart;

use crate::vll::errmsg::VError;

pub fn now(part: LinePart) -> Result<(), VError> {
    let global_blk_name = part.get_next().next;

    outputs::set_active_global_blk(&global_blk_name);

    return Ok(());
}
