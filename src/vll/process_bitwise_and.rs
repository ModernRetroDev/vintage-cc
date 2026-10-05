use crate::vll::fn_args;
use crate::vll::get;
use crate::vll::outputs;

use crate::vll::line_part::LinePart;

use crate::vll::errmsg::errmsg;
use crate::vll::errmsg::warnmsg;
use crate::vll::errmsg::VError;

fn as_type_i8(part: LinePart) -> Result<(), VError> {
    let varname = part.get_next().next;
    let varname_part = part.get_next();
    let andval_part = varname_part.get_next();
    let resolved: String;

    if !varname_part.is_varname() {
        return errmsg(part.ln_no, &format!("Expected varname, got `{}`", varname));
    }

    //------------------------------------------------------------------------//
    // Extract the variable name                                              //
    //------------------------------------------------------------------------//
    let varname_res = get::var_fullname(&varname);
    match outputs::get_vartype(&varname_res) {
        Some(vtype) => {
            if vtype != "i8" {
                warnmsg(
                    part.ln_no,
                    &format!(
                        "Expected an i8 type; got `{}`, which is type `{}`",
                        varname, vtype
                    ),
                )
            }
        }
        None => {}
    }

    if !fn_args::is_type_i8(&andval_part) {
        return Err(VError::Handled);
    }
    match fn_args::get_i8_value_str(&andval_part) {
        Some(val_str) => {
            resolved = val_str;
        }
        None => {
            return Err(VError::Handled);
        }
    };

    outputs::mainfn_append(&format!("   ; bitwise_and__i8 {varname}"));
    outputs::mainfn_append(&format!("   lda {resolved}"));
    outputs::mainfn_append("   sta r0");
    outputs::mainfn_append(&format!("   lda {varname_res}"));
    outputs::mainfn_append("   and r0");
    outputs::mainfn_append(&format!("   sta {varname_res}"));
    outputs::mainfn_append("");

    return Ok(());
}

fn as_type_i16(part: LinePart) -> Result<(), VError> {
    let varname = part.get_next().next;
    let varname_part = part.get_next();
    let varname_res: String;
    let andval = varname_part.get_next().next;
    let andval_part = varname_part.get_next();
    let andval_res: String;

    if !varname_part.is_varname() {
        return errmsg(part.ln_no, &format!("Expected varname, got `{}`", varname));
    }

    //------------------------------------------------------------------------//
    // Extract the variable name                                              //
    //------------------------------------------------------------------------//
    varname_res = get::var_fullname(&varname);
    match outputs::get_vartype(&varname_res) {
        Some(vtype) => {
            if vtype != "i16" {
                warnmsg(
                    part.ln_no,
                    &format!(
                        "Expected an i16 type; got `{}`, which is type `{}`",
                        varname, vtype
                    ),
                )
            }
        }
        None => {}
    }

    if !fn_args::is_type_i16(&andval_part) {
        return Err(VError::Handled);
    }
    match fn_args::get_i16_value_str(&andval_part) {
        Some(val_str) => {
            andval_res = val_str;
        }
        None => {
            return Err(VError::Handled);
        }
    };

    outputs::mainfn_append(&format!("   ; bitwise_and__i16 {varname} {andval}"));

    if andval_res.starts_with("#") {
        outputs::mainfn_append(&format!("   lda #<{}", &andval_res[1..]));
        outputs::mainfn_append("   sta r0");
        outputs::mainfn_append(&format!("   lda {varname_res}"));
        outputs::mainfn_append("   and r0");
        outputs::mainfn_append(&format!("   sta {varname_res}"));
        //
        outputs::mainfn_append(&format!("   lda #>{}", &andval_res[1..]));
        outputs::mainfn_append("   sta r0");
        outputs::mainfn_append(&format!("   lda {varname_res}+1"));
        outputs::mainfn_append("   and r0");
        outputs::mainfn_append(&format!("   sta {varname_res}+1"));
    } else {
        outputs::mainfn_append(&format!("   lda {andval_res}"));
        outputs::mainfn_append("   sta r0");
        outputs::mainfn_append(&format!("   lda {varname_res}"));
        outputs::mainfn_append("   and r0");
        outputs::mainfn_append(&format!("   sta {varname_res}"));
        //
        outputs::mainfn_append(&format!("   lda {andval_res}+1"));
        outputs::mainfn_append("   sta r0");
        outputs::mainfn_append(&format!("   lda {varname_res}+1"));
        outputs::mainfn_append("   and r0");
        outputs::mainfn_append(&format!("   sta {varname_res}+1"));
    }

    outputs::mainfn_append("");

    return Ok(());
}

fn as_type_i24(part: LinePart) -> Result<(), VError> {
    let varname = part.get_next().next;
    let varname_part = part.get_next();
    let varname_res: String;
    let andval = varname_part.get_next().next;
    let andval_part = varname_part.get_next();
    let andval_res: String;

    if !varname_part.is_varname() {
        return errmsg(part.ln_no, &format!("Expected varname, got `{}`", varname));
    }

    //------------------------------------------------------------------------//
    // Extract the variable name                                              //
    //------------------------------------------------------------------------//
    varname_res = get::var_fullname(&varname);
    match outputs::get_vartype(&varname_res) {
        Some(vtype) => {
            if vtype != "i24" {
                warnmsg(
                    part.ln_no,
                    &format!(
                        "Expected an i24 type; got `{}`, which is type `{}`",
                        varname, vtype
                    ),
                )
            }
        }
        None => {}
    }

    outputs::mainfn_append(&format!("   ; bitwise_and__i24 {varname}"));

    if !fn_args::is_type_i24(&andval_part) {
        return errmsg(
            part.ln_no,
            &format!("Expected an i24 type; got `{}` instead.", andval),
        );
    }
    match fn_args::get_i24_value_str(&andval_part) {
        Some(val_str) => {
            andval_res = val_str;
        }
        None => {
            return errmsg(
                part.ln_no,
                &format!("Failed to get i24 value of `{}`", andval_part.next),
            );
        }
    };

    if andval_res.starts_with("#") {
        let or_val = &andval_res[1..].parse::<i64>().unwrap();
        let or_hexstr: String = format!("{:06X}", or_val);
        // b0 is the low byte
        let or_hex_b0 = &or_hexstr[4..6];
        // b1 is the med byte
        let or_hex_b1 = &or_hexstr[2..4];
        // b2 is the high byte
        let or_hex_b2 = &or_hexstr[0..2];

        outputs::mainfn_append(&format!("   lda #${}", &or_hex_b0));
        outputs::mainfn_append("   sta r0");
        outputs::mainfn_append(&format!("   lda {varname_res}"));
        outputs::mainfn_append("   and r0");
        outputs::mainfn_append(&format!("   sta {varname_res}"));
        //
        outputs::mainfn_append(&format!("   lda #${}", &or_hex_b1));
        outputs::mainfn_append("   sta r0");
        outputs::mainfn_append(&format!("   lda {varname_res}+1"));
        outputs::mainfn_append("   and r0");
        outputs::mainfn_append(&format!("   sta {varname_res}+1"));
        //
        outputs::mainfn_append(&format!("   lda #${}", &or_hex_b2));
        outputs::mainfn_append("   sta r0");
        outputs::mainfn_append(&format!("   lda {varname_res}+2"));
        outputs::mainfn_append("   and r0");
        outputs::mainfn_append(&format!("   sta {varname_res}+2"));
    } else {
        outputs::mainfn_append(&format!("   lda {andval_res}"));
        outputs::mainfn_append("   sta r0");
        outputs::mainfn_append(&format!("   lda {varname_res}"));
        outputs::mainfn_append("   and r0");
        outputs::mainfn_append(&format!("   sta {varname_res}"));
        //
        outputs::mainfn_append(&format!("   lda {andval_res}+1"));
        outputs::mainfn_append("   sta r0");
        outputs::mainfn_append(&format!("   lda {varname_res}+1"));
        outputs::mainfn_append("   and r0");
        outputs::mainfn_append(&format!("   sta {varname_res}+1"));
        //
        outputs::mainfn_append(&format!("   lda {andval_res}+2"));
        outputs::mainfn_append("   sta r0");
        outputs::mainfn_append(&format!("   lda {varname_res}+2"));
        outputs::mainfn_append("   and r0");
        outputs::mainfn_append(&format!("   sta {varname_res}+2"));
    }

    outputs::mainfn_append("");

    return Ok(());
}

fn as_type_u8(part: LinePart) -> Result<(), VError> {
    let varname = part.get_next().next;
    let varname_part = part.get_next();
    let andval_part = varname_part.get_next();
    let resolved: String;

    if !varname_part.is_varname() {
        return errmsg(part.ln_no, &format!("Expected varname, got `{}`", varname));
    }

    //------------------------------------------------------------------------//
    // Extract the variable name                                              //
    //------------------------------------------------------------------------//
    let varname_res = get::var_fullname(&varname);
    match outputs::get_vartype(&varname_res) {
        Some(vtype) => {
            if vtype != "u8" {
                warnmsg(
                    part.ln_no,
                    &format!(
                        "Expected a u8 type; got `{}`, which is type `{}`",
                        varname, vtype
                    ),
                )
            }
        }
        None => {}
    }

    if !fn_args::is_type_u8(&andval_part) {
        return Err(VError::Handled);
    }
    match fn_args::get_u8_value_str(&andval_part) {
        Some(val_str) => {
            resolved = val_str;
        }
        None => {
            return Err(VError::Handled);
        }
    };

    outputs::mainfn_append(&format!("   ; bitwise_and__u8 {varname}"));
    outputs::mainfn_append(&format!("   lda {resolved}"));
    outputs::mainfn_append("   sta r0");
    outputs::mainfn_append(&format!("   lda {varname_res}"));
    outputs::mainfn_append("   and r0");
    outputs::mainfn_append(&format!("   sta {varname_res}"));
    outputs::mainfn_append("");

    return Ok(());
}

fn as_type_u16(part: LinePart) -> Result<(), VError> {
    let varname = part.get_next().next;
    let varname_part = part.get_next();
    let varname_res: String;
    let andval = varname_part.get_next().next;
    let andval_part = varname_part.get_next();
    let andval_res: String;

    if !varname_part.is_varname() {
        return errmsg(part.ln_no, &format!("Expected varname, got `{}`", varname));
    }

    //------------------------------------------------------------------------//
    // Extract the variable name                                              //
    //------------------------------------------------------------------------//
    varname_res = get::var_fullname(&varname);
    match outputs::get_vartype(&varname_res) {
        Some(vtype) => {
            if vtype != "u16" {
                warnmsg(
                    part.ln_no,
                    &format!(
                        "Expected a u16 type; got `{}`, which is type `{}`",
                        varname, vtype
                    ),
                )
            }
        }
        None => {}
    }

    outputs::mainfn_append(&format!("   ; bitwise_and__u16 {varname}"));

    if andval_part.is_varname() {
        andval_res = get::var_fullname(&andval);

        match outputs::get_vartype(&andval_res) {
            Some(vtype) => {
                if vtype != "u16" {
                    warnmsg(
                        part.ln_no,
                        &format!(
                            "Expected a u16 type; got `{}`, which is type `{}`",
                            andval, vtype
                        ),
                    )
                }
            }
            None => {}
        }

        outputs::mainfn_append(&format!("   lda {andval_res}"));
        outputs::mainfn_append("   sta r0");
        outputs::mainfn_append(&format!("   lda {varname_res}"));
        outputs::mainfn_append("   and r0");
        outputs::mainfn_append(&format!("   sta {varname_res}"));
        outputs::mainfn_append(&format!("   lda {andval_res}+1"));
        outputs::mainfn_append("   sta r0");
        outputs::mainfn_append(&format!("   lda {varname_res}+1"));
        outputs::mainfn_append("   and r0");
        outputs::mainfn_append(&format!("   sta {varname_res}+1"));
    } else {
        let andval_val = andval.parse::<i64>().unwrap();
        if andval_val <= 0xFFFF {
            outputs::mainfn_append(&format!("   lda #<{andval}"));
            outputs::mainfn_append("   sta r0");
            outputs::mainfn_append(&format!("   lda {varname_res}"));
            outputs::mainfn_append("   and r0");
            outputs::mainfn_append(&format!("   sta {varname_res}"));
            outputs::mainfn_append(&format!("   lda #>{andval}"));
            outputs::mainfn_append("   sta r0");
            outputs::mainfn_append(&format!("   lda {varname_res}+1"));
            outputs::mainfn_append("   and r0");
            outputs::mainfn_append(&format!("   sta {varname_res}+1"));
        } else {
            return errmsg(
                part.ln_no,
                &format!("Direct and of u16 value `{}` exceeds bounds.", andval),
            );
        }
    }
    outputs::mainfn_append("");

    return Ok(());
}

fn as_type_u24(part: LinePart) -> Result<(), VError> {
    let varname = part.get_next().next;
    let varname_part = part.get_next();
    let varname_res: String;
    let andval = varname_part.get_next().next;
    let andval_part = varname_part.get_next();
    let andval_res: String;

    if !varname_part.is_varname() {
        return errmsg(part.ln_no, &format!("Expected varname, got `{}`", varname));
    }

    //------------------------------------------------------------------------//
    // Extract the variable name                                              //
    //------------------------------------------------------------------------//
    varname_res = get::var_fullname(&varname);
    match outputs::get_vartype(&varname_res) {
        Some(vtype) => {
            if vtype != "u24" {
                warnmsg(
                    part.ln_no,
                    &format!(
                        "Expected a u24 type; got `{}`, which is type `{}`",
                        varname, vtype
                    ),
                )
            }
        }
        None => {}
    }

    outputs::mainfn_append(&format!("   ; bitwise_and__u24 {varname}"));

    if !fn_args::is_type_u24(&andval_part) {
        return errmsg(
            part.ln_no,
            &format!("Expected a u24 type; got `{}` instead.", andval),
        );
    }
    match fn_args::get_u24_value_str(&andval_part) {
        Some(val_str) => {
            andval_res = val_str;
        }
        None => {
            return errmsg(
                part.ln_no,
                &format!("Failed to get u24 value of `{}`", andval_part.next),
            );
        }
    };

    if andval_res.starts_with("#") {
        let andval_val = &andval_res[1..].parse::<i64>().unwrap();
        let andval_hexstr: String = format!("{:06X}", andval_val);
        // b0 is the low byte
        let andval_hex_b0 = &andval_hexstr[4..6];
        // b1 is the med byte
        let andval_hex_b1 = &andval_hexstr[2..4];
        // b2 is the high byte
        let andval_hex_b2 = &andval_hexstr[0..2];

        outputs::mainfn_append(&format!("   lda #${andval_hex_b0}"));
        outputs::mainfn_append("   sta r0");
        outputs::mainfn_append(&format!("   lda {varname_res}"));
        outputs::mainfn_append("   and r0");
        outputs::mainfn_append(&format!("   sta {varname_res}"));
        //
        outputs::mainfn_append(&format!("   lda #${andval_hex_b1}"));
        outputs::mainfn_append("   sta r0");
        outputs::mainfn_append(&format!("   lda {varname_res}+1"));
        outputs::mainfn_append("   and r0");
        outputs::mainfn_append(&format!("   sta {varname_res}+1"));
        //
        outputs::mainfn_append(&format!("   lda #${andval_hex_b2}"));
        outputs::mainfn_append("   sta r0");
        outputs::mainfn_append(&format!("   lda {varname_res}+2"));
        outputs::mainfn_append("   and r0");
        outputs::mainfn_append(&format!("   sta {varname_res}+2"));
    } else {
        outputs::mainfn_append(&format!("   lda {andval_res}"));
        outputs::mainfn_append("   sta r0");
        outputs::mainfn_append(&format!("   lda {varname_res}"));
        outputs::mainfn_append("   and r0");
        outputs::mainfn_append(&format!("   sta {varname_res}"));
        //
        outputs::mainfn_append(&format!("   lda {andval_res}+1"));
        outputs::mainfn_append("   sta r0");
        outputs::mainfn_append(&format!("   lda {varname_res}+1"));
        outputs::mainfn_append("   and r0");
        outputs::mainfn_append(&format!("   sta {varname_res}+1"));
        //
        outputs::mainfn_append(&format!("   lda {andval_res}+2"));
        outputs::mainfn_append("   sta r0");
        outputs::mainfn_append(&format!("   lda {varname_res}+2"));
        outputs::mainfn_append("   and r0");
        outputs::mainfn_append(&format!("   sta {varname_res}+2"));
    }
    outputs::mainfn_append("");

    return Ok(());
}

pub fn now(part: LinePart) -> Result<(), VError> {
    match &part.next[..] {
        "bitwise_and__i8" => return as_type_i8(part),
        "bitwise_and__i16" => return as_type_i16(part),
        "bitwise_and__i24" => return as_type_i24(part),
        //
        "bitwise_and__u8" => return as_type_u8(part),
        "bitwise_and__u16" => return as_type_u16(part),
        "bitwise_and__u24" => return as_type_u24(part),
        _ => {
            return errmsg(
                part.ln_no,
                &format!("Unhandled builtin function variant `{}`.", part.next),
            );
        }
    }
}
