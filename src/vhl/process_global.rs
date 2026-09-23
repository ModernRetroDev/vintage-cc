use crate::vhl::outputs;

use crate::vhl::errmsg::errmsg;
use crate::vhl::errmsg::VError;
use crate::vhl::line_part::LinePart;

fn globalblk_name_is_valid(blkname: &str) -> bool {
    let mut ctr: u8 = 0;
    let mut uscored: bool = false;

    if blkname == "" {
        return true;
    }

    for c in blkname.chars() {
        if ctr == 0 {
            if c == '_' || c.is_digit(10) {
                return false;
            }
            ctr += 1;
            continue;
        }

        if c == '_' {
            if uscored {
                return false;
            }
            uscored = true;
        } else if c.is_digit(10) {
        } else {
            uscored = false;
        }

        ctr += 1;
    }

    return true;
}

pub fn now(part: LinePart, _line: &str) -> Result<(), VError> {
    let globalblk_name: String;
    let globalblk_name_raw = part.get_next()?.next;

    if globalblk_name_raw == "{" {
        globalblk_name = "_".to_string();
    } else {
        globalblk_name = globalblk_name_raw.clone();
    }

    //------------------------------------------------------------------------//
    // Make sure we aren't attempting to redefine a def block.                //
    //------------------------------------------------------------------------//
    if outputs::globalblk_is_defined(&globalblk_name) {
        if globalblk_name == "_" {
            return errmsg(
                part.ln_no,
                &format!("Attempted redefintion of unlabeled `global` block."),
            );
        } else {
            return errmsg(
                part.ln_no,
                &format!(
                    "Attempted redefintion of `global` block `{}`.",
                    globalblk_name
                ),
            );
        }
    }

    //------------------------------------------------------------------------//
    // Make sure that the def block was given a valid name.                   //
    //------------------------------------------------------------------------//
    if globalblk_name == "_" {
    } else if !globalblk_name_is_valid(&globalblk_name) {
        return errmsg(
            part.ln_no,
            &format!(
                "Invalid name `{}` provided for `global` block.",
                globalblk_name
            ),
        );
    }

    outputs::set_active_globalblk(&globalblk_name, part.ln_no);

    return Ok(());
}
