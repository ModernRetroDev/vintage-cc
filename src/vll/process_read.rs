use crate::vll::builtins;
use crate::vll::check;
use crate::vll::get;
use crate::vll::outputs;

use crate::vll::line_part::LinePart;

use crate::vll::errmsg::errmsg;
use crate::vll::errmsg::VError;

pub fn now(part: LinePart) -> Result<(), VError> {
    let str_var = part.get_next().next;
    let str_var_part = part.get_next();
    let str_var_res: String;
    let n_bytes = str_var_part.get_next().next;
    let n_bytes_part = str_var_part.get_next();
    let n_bytes_res: String;

    builtins::mark_as_used(&part.next);

    check::is_varname(str_var_part)?;
    str_var_res = get::var_fullname(&str_var);

    //------------------------------------------------------------------------//
    // Extract the variable name                                              //
    //------------------------------------------------------------------------//
    let var_type = outputs::get_vartype(&str_var_res).unwrap();
    if var_type == "str8" || var_type == "str16" {
        // these are okay
    } else {
        return errmsg(
            part.ln_no,
            &format!(
                "Expected a `str` type; got `{}`, which is type `{}`",
                str_var, var_type
            ),
        );
    }

    let err_var_res = get::errvar_fullname();

    if n_bytes_part.is_varname() {
        n_bytes_res = get::var_fullname(&n_bytes);

        match outputs::get_vartype(&n_bytes_res) {
            Some(vtype) => {
                if vtype != "u16" {
                    return errmsg(
                        part.ln_no,
                        &format!(
                            "Expected a u16 type; got `{}`, which is type `{}`",
                            n_bytes, vtype
                        ),
                    );
                }
            }
            None => {}
        }

        outputs::mainfn_append(&format!("   lda #<{n_bytes_res}"));
        outputs::mainfn_append("   sta r0");
        outputs::mainfn_append(&format!("   lda #>{n_bytes_res}"));
        outputs::mainfn_append("   sta r0+1");
    } else {
        let n_bytes_val = n_bytes.parse::<i64>().unwrap();
        if n_bytes_val <= 0xFF {
            outputs::mainfn_append(&format!("   lda #{n_bytes}"));
            outputs::mainfn_append("   sta r0");
            outputs::mainfn_append(&format!("   lda #0"));
            outputs::mainfn_append("   sta r0+1");
        } else if n_bytes_val <= 0xFFFF {
            outputs::mainfn_append(&format!("   lda #<{n_bytes}"));
            outputs::mainfn_append("   sta r0");
            outputs::mainfn_append(&format!("   lda #>{n_bytes}"));
            outputs::mainfn_append("   sta r0+1");
        } else {
            return errmsg(
                part.ln_no,
                &format!("Read arg `n_bytes` value `{}` exceeds u16 bounds.", n_bytes),
            );
        }
    }

    outputs::mainfn_append(&format!("   ; read {} {}", str_var, n_bytes));

    outputs::mainfn_append(&format!("   lda #<{}", str_var_res));
    outputs::mainfn_append("   sta ZP_PTR_1");
    outputs::mainfn_append(&format!("   lda #>{}", str_var_res));
    outputs::mainfn_append("   sta ZP_PTR_1+1");
    outputs::mainfn_append("   jsr _read");
    outputs::mainfn_append(&format!("   sta {err_var_res}"));
    outputs::mainfn_append("");

    return Ok(());
}
