use crate::vll::get;
use crate::vll::outputs;

use crate::vll::line_part::LinePart;

use crate::vll::errmsg::errmsg;
use crate::vll::errmsg::VError;

fn as_type_u8(part: LinePart) -> Result<(), VError> {
    let mut globname_arr: String;
    let globname_rv: String;
    let varname = part.get_next().next;
    let array_name = part.get_next().get_next().next;

    globname_arr = get::var_fullname(&array_name);
    match outputs::get_vartype(&globname_arr) {
        Some(vtype) => {
            if !(vtype == "str" || vtype == "str:ptr" || vtype == "str8" || vtype == "str16") {
                _ = errmsg(
                    part.ln_no,
                    &format!("Unsupported type `{}` for get_length__arr8.", vtype),
                );
                return Ok(());
            }
        }
        None => {
            globname_arr = get::arr8_fullname(&array_name);
        }
    }

    globname_rv = get::var_fullname(&varname);

    outputs::mainfn_append(&format!("   ; get_length__arr8 {}", globname_arr));
    outputs::mainfn_append(&format!("   lda {}", globname_arr));
    outputs::mainfn_append("   sta ZP_PTR_1");
    outputs::mainfn_append(&format!("   lda {}+1", globname_arr));
    outputs::mainfn_append("   sta ZP_PTR_1+1");
    //
    outputs::mainfn_append("   ldy #1");
    outputs::mainfn_append("   lda (ZP_PTR_1),y");
    outputs::mainfn_append(&format!("   sta {}", globname_rv));
    outputs::mainfn_append("");

    return Ok(());
}

fn as_type_u16(part: LinePart) -> Result<(), VError> {
    let mut globname_arr: String;
    let globname_rv: String;
    let varname = part.get_next().next;
    let array_name = part.get_next().get_next().next;

    globname_arr = get::var_fullname(&array_name);
    match outputs::get_vartype(&globname_arr) {
        Some(vtype) => {
            if vtype == "slice16" {
                // this is okay
            } else if !(vtype.starts_with("array:") && vtype.ends_with(":ptr")) {
                _ = errmsg(
                    part.ln_no,
                    &format!("Unsupported type `{}` for get_length__arr16.", vtype),
                );
                return Ok(());
            }
        }
        None => {
            globname_arr = get::arr16_fullname(&array_name);
        }
    }

    globname_rv = get::var_fullname(&varname);

    outputs::mainfn_append(&format!("   ; get_length__arr16 {}", globname_arr));
    outputs::mainfn_append(&format!("   lda {}", globname_arr));
    outputs::mainfn_append("   sta ZP_PTR_1");
    outputs::mainfn_append(&format!("   lda {}+1", globname_arr));
    outputs::mainfn_append("   sta ZP_PTR_1+1");
    //
    outputs::mainfn_append("   ldy #1");
    outputs::mainfn_append("   lda (ZP_PTR_1),y");
    outputs::mainfn_append(&format!("   sta {}", globname_rv));
    outputs::mainfn_append("   iny");
    outputs::mainfn_append("   lda (ZP_PTR_1),y");
    outputs::mainfn_append(&format!("   sta {}+1", globname_rv));
    outputs::mainfn_append("");

    return Ok(());
}

fn as_type_str8(part: LinePart) -> Result<(), VError> {
    let globname_str: String;
    let globname_rv: String;
    let varname = part.get_next().next;
    let str_name = part.get_next().get_next().next;

    globname_str = get::var_fullname(&str_name);
    match outputs::get_vartype(&globname_str) {
        Some(vtype) => {
            if !(vtype == "str8" || vtype == "str8:ptr") {
                return errmsg(
                    part.ln_no,
                    &format!("Unsupported type `{}` for get_length__str8.", vtype),
                );
            }
        }
        None => {
            return errmsg(
                part.ln_no,
                &format!(
                    "Unable to determine vartype of `{}` for get_length__str8.",
                    globname_str
                ),
            );
        }
    }

    globname_rv = get::var_fullname(&varname);

    outputs::mainfn_append(&format!("   ; get_length__str8 {}", globname_str));
    outputs::mainfn_append(&format!("   lda {}", globname_str));
    outputs::mainfn_append("   sta ZP_PTR_1");
    outputs::mainfn_append(&format!("   lda {}+1", globname_str));
    outputs::mainfn_append("   sta ZP_PTR_1+1");
    //
    outputs::mainfn_append("   ldy #1");
    outputs::mainfn_append("   lda (ZP_PTR_1),y");
    outputs::mainfn_append(&format!("   sta {}", globname_rv));
    outputs::mainfn_append("");

    return Ok(());
}

fn as_type_str16(part: LinePart) -> Result<(), VError> {
    let globname_str: String;
    let globname_rv: String;
    let varname = part.get_next().next;
    let str_name = part.get_next().get_next().next;

    globname_str = get::var_fullname(&str_name);
    match outputs::get_vartype(&globname_str) {
        Some(vtype) => {
            if !(vtype == "str16"
                || vtype == "str16:ptr"
                || vtype == "str:ptr"
                || vtype == "slice16")
            {
                return errmsg(
                    part.ln_no,
                    &format!("Unsupported type `{}` for get_length__str16.", vtype),
                );
            }
        }
        None => {
            return errmsg(
                part.ln_no,
                &format!(
                    "Unable to determine vartype of `{}` for get_length__str16.",
                    globname_str
                ),
            );
        }
    }

    globname_rv = get::var_fullname(&varname);

    outputs::mainfn_append(&format!("   ; get_length__str16 {}", globname_str));
    outputs::mainfn_append(&format!("   lda {}", globname_str));
    outputs::mainfn_append("   sta ZP_PTR_1");
    outputs::mainfn_append(&format!("   lda {}+1", globname_str));
    outputs::mainfn_append("   sta ZP_PTR_1+1");
    //
    outputs::mainfn_append("   ldy #1");
    outputs::mainfn_append("   lda (ZP_PTR_1),y");
    outputs::mainfn_append(&format!("   sta {}", globname_rv));
    outputs::mainfn_append("   iny");
    outputs::mainfn_append("   lda (ZP_PTR_1),y");
    outputs::mainfn_append(&format!("   sta {}+1", globname_rv));
    outputs::mainfn_append("");

    return Ok(());
}

pub fn now(part: LinePart) -> Result<(), VError> {
    let active_fn: String;

    active_fn = outputs::get_active_fn();
    if active_fn.len() == 0 {
        return errmsg(part.ln_no, "Statement not allowed outside of function.");
    }

    match &part.next[..] {
        "get_length__arr8" => return as_type_u8(part),
        "get_length__arr16" => return as_type_u16(part),
        "get_length__str8" => return as_type_str8(part),
        "get_length__str16" => return as_type_str16(part),
        _ => {
            return errmsg(
                part.ln_no,
                &format!(
                    "Unhandled builtin function variant `{}`.",
                    part.next
                ),
            );
        }
    }
}
