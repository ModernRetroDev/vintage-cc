use crate::vll::builtins;
use crate::vll::get;
use crate::vll::outputs;

use crate::vll::line_part::LinePart;
use crate::vll::str_literals;

use crate::vll::errmsg::errmsg;
use crate::vll::errmsg::VError;

fn as_type_arr8(_part: LinePart) -> Result<(), VError> {
    todo!();
}

fn as_type_arr16(_part: LinePart) -> Result<(), VError> {
    todo!();
}

fn as_type_str8(part: LinePart) -> Result<(), VError> {
    let dst_str = part.get_next().next;
    let dst_str_part = part.get_next();
    let src_str = dst_str_part.get_next().next;
    let src_str_part = dst_str_part.get_next();
    let dst_str_res: String;
    let src_str_res: String;

    //------------------------------------------------------------------------//
    // Check for input errors.                                                //
    //------------------------------------------------------------------------//
    if !dst_str_part.is_varname() {
        return errmsg(
            part.ln_no,
            &format!("Invalid input. Expected str8 var; got `{}`", dst_str),
        );
    }

    if src_str_part.is_varname() {
        // we are referencing a variable... resolve name
        src_str_res = get::var_fullname(&src_str);
    } else {
        // else; we need to make and store this str8 data
        match str_literals::resolve_str8(dst_str_part) {
            Some((res, _, _)) => {
                src_str_res = res;
            }
            None => return Err(VError::Handled),
        }
    }

    //------------------------------------------------------------------------//
    // Extract the string names                                               //
    //------------------------------------------------------------------------//
    dst_str_res = get::str8_fullname(&dst_str);
    let errvar_res = get::errvar_fullname();

    builtins::mark_as_used("append__arr8");

    outputs::mainfn_append(&format!("   ; append__str8 {} {}", dst_str, src_str));
    //
    outputs::mainfn_append(&format!("   lda #<{}", dst_str_res));
    outputs::mainfn_append("   sta ZP_PTR_1");
    outputs::mainfn_append(&format!("   lda #>{}", dst_str_res));
    outputs::mainfn_append("   sta ZP_PTR_1+1");

    outputs::mainfn_append(&format!("   lda #<{}", src_str_res));
    outputs::mainfn_append("   sta ZP_PTR_2");
    outputs::mainfn_append(&format!("   lda #>{}", src_str_res));
    outputs::mainfn_append("   sta ZP_PTR_2+1");
    //
    outputs::mainfn_append(&format!("   jsr _append__arr8"));
    outputs::mainfn_append(&format!("   sta {errvar_res}"));
    outputs::mainfn_append("");

    return Ok(());
}

fn as_type_str16(_part: LinePart) -> Result<(), VError> {
    todo!()
}

pub fn now(part: LinePart) -> Result<(), VError> {
    match &part.next[..] {
        "append__arr8" => return as_type_arr8(part),
        "append__arr16" => return as_type_arr16(part),
        "append__str8" => return as_type_str8(part),
        "append__str16" => return as_type_str16(part),
        _ => {
            return errmsg(
                part.ln_no,
                &format!("Unhandled builtin function variant `{}`.", part.next),
            );
        }
    }
}
