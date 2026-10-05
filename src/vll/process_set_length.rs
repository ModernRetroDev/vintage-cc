use crate::vll::fn_args;
use crate::vll::get;
use crate::vll::outputs;

use crate::vll::line_part::LinePart;

use crate::vll::errmsg::errmsg;
use crate::vll::errmsg::VError;

fn as_type_u8(part: LinePart) -> Result<(), VError> {
    let mut globname_arr: String;
    let array_name = part.get_next().next;
    let newlen_part = part.get_next().get_next();
    let newlen_str: String;

    globname_arr = get::var_fullname(&array_name);
    match outputs::get_vartype(&globname_arr) {
        Some(vtype) => {
            if !(vtype == "str" || vtype == "str:ptr" || vtype == "str8" || vtype == "str16") {
                _ = errmsg(
                    part.ln_no,
                    &format!("unsupported type `{}` for set_length__arr8.", vtype),
                );
                return Ok(());
            }
        }
        None => {
            globname_arr = format!("arr8__{}__{}", outputs::get_active_fn(), &array_name[1..]);
        }
    }

    if !fn_args::is_type_u8(&newlen_part) {
        return Err(VError::Handled);
    }
    match fn_args::get_u8_value_str(&newlen_part) {
        Some(val_str) => {
            newlen_str = val_str;
        }
        None => {
            return Err(VError::Handled);
        }
    };

    outputs::mainfn_append(&format!("   ; set_length__arr8 {}", globname_arr));
    outputs::mainfn_append(&format!("   lda {}", globname_arr));
    outputs::mainfn_append("   sta ZP_PTR_1");
    outputs::mainfn_append(&format!("   lda {}+1", globname_arr));
    outputs::mainfn_append("   sta ZP_PTR_1+1");
    //
    outputs::mainfn_append("   ldy #1");
    outputs::mainfn_append(&format!("   lda {}", newlen_str));
    outputs::mainfn_append("   sta (ZP_PTR_1),y");

    return Ok(());
}

fn as_type_u16(part: LinePart) -> Result<(), VError> {
    let mut globname_arr: String;
    let array_name = part.get_next().next;
    let newlen_part = part.get_next().get_next();
    let newlen_str: String;

    globname_arr = get::var_fullname(&array_name);
    match outputs::get_vartype(&globname_arr) {
        Some(vtype) => {
            if !(vtype.starts_with("array:") && vtype.ends_with(":ptr")) {
                _ = errmsg(
                    part.ln_no,
                    &format!("unsupported type `{}` for set_length__arr16.", vtype),
                );
                return Ok(());
            }
        }
        None => {
            globname_arr = format!("arr16__{}__{}", outputs::get_active_fn(), &array_name[1..]);
        }
    }

    if !fn_args::is_type_u16(&newlen_part) {
        return Err(VError::Handled);
    }
    match fn_args::get_u16_value_str(&newlen_part) {
        Some(val_str) => {
            newlen_str = val_str;
        }
        None => {
            return Err(VError::Handled);
        }
    };

    outputs::mainfn_append(&format!("   ; set_length__arr16 {}", globname_arr));
    outputs::mainfn_append(&format!("   lda {}", globname_arr));
    outputs::mainfn_append("   sta ZP_PTR_1");
    outputs::mainfn_append(&format!("   lda {}+1", globname_arr));
    outputs::mainfn_append("   sta ZP_PTR_1+1");
    //
    if newlen_str.starts_with("#") {
        outputs::mainfn_append("   ldy #1");
        outputs::mainfn_append(&format!("   lda #<{}", &newlen_str[1..]));
        outputs::mainfn_append("   sta (ZP_PTR_1),y");
        outputs::mainfn_append("   iny");
        outputs::mainfn_append(&format!("   lda #>{}", &newlen_str[1..]));
        outputs::mainfn_append("   sta (ZP_PTR_1),y");
    } else {
        outputs::mainfn_append("   ldy #1");
        outputs::mainfn_append(&format!("   lda {}", newlen_str));
        outputs::mainfn_append("   sta (ZP_PTR_1),y");
        outputs::mainfn_append("   iny");
        outputs::mainfn_append(&format!("   lda {}+1", newlen_str));
        outputs::mainfn_append("   sta (ZP_PTR_1),y");
    }

    return Ok(());
}

fn as_type_str8(part: LinePart) -> Result<(), VError> {
    let mut globname_arr: String;
    let array_name = part.get_next().next;
    let newlen_part = part.get_next().get_next();
    let newlen_str: String;

    globname_arr = get::var_fullname(&array_name);
    match outputs::get_vartype(&globname_arr) {
        Some(vtype) => {
            if !(vtype == "str" || vtype == "str:ptr" || vtype == "str8") {
                _ = errmsg(
                    part.ln_no,
                    &format!("unsupported type `{}` for set_length__arr8.", vtype),
                );
                return Ok(());
            }
        }
        None => {
            globname_arr = format!("arr8__{}__{}", outputs::get_active_fn(), &array_name[1..]);
        }
    }

    if !fn_args::is_type_u8(&newlen_part) {
        return Err(VError::Handled);
    }
    match fn_args::get_u8_value_str(&newlen_part) {
        Some(val_str) => {
            newlen_str = val_str;
        }
        None => {
            return Err(VError::Handled);
        }
    };

    outputs::mainfn_append(&format!("   ; set_length__arr8 {}", globname_arr));
    outputs::mainfn_append(&format!("   lda {}", globname_arr));
    outputs::mainfn_append("   sta ZP_PTR_1");
    outputs::mainfn_append(&format!("   lda {}+1", globname_arr));
    outputs::mainfn_append("   sta ZP_PTR_1+1");
    //
    outputs::mainfn_append("   ldy #1");
    outputs::mainfn_append(&format!("   lda {}", newlen_str));
    outputs::mainfn_append("   sta (ZP_PTR_1),y");

    return Ok(());
}

fn as_type_str16(part: LinePart) -> Result<(), VError> {
    let mut globname_arr: String;
    let array_name = part.get_next().next;
    let newlen_part = part.get_next().get_next();
    let newlen_str: String;

    globname_arr = get::var_fullname(&array_name);
    match outputs::get_vartype(&globname_arr) {
        Some(vtype) => {
            if !(vtype == "str" || vtype == "str:ptr" || vtype == "str16") {
                _ = errmsg(
                    part.ln_no,
                    &format!("unsupported type `{}` for set_length__arr16.", vtype),
                );
                return Ok(());
            }
        }
        None => {
            globname_arr = format!("arr16__{}__{}", outputs::get_active_fn(), &array_name[1..]);
        }
    }

    if !fn_args::is_type_u16(&newlen_part) {
        return Err(VError::Handled);
    }
    match fn_args::get_u16_value_str(&newlen_part) {
        Some(val_str) => {
            newlen_str = val_str;
        }
        None => {
            return Err(VError::Handled);
        }
    };

    outputs::mainfn_append(&format!("   ; set_length__arr16 {}", globname_arr));
    outputs::mainfn_append(&format!("   lda {}", globname_arr));
    outputs::mainfn_append("   sta ZP_PTR_1");
    outputs::mainfn_append(&format!("   lda {}+1", globname_arr));
    outputs::mainfn_append("   sta ZP_PTR_1+1");
    //
    if newlen_str.starts_with("#") {
        outputs::mainfn_append("   ldy #1");
        outputs::mainfn_append(&format!("   lda #<{}", &newlen_str[1..]));
        outputs::mainfn_append("   sta (ZP_PTR_1),y");
        outputs::mainfn_append("   iny");
        outputs::mainfn_append(&format!("   lda #>{}", &newlen_str[1..]));
        outputs::mainfn_append("   sta (ZP_PTR_1),y");
    } else {
        outputs::mainfn_append("   ldy #1");
        outputs::mainfn_append(&format!("   lda {}", newlen_str));
        outputs::mainfn_append("   sta (ZP_PTR_1),y");
        outputs::mainfn_append("   iny");
        outputs::mainfn_append(&format!("   lda {}+1", newlen_str));
        outputs::mainfn_append("   sta (ZP_PTR_1),y");
    }

    return Ok(());
}

pub fn now(part: LinePart) -> Result<(), VError> {
    let active_fn: String;

    active_fn = outputs::get_active_fn();
    if active_fn.len() == 0 {
        return errmsg(part.ln_no, "Statement not allowed outside of function.");
    }

    if part.next.starts_with("set_length__arr8") {
        return as_type_u8(part);
    } else if part.next.starts_with("set_length__arr16") {
        return as_type_u16(part);
    } else if part.next.starts_with("set_length__str8") {
        return as_type_str8(part);
    } else if part.next.starts_with("set_length__str16") {
        return as_type_str16(part);
    } else {
        return errmsg(
            part.ln_no,
            &format!(
                "Unhandled builtin function variant `{}`.",
                part.next
            ),
        );
    }
}
