use crate::vll::get;
use crate::vll::outputs;

use crate::vll::line_part::LinePart;

use crate::vll::errmsg::VError;

pub fn now(_part: LinePart) -> Result<(), VError> {
    let loopblk_name: String;

    loopblk_name = get::unique_loopblk_name();

    outputs::loopblocks_push(&loopblk_name);

    outputs::mainfn_append("   ; loop");
    outputs::mainfn_append(&format!("{}:", loopblk_name));

    return Ok(());
}
