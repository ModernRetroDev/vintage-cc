use crate::vll::outputs;

use crate::vll::line_part::LinePart;

use crate::vll::errmsg::errmsg;
use crate::vll::errmsg::VError;

pub fn now(part: LinePart) -> Result<(), VError> {
    let mut ifblk_else: String;
    let mut ifblk_out: String;
    let mut rep_ctr: u8 = 0;
    let rep_num: u8;
    let rep_str = part.get_next().next;

    if rep_str.len() > 0 {
        rep_num = match rep_str.parse::<u8>() {
            Ok(val) => val,
            Err(_) => {
                return errmsg(
                    part.ln_no,
                    &format!("`endif` with invalid repetition of `{}`.", rep_str),
                );
            }
        };
    } else {
        rep_num = 1;
    }

    while rep_ctr < rep_num {
        rep_ctr += 1;

        match outputs::ifblocks_pop() {
            Some(ifblk_name) => {
                ifblk_else = format!("{}_else", &ifblk_name);
                ifblk_out = format!("{}_out", &ifblk_name);

                outputs::mainfn_append("   ; endif");
                if !outputs::ifblock_has_else(&ifblk_name) {
                    outputs::mainfn_append(&format!("{}:", ifblk_else));
                }
                outputs::mainfn_append(&format!("{}:", ifblk_out));
                outputs::mainfn_append("");
            }
            None => {
                return errmsg(part.ln_no, "`endif` found without corresponding `if`.");
            }
        }
    }

    return Ok(());
}
