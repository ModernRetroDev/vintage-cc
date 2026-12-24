use crate::vll::builtins;
use crate::vll::check;
use crate::vll::get;
use crate::vll::outputs;

use crate::vll::line_part::LinePart;
use crate::vll::process_equals__i16;
use crate::vll::process_equals__i24;
use crate::vll::process_equals__i8;
use crate::vll::process_equals__u16;
use crate::vll::process_equals__u24;
use crate::vll::process_equals__u8;

use crate::vll::errmsg::errmsg;
use crate::vll::errmsg::warnmsg;
use crate::vll::errmsg::VError;

fn as_types_file_file(part: LinePart) -> Result<(), VError> {
    let lhs = part.get_next().next;
    let lhs_part = part.get_next();
    let rhs = lhs_part.get_next().next;
    let lhs_res: String;
    let rhs_res: String;

    check::is_varname(lhs_part)?;
    lhs_res = get::var_fullname(&lhs);

    //------------------------------------------------------------------------//
    // Extract the variable name                                              //
    //------------------------------------------------------------------------//
    let vartype: String;
    match outputs::get_vartype(&lhs_res) {
        Some(vtype) => {
            vartype = vtype;
        }
        None => {
            return errmsg(part.ln_no, &format!("Undeclared variable `{}`.", lhs));
        }
    }
    if vartype != "file" && vartype != "file:ptr" {
        warnmsg(
            part.ln_no,
            &format!(
                "Expected a file type; got `{}`, which is type `{}`",
                lhs, vartype
            ),
        )
    }

    rhs_res = get::var_fullname(&rhs);

    let vartype_rhs: String;
    match outputs::get_vartype(&rhs_res) {
        Some(vtype) => {
            vartype_rhs = vtype;
        }
        None => {
            return errmsg(part.ln_no, &format!("Undeclared variable `{}`.", rhs));
        }
    }
    if vartype_rhs != "file" && vartype_rhs != "file:ptr" {
        warnmsg(
            part.ln_no,
            &format!(
                "Expected a file type; got `{}`, which is type `{}`",
                rhs, vartype_rhs
            ),
        )
    }

    outputs::mainfn_append(&format!("   ; equals__file_file {} {}", lhs, rhs));

    if rhs_res.starts_with("#") {
        outputs::mainfn_append(&format!("   lda #<{}", &rhs_res[1..]));
        outputs::mainfn_append(&format!("   sta {lhs_res}"));
        outputs::mainfn_append(&format!("   lda #>{}", &rhs_res[1..]));
        outputs::mainfn_append(&format!("   sta {lhs_res}+1"));
    } else {
        outputs::mainfn_append(&format!("   lda {rhs_res}"));
        outputs::mainfn_append(&format!("   sta {lhs_res}"));
        outputs::mainfn_append(&format!("   lda {rhs_res}+1"));
        outputs::mainfn_append(&format!("   sta {lhs_res}+1"));
    }

    outputs::mainfn_append("");

    return Ok(());
}

fn as_types_ptr_arr8(part: LinePart) -> Result<(), VError> {
    let lhs = part.get_next().next;
    let lhs_part = part.get_next();
    let rhs = lhs_part.get_next().next;
    let lhs_res: String;
    let rhs_res: String;

    check::is_varname(lhs_part)?;
    lhs_res = get::var_fullname(&lhs);

    //------------------------------------------------------------------------//
    // Extract the variable name                                              //
    //------------------------------------------------------------------------//
    rhs_res = get::arr8_fullname(&rhs);

    let vartype_rhs: String;
    match outputs::get_vartype(&rhs_res) {
        Some(vtype) => {
            vartype_rhs = vtype;
        }
        None => {
            return errmsg(part.ln_no, &format!("Undeclared variable `{}`.", rhs));
        }
    }
    _ = vartype_rhs;
    // if vartype_rhs != "file" && vartype_rhs != "file:ptr" {
    //     println!(
    //         "WARNING: ln:{} EQUALS: RHS Expected a file type; got `{}`, which is type `{}`",
    //         part.ln_no, rhs, vartype_rhs)
    // }

    outputs::mainfn_append(&format!("   ; equals__ptr_arr8 {} {}", lhs, rhs));

    if rhs_res.starts_with("#") {
        outputs::mainfn_append(&format!("   lda #<{}", &rhs_res[1..]));
        outputs::mainfn_append(&format!("   sta {lhs_res}"));
        outputs::mainfn_append(&format!("   lda #>{}", &rhs_res[1..]));
        outputs::mainfn_append(&format!("   sta {lhs_res}+1"));
    } else {
        outputs::mainfn_append(&format!("   lda {rhs_res}"));
        outputs::mainfn_append(&format!("   sta {lhs_res}"));
        outputs::mainfn_append(&format!("   lda {rhs_res}+1"));
        outputs::mainfn_append(&format!("   sta {lhs_res}+1"));
    }

    outputs::mainfn_append("");

    return Ok(());
}

fn as_types_ptr_arr16(part: LinePart) -> Result<(), VError> {
    let lhs = part.get_next().next;
    let lhs_part = part.get_next();
    let rhs = lhs_part.get_next().next;
    let lhs_res: String;
    let rhs_res: String;

    check::is_varname(lhs_part)?;
    lhs_res = get::var_fullname(&lhs);

    //------------------------------------------------------------------------//
    // Extract the variable name                                              //
    //------------------------------------------------------------------------//
    rhs_res = get::arr16_fullname(&rhs);

    let vartype_rhs: String;
    match outputs::get_vartype(&rhs_res) {
        Some(vtype) => {
            vartype_rhs = vtype;
        }
        None => {
            return errmsg(part.ln_no, &format!("Undeclared variable `{}`.", rhs));
        }
    }
    _ = vartype_rhs;
    // if vartype_rhs != "file" && vartype_rhs != "file:ptr" {
    //     println!(
    //         "WARNING: ln:{} EQUALS: RHS Expected a file type; got `{}`, which is type `{}`",
    //         part.ln_no, rhs, vartype_rhs)
    // }

    outputs::mainfn_append(&format!("   ; equals__ptr_arr16 {} {}", lhs, rhs));

    if rhs_res.starts_with("#") {
        outputs::mainfn_append(&format!("   lda #<{}", &rhs_res[1..]));
        outputs::mainfn_append(&format!("   sta {lhs_res}"));
        outputs::mainfn_append(&format!("   lda #>{}", &rhs_res[1..]));
        outputs::mainfn_append(&format!("   sta {lhs_res}+1"));
    } else {
        outputs::mainfn_append(&format!("   lda {rhs_res}"));
        outputs::mainfn_append(&format!("   sta {lhs_res}"));
        outputs::mainfn_append(&format!("   lda {rhs_res}+1"));
        outputs::mainfn_append(&format!("   sta {lhs_res}+1"));
    }

    outputs::mainfn_append("");

    return Ok(());
}

fn as_types_ptr_ptr(part: LinePart) -> Result<(), VError> {
    let lhs = part.get_next().next;
    let lhs_part = part.get_next();
    let rhs = lhs_part.get_next().next;
    let rhs_part = lhs_part.get_next();
    let lhs_res: String;
    let rhs_res: String;

    check::is_varname(lhs_part)?;
    lhs_res = get::var_fullname(&lhs);

    //------------------------------------------------------------------------//
    // Extract the variable name                                              //
    //------------------------------------------------------------------------//
    check::is_varname(rhs_part)?;
    rhs_res = get::var_fullname(&rhs);

    let vartype_rhs: String;
    match outputs::get_vartype(&rhs_res) {
        Some(vtype) => {
            vartype_rhs = vtype;
        }
        None => {
            return errmsg(part.ln_no, &format!("Undeclared variable `{}`.", rhs));
        }
    }
    // _ = vartype_rhs;
    if !vartype_rhs.ends_with(":ptr") {
        warnmsg(
            part.ln_no,
            &format!(
                "Expected a ptr type; got `{}`, which is type `{}`",
                rhs, vartype_rhs
            ),
        )
    }

    outputs::mainfn_append(&format!("   ; equals__ptr_ptr {} {}", lhs, rhs));

    if rhs_res.starts_with("#") {
        outputs::mainfn_append(&format!("   lda #<{}", &rhs_res[1..]));
        outputs::mainfn_append(&format!("   sta {lhs_res}"));
        outputs::mainfn_append(&format!("   lda #>{}", &rhs_res[1..]));
        outputs::mainfn_append(&format!("   sta {lhs_res}+1"));
    } else {
        outputs::mainfn_append(&format!("   lda {rhs_res}"));
        outputs::mainfn_append(&format!("   sta {lhs_res}"));
        outputs::mainfn_append(&format!("   lda {rhs_res}+1"));
        outputs::mainfn_append(&format!("   sta {lhs_res}+1"));
    }

    outputs::mainfn_append("");

    return Ok(());
}

pub fn as_types_ptr_dataaddr(part: LinePart) -> Result<(), VError> {
    let lhs = part.get_next().next;
    let lhs_part = part.get_next();
    let rhs = lhs_part.get_next().next;
    let lhs_res: String;
    let rhs_res: String;

    check::is_varname(lhs_part)?;
    lhs_res = get::var_fullname(&lhs);

    //------------------------------------------------------------------------//
    // Extract the variable name                                              //
    //------------------------------------------------------------------------//
    let vartype: String;
    match outputs::get_vartype(&lhs_res) {
        Some(vtype) => {
            vartype = vtype;
        }
        None => {
            return errmsg(part.ln_no, &format!("Undeclared variable `{}`.", lhs));
        }
    }
    if !(vartype == "u16" || vartype.ends_with(":ptr")) {
        warnmsg(
            part.ln_no,
            &format!(
                "Expected a ptr type; got `{}`, which is type `{}`",
                lhs, vartype
            ),
        )
    }

    let rhs_type = match outputs::get_vartype_any(&rhs) {
        Some(typ) => typ.to_string(),
        None => "".to_string(),
    };
    rhs_res = match &rhs_type[..] {
        "arr8" => get::arr8_fullname(&rhs),
        "arr16" => get::arr16_fullname(&rhs),
        _ => get::var_fullname(&rhs),
    };

    let addr_adder = match &rhs_type[..] {
        "arr8" | "arr16" => "+8".to_string(),
        _ => "".to_string(),
    };

    outputs::mainfn_append(&format!("   ; equals__ptr_dataaddr {} {}", lhs, rhs));

    outputs::mainfn_append(&format!("   lda {rhs_res}{addr_adder}"));
    outputs::mainfn_append(&format!("   sta {lhs_res}"));
    outputs::mainfn_append(&format!("   lda {rhs_res}{addr_adder}+1"));
    outputs::mainfn_append(&format!("   sta {lhs_res}+1"));

    outputs::mainfn_append("");

    return Ok(());
}

fn as_types_slice16_slice16(part: LinePart) -> Result<(), VError> {
    let lhs = part.get_next().next;
    let lhs_part = part.get_next();
    let rhs = lhs_part.get_next().next;
    let lhs_res: String;
    let rhs_res: String;

    builtins::mark_as_used("equals__slice16_slice16");

    check::is_varname(lhs_part)?;
    lhs_res = get::var_fullname(&lhs);

    //------------------------------------------------------------------------//
    // Extract the variable name                                              //
    //------------------------------------------------------------------------//
    let vartype: String;
    match outputs::get_vartype(&lhs_res) {
        Some(vtype) => {
            vartype = vtype;
        }
        None => {
            return errmsg(part.ln_no, &format!("Undeclared variable `{}`.", lhs));
        }
    }
    if vartype != "slice16" {
        warnmsg(
            part.ln_no,
            &format!(
                "Expected a slice16 type; got `{}`, which is type `{}`",
                lhs, vartype
            ),
        )
    }

    rhs_res = get::var_fullname(&rhs);

    let vartype_rhs: String;
    match outputs::get_vartype(&rhs_res) {
        Some(vtype) => {
            vartype_rhs = vtype;
        }
        None => {
            return errmsg(part.ln_no, &format!("Undeclared variable `{}`.", rhs));
        }
    }
    if vartype_rhs != "slice16" {
        warnmsg(
            part.ln_no,
            &format!(
                "Expected a slice16 type; got `{}`, which is type `{}`",
                rhs, vartype_rhs
            ),
        )
    }

    outputs::mainfn_append(&format!("   ; equals__slice16_slice16 {} {}", lhs, rhs));
    //
    outputs::mainfn_append(&format!("   lda #<{lhs_res}"));
    outputs::mainfn_append("   sta ZP_PTR_1");
    outputs::mainfn_append(&format!("   lda #>{lhs_res}"));
    outputs::mainfn_append("   sta ZP_PTR_1+1");
    //
    outputs::mainfn_append(&format!("   lda #<{rhs_res}"));
    outputs::mainfn_append("   sta ZP_PTR_2");
    outputs::mainfn_append(&format!("   lda #>{rhs_res}"));
    outputs::mainfn_append("   sta ZP_PTR_2+1");
    //
    outputs::mainfn_append("   jsr _equals__slice16_slice16");
    outputs::mainfn_append("");

    return Ok(());
}

fn as_types_str_str(part: LinePart) -> Result<(), VError> {
    let lhs = part.get_next().next;
    let lhs_part = part.get_next();
    let rhs = lhs_part.get_next().next;
    let lhs_res: String;
    let rhs_res: String;

    check::is_varname(lhs_part)?;
    lhs_res = get::var_fullname(&lhs);

    //------------------------------------------------------------------------//
    // Extract the variable name                                              //
    //------------------------------------------------------------------------//
    let vartype: String;
    match outputs::get_vartype(&lhs_res) {
        Some(vtype) => {
            vartype = vtype;
        }
        None => {
            return errmsg(part.ln_no, &format!("Undeclared variable `{}`.", lhs));
        }
    }
    if vartype != "str:ptr" {
        warnmsg(
            part.ln_no,
            &format!(
                "Expected a str type; got `{}`, which is type `{}`",
                lhs, vartype
            ),
        )
    }

    rhs_res = get::var_fullname(&rhs);

    let vartype_rhs: String;
    match outputs::get_vartype(&rhs_res) {
        Some(vtype) => {
            vartype_rhs = vtype;
        }
        None => {
            return errmsg(part.ln_no, &format!("Undeclared variable `{}`.", rhs));
        }
    }
    match &vartype_rhs[..] {
        "str:ptr" | "str8" | "str16" | "slice16" => {}
        _ => warnmsg(
            part.ln_no,
            &format!(
                "Expected a str type; got `{}`, which is type `{}`",
                rhs, vartype_rhs
            ),
        ),
    }

    outputs::mainfn_append(&format!("   ; equals__str_str {} {}", lhs, rhs));

    if rhs_res.starts_with("#") {
        outputs::mainfn_append(&format!("   lda #<{}", &rhs_res[1..]));
        outputs::mainfn_append(&format!("   sta {lhs_res}"));
        outputs::mainfn_append(&format!("   lda #>{}", &rhs_res[1..]));
        outputs::mainfn_append(&format!("   sta {lhs_res}+1"));
    } else {
        outputs::mainfn_append(&format!("   lda {rhs_res}"));
        outputs::mainfn_append(&format!("   sta {lhs_res}"));
        outputs::mainfn_append(&format!("   lda {rhs_res}+1"));
        outputs::mainfn_append(&format!("   sta {lhs_res}+1"));
    }

    outputs::mainfn_append("");

    return Ok(());
}

pub fn now(part: LinePart) -> Result<(), VError> {
    match &part.next[..] {
        //--------------------------------------------------------------------//
        "equals__boolptr_bool" => {
            return process_equals__u8::as_types_boolptr_bool(part);
        }
        "equals__bool_bool" => {
            return process_equals__u8::as_types_bool_bool(part);
        }
        "equals__bool_boolptr" => {
            return process_equals__u8::as_types_bool_boolptr(part);
        }
        "equals__char_char" => {
            return process_equals__u8::as_types_char_char(part);
        }
        "equals__char_u8" => {
            return process_equals__u8::as_types_char_u8(part);
        }
        "equals__u8_char" => {
            return process_equals__u8::as_types_u8_char(part);
        }
        "equals__u8_u8" => {
            return process_equals__u8::as_types_u8_u8(part);
        }
        "equals__u8_u8ptr" => {
            return process_equals__u8::as_types_u8_u8ptr(part);
        }
        "equals__u8_sb" => {
            return process_equals__u8::as_types_u8_sb(part);
        }
        "equals__u8_sbptr" => {
            return process_equals__u8::as_types_u8_sbptr(part);
        }
        "equals__sb_u8" => {
            return process_equals__u8::as_types_sb_u8(part);
        }
        "equals__sbptr_u8" => {
            return process_equals__u8::as_types_sbptr_u8(part);
        }
        "equals__sb_sb" => {
            return process_equals__u8::as_types_sb_sb(part);
        }
        "equals__sbptr_sbptr" => {
            return process_equals__u8::as_types_sbptr_sbptr(part);
        }
        "equals__u8_u16" => {
            return process_equals__u8::as_types_u8_u16(part);
        }
        "equals__u8ptr_u8" => {
            return process_equals__u8::as_types_u8ptr_u8(part);
        }
        "equals__u8ptr_u16" => {
            return process_equals__u8::as_types_u8ptr_u16(part);
        }
        "equals__u8ptr_u24" => {
            return process_equals__u8::as_types_u8ptr_u24(part);
        }
        //--------------------------------------------------------------------//
        "equals__i8_i8" => {
            return process_equals__i8::as_types_i8_i8(part);
        }
        "equals__i8_i8ptr" => {
            return process_equals__i8::as_types_i8_i8ptr(part);
        }
        "equals__i8ptr_i8" => {
            return process_equals__i8::as_types_i8ptr_i8(part);
        }
        "equals__i8ptr_i16" => {
            return process_equals__i8::as_types_i8ptr_i16(part);
        }
        "equals__i8ptr_i24" => {
            return process_equals__i8::as_types_i8ptr_i24(part);
        }
        //--------------------------------------------------------------------//
        "equals__i16_bool" => {
            return process_equals__i16::as_types_i16_bool(part);
        }
        "equals__i16_i8" => {
            return process_equals__i16::as_types_i16_i8(part);
        }
        "equals__i16_i16" => {
            return process_equals__i16::as_types_i16_i16(part);
        }
        "equals__i16_i16ptr" => {
            return process_equals__i16::as_types_i16_i16ptr(part);
        }
        "equals__i16ptr_i16" => {
            return process_equals__i16::as_types_i16ptr_i16(part);
        }
        //--------------------------------------------------------------------//
        "equals__i24_bool" => {
            return process_equals__i24::as_types_i24_bool(part);
        }
        "equals__i24_i8" => {
            return process_equals__i24::as_types_i24_i8(part);
        }
        "equals__i24_i16" => {
            return process_equals__i24::as_types_i24_i16(part);
        }
        "equals__i24_i24" => {
            return process_equals__i24::as_types_i24_i24(part);
        }
        "equals__i24_i8ptr" => {
            return process_equals__i24::as_types_i24_i8ptr(part);
        }
        "equals__i24_i16ptr" => {
            return process_equals__i24::as_types_i24_i16ptr(part);
        }
        "equals__i24_i24ptr" => {
            return process_equals__i24::as_types_i24_i24ptr(part);
        }
        "equals__i24ptr_i24" => {
            return process_equals__i24::as_types_i24ptr_i24(part);
        }
        //--------------------------------------------------------------------//
        "equals__u16_char" => {
            return process_equals__u16::as_types_u16_char(part);
        }
        "equals__u16_u8" => {
            return process_equals__u16::as_types_u16_u8(part, false);
        }
        "equals__u16_bool" => {
            return process_equals__u16::as_types_u16_u8(part, true);
        }
        "equals__u16_ptr" => {
            return process_equals__u16::as_types_u16_ptr(part);
        }
        "equals__ptr_u16" => {
            return process_equals__u16::as_types_ptr_u16(part);
        }
        "equals__u16_u16" => {
            return process_equals__u16::as_types_u16_u16(part);
        }
        "equals__u16_u16ptr" => {
            return process_equals__u16::as_types_u16_u16ptr(part);
        }
        "equals__u16ptr_u16" => {
            return process_equals__u16::as_types_u16ptr_u16(part);
        }
        "equals__u16_u24" => {
            return process_equals__u16::as_types_u16_u24(part);
        }
        //--------------------------------------------------------------------//
        "equals__u24_char" => {
            return process_equals__u24::as_types_u24_char(part);
        }
        "equals__u24_u8" => {
            return process_equals__u24::as_types_u24_u8(part, false);
        }
        "equals__u24_u16" => {
            return process_equals__u24::as_types_u24_u16(part);
        }
        "equals__u24_u24" => {
            return process_equals__u24::as_types_u24_u24(part);
        }
        "equals__u24_u8ptr" => {
            return process_equals__u24::as_types_u24_u8ptr(part);
        }
        "equals__u24_u16ptr" => {
            return process_equals__u24::as_types_u24_u16ptr(part);
        }
        "equals__u24_u24ptr" => {
            return process_equals__u24::as_types_u24_u24ptr(part);
        }
        "equals__u24ptr_u24" => {
            return process_equals__u24::as_types_u24ptr_u24(part);
        }
        "equals__u24_bool" => {
            return process_equals__u24::as_types_u24_u8(part, true);
        }
        //--------------------------------------------------------------------//
        "equals__file_file" => {
            return as_types_file_file(part);
        }
        "equals__ptr_arr8" => {
            return as_types_ptr_arr8(part);
        }
        "equals__ptr_arr16" => {
            return as_types_ptr_arr16(part);
        }
        "equals__ptr_ptr" => {
            return as_types_ptr_ptr(part);
        }
        "equals__ptr_dataaddr" => {
            return as_types_ptr_dataaddr(part);
        }
        "equals__slice16_slice16" => {
            return as_types_slice16_slice16(part);
        }
        "equals__str_str" => {
            return as_types_str_str(part);
        }
        _ => {
            return errmsg(
                part.ln_no,
                &format!("Unhandled builtin function variant `{}`.", part.next),
            );
        }
    }
}
