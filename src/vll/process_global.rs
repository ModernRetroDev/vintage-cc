use crate::vll::outputs;

use crate::vll::line_part::LinePart;

pub fn now(part: LinePart) -> bool {
    let global_blk_name = part.get_next().next;

    outputs::set_active_global_blk(&global_blk_name);

    return false;
}
