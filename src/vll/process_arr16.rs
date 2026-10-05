use crate::vll::outputs;

use crate::vll::line_part::LinePart;

use crate::vll::errmsg::errmsg;
use crate::vll::errmsg::VError;

fn as_type_u8(part: LinePart) -> Result<(), VError> {
    let globname: String;
    let len_sz: usize;
    let arr16_decl = part.next.clone();
    let varname = part.get_next().next;
    let subsequent = part.get_next().get_next();
    let init_len: u16;
    let mut u8_bytes: Vec<u8> = Vec::new();

    globname = format!("arr16__{}__{}", outputs::get_active_block(), varname);

    // `arr16__u8,` <- clip off first 10 chars
    let len_str = &arr16_decl[10..];
    match len_str.parse::<usize>() {
        Ok(sz) => {
            len_sz = sz;
        }
        Err(_) => {
            return errmsg(
                part.ln_no,
                &format!("arr16__u8 provided invalid length `{}`.", len_str),
            );
        }
    }
    if len_sz > 0xFFFF {
        return errmsg(
            part.ln_no,
            &format!(
                "arr16__u8 with excessive length (i.e., > 0xFFFF); got `{}`.",
                len_str
            ),
        );
    }

    if subsequent.next != "=" {
        init_len = 0;
        for _ in 0..len_sz {
            u8_bytes.push(0);
        }
    } else {
        init_len = len_sz as u16;
        let values = subsequent.get_next().next;
        let values_split = values.split(',');
        for value_str in values_split {
            match value_str.parse::<u8>() {
                Ok(value) => {
                    u8_bytes.push(value);
                }
                Err(_) => {
                    return errmsg(
                        part.ln_no,
                        &format!("arr16__u8 invalid value provided `{}`.", value_str),
                    );
                }
            }
        }
        if u8_bytes.len() != len_sz {
            return errmsg(
                part.ln_no,
                &format!(
                    "arr16__u8 value length mismatch; expected `{}` values, got `{}`.",
                    len_sz,
                    u8_bytes.len()
                ),
            );
        }
    }

    outputs::set_arr16_index(&globname);
    outputs::arr16names_append(&globname);
    outputs::arr16types_append("u8");
    outputs::arr16values_append(u8_bytes);
    outputs::arr16len0_append(init_len);

    return Ok(());
}

pub fn now(part: LinePart) -> Result<(), VError> {
    let active_fn: String;

    active_fn = outputs::get_active_fn();
    if active_fn.len() == 0 {
        return errmsg(part.ln_no, "arr16 set outside of function.");
    }

    if part.next.starts_with("arr16__u8,") {
        return as_type_u8(part);
    } else {
        return errmsg(
            part.ln_no,
            &format!("Unhandled builtin function variant `{}`.", part.next),
        );
    }
}
