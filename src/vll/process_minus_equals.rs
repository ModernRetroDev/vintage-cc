use crate::vll::builtins;
use crate::vll::fn_args;
use crate::vll::get;
use crate::vll::outputs;

use crate::vll::line_part::LinePart;

use crate::vll::errmsg::errmsg;
use crate::vll::errmsg::warnmsg;
use crate::vll::errmsg::VError;

fn as_types_i8_i8(part: LinePart) -> Result<(), VError> {
    let varname = part.get_next().next;
    let varname_part = part.get_next();
    let sub = varname_part.get_next().next;
    let sub_part = varname_part.get_next();
    let resolved: String;

    if !varname_part.is_varname() {
        return errmsg(part.ln_no, &format!("Expected varname, got `{}`", varname));
    }

    //------------------------------------------------------------------------//
    // Extract the variable name                                              //
    //------------------------------------------------------------------------//
    let varname_full = get::var_fullname(&varname);
    match outputs::get_vartype(&varname_full) {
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

    if !fn_args::is_type_i8(&sub_part) {
        return Err(VError::Handled);
    }
    match fn_args::get_i8_value_str(&sub_part) {
        Some(val_str) => {
            resolved = val_str;
        }
        None => {
            return Err(VError::Handled);
        }
    };

    outputs::mainfn_append(&format!("   ; minus_equals__i8_i8 {} {}", varname, sub));
    outputs::mainfn_append(&format!("   lda {}", varname_full));
    outputs::mainfn_append("   sec ; set carry");
    outputs::mainfn_append(&format!("   sbc {}", resolved));
    outputs::mainfn_append(&format!("   sta {}", varname_full));
    outputs::mainfn_append("");

    return Ok(());
}

fn as_types_i16_i16(part: LinePart) -> Result<(), VError> {
    let varname = part.get_next().next;
    let varname_part = part.get_next();
    let varname_res: String;
    let sub = varname_part.get_next().next;
    let sub_part = varname_part.get_next();
    let sub_res: String;

    builtins::mark_as_used("minus_equals__u16_u16");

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

    if !fn_args::is_type_i16(&sub_part) {
        return Err(VError::Handled);
    }
    match fn_args::get_i16_value_str(&sub_part) {
        Some(val_str) => {
            sub_res = val_str;
        }
        None => {
            return Err(VError::Handled);
        }
    };

    outputs::mainfn_append(&format!("   ; minus_equals__i16_i16 {varname} {sub}"));

    outputs::mainfn_append(&format!("   lda #<{varname_res}"));
    outputs::mainfn_append("   sta ZP_PTR_1");
    outputs::mainfn_append(&format!("   lda #>{varname_res}"));
    outputs::mainfn_append("   sta ZP_PTR_1+1");

    if sub_res.starts_with("#") {
        outputs::mainfn_append(&format!("   lda #<{}", &sub_res[1..]));
        outputs::mainfn_append(&format!("   ldx #>{}", &sub_res[1..]));
        outputs::mainfn_append("   jsr _minus_equals__u16_u8d");
    } else {
        outputs::mainfn_append(&format!("   lda #<{sub_res}"));
        outputs::mainfn_append("   sta ZP_PTR_2");
        outputs::mainfn_append(&format!("   lda #>{sub_res}"));
        outputs::mainfn_append("   sta ZP_PTR_2+1");
        //
        outputs::mainfn_append("   jsr _minus_equals__u16_u16");
    }
    outputs::mainfn_append("");

    return Ok(());
}

fn as_types_i24_i24(part: LinePart) -> Result<(), VError> {
    let varname = part.get_next().next;
    let varname_part = part.get_next();
    let varname_res: String;
    let sub = varname_part.get_next().next;
    let sub_part = varname_part.get_next();
    let sub_res: String;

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

    if !fn_args::is_type_i24(&sub_part) {
        return errmsg(
            part.ln_no,
            &format!("Expected a i24 type; got `{}` instead.", sub),
        );
    }
    match fn_args::get_i24_value_str(&sub_part) {
        Some(val_str) => {
            sub_res = val_str;
        }
        None => {
            return errmsg(
                part.ln_no,
                &format!("Failed to get i24 value of `{}`", sub_part.next),
            );
        }
    };

    outputs::mainfn_append(&format!("   ; minus_equals__i24_i24 {varname} {sub}"));

    outputs::mainfn_append(&format!("   lda #<{varname_res}"));
    outputs::mainfn_append("   sta ZP_PTR_1");
    outputs::mainfn_append(&format!("   lda #>{varname_res}"));
    outputs::mainfn_append("   sta ZP_PTR_1+1");

    if sub_res.starts_with("#") {
        builtins::mark_as_used("minus_equals__u24_u24d");

        let sub_val = &sub_res[1..].parse::<i64>().unwrap();
        let sub_hexstr: String = format!("{:06X}", sub_val);
        // b0 is the low byte
        let sub_hex_b0 = &sub_hexstr[4..6];
        // b1 is the med byte
        let sub_hex_b1 = &sub_hexstr[2..4];
        // b2 is the high byte
        let sub_hex_b2 = &sub_hexstr[0..2];

        outputs::mainfn_append(&format!("   lda #${sub_hex_b0}"));
        outputs::mainfn_append("   sta r0");
        outputs::mainfn_append(&format!("   lda #${sub_hex_b1}"));
        outputs::mainfn_append("   sta r0+1");
        outputs::mainfn_append(&format!("   lda #${sub_hex_b2}"));
        outputs::mainfn_append("   sta r0+2");
        //
        outputs::mainfn_append("   jsr _minus_equals__u24_u24d");
    } else {
        builtins::mark_as_used("minus_equals__u24_u24");

        outputs::mainfn_append(&format!("   lda #<{sub_res}"));
        outputs::mainfn_append("   sta ZP_PTR_2");
        outputs::mainfn_append(&format!("   lda #>{sub_res}"));
        outputs::mainfn_append("   sta ZP_PTR_2+1");
        //
        outputs::mainfn_append("   jsr _minus_equals__u24_u24");
    }
    outputs::mainfn_append("");

    return Ok(());
}

fn as_types_u8_u8(part: LinePart) -> Result<(), VError> {
    let varname = part.get_next().next;
    let varname_part = part.get_next();
    let sub = varname_part.get_next().next;
    let sub_part = varname_part.get_next();
    let resolved: String;

    if !varname_part.is_varname() {
        return errmsg(part.ln_no, &format!("Expected varname, got `{}`", varname));
    }

    //------------------------------------------------------------------------//
    // Extract the variable name                                              //
    //------------------------------------------------------------------------//
    let varname_full = get::var_fullname(&varname);
    match outputs::get_vartype(&varname_full) {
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

    if !fn_args::is_type_u8(&sub_part) {
        return Err(VError::Handled);
    }
    match fn_args::get_u8_value_str(&sub_part) {
        Some(val_str) => {
            resolved = val_str;
        }
        None => {
            return Err(VError::Handled);
        }
    };

    outputs::mainfn_append(&format!("   ; minus_equals__u8_u8 {} {}", varname, sub));
    outputs::mainfn_append(&format!("   lda {}", varname_full));
    outputs::mainfn_append("   sec ; set carry");
    outputs::mainfn_append(&format!("   sbc {}", resolved));
    outputs::mainfn_append(&format!("   sta {}", varname_full));
    outputs::mainfn_append("");

    return Ok(());
}

fn as_types_u16_u8(part: LinePart) -> Result<(), VError> {
    let varname = part.get_next().next;
    let varname_part = part.get_next();
    let varname_res: String;
    let sub = varname_part.get_next().next;
    let sub_part = varname_part.get_next();
    let sub_res: String;

    builtins::mark_as_used(&part.next);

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

    outputs::mainfn_append(&format!("   ; minus_equals__u16_u8 {varname} {sub}"));

    if sub_part.is_varname() {
        sub_res = get::var_fullname(&sub);

        match outputs::get_vartype(&sub_res) {
            Some(vtype) => {
                if vtype != "u8" {
                    warnmsg(
                        part.ln_no,
                        &format!(
                            "Expected a u8 type; got `{}`, which is type `{}`",
                            sub, vtype
                        ),
                    )
                }
            }
            None => {}
        }

        outputs::mainfn_append(&format!("   lda #<{varname_res}"));
        outputs::mainfn_append("   sta ZP_PTR_1");
        outputs::mainfn_append(&format!("   lda #>{varname_res}"));
        outputs::mainfn_append("   sta ZP_PTR_1+1");
        //
        outputs::mainfn_append(&format!("   lda #<{sub_res}"));
        outputs::mainfn_append("   sta ZP_PTR_2");
        outputs::mainfn_append(&format!("   lda #>{sub_res}"));
        outputs::mainfn_append("   sta ZP_PTR_2+1");
        //
        outputs::mainfn_append("   jsr _minus_equals__u16_u8");
    } else {
        let sub_val = sub.parse::<i64>().unwrap();
        if sub_val <= 0xFF {
            outputs::mainfn_append(&format!("   lda #<{varname_res}"));
            outputs::mainfn_append("   sta ZP_PTR_1");
            outputs::mainfn_append(&format!("   lda #>{varname_res}"));
            outputs::mainfn_append("   sta ZP_PTR_1+1");
            //
            outputs::mainfn_append(&format!("   lda #{sub}"));
            outputs::mainfn_append("   jsr _minus_equals__u16_u8d");
        } else {
            return errmsg(
                part.ln_no,
                &format!("Direct subtraction of U8 value `{}` exceeds bounds.", sub),
            );
        }
    }
    outputs::mainfn_append("");

    return Ok(());
}

fn as_types_u16_u16(part: LinePart) -> Result<(), VError> {
    let varname = part.get_next().next;
    let varname_part = part.get_next();
    let varname_res: String;
    let sub = varname_part.get_next().next;
    let sub_part = varname_part.get_next();
    let sub_res: String;

    builtins::mark_as_used(&part.next);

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

    outputs::mainfn_append(&format!("   ; minus_equals__u16_u16 {varname} {sub}"));

    if sub_part.is_varname() {
        sub_res = get::var_fullname(&sub);

        match outputs::get_vartype(&sub_res) {
            Some(vtype) => {
                if vtype != "u16" {
                    warnmsg(
                        part.ln_no,
                        &format!(
                            "Expected a u16 type; got `{}`, which is type `{}`",
                            sub, vtype
                        ),
                    )
                }
            }
            None => {}
        }

        outputs::mainfn_append(&format!("   lda #<{varname_res}"));
        outputs::mainfn_append("   sta ZP_PTR_1");
        outputs::mainfn_append(&format!("   lda #>{varname_res}"));
        outputs::mainfn_append("   sta ZP_PTR_1+1");
        //
        outputs::mainfn_append(&format!("   lda #<{sub_res}"));
        outputs::mainfn_append("   sta ZP_PTR_2");
        outputs::mainfn_append(&format!("   lda #>{sub_res}"));
        outputs::mainfn_append("   sta ZP_PTR_2+1");
        //
        outputs::mainfn_append("   jsr _minus_equals__u16_u16");
    } else {
        let sub_val = sub.parse::<i64>().unwrap();
        if sub_val <= 0xFF {
            outputs::mainfn_append(&format!("   lda #<{varname_res}"));
            outputs::mainfn_append("   sta ZP_PTR_1");
            outputs::mainfn_append(&format!("   lda #>{varname_res}"));
            outputs::mainfn_append("   sta ZP_PTR_1+1");
            //
            outputs::mainfn_append(&format!("   lda #{sub}"));
            outputs::mainfn_append("   jsr _minus_equals__u16_u8d");
        } else if sub_val <= 0xFFFF {
            outputs::mainfn_append(&format!("   lda #<{varname_res}"));
            outputs::mainfn_append("   sta ZP_PTR_1");
            outputs::mainfn_append(&format!("   lda #>{varname_res}"));
            outputs::mainfn_append("   sta ZP_PTR_1+1");
            //
            outputs::mainfn_append(&format!("   lda #<{sub}"));
            outputs::mainfn_append(&format!("   ldx #>{sub}"));
            outputs::mainfn_append("   jsr _minus_equals__u16_u16d");
        } else {
            return errmsg(
                part.ln_no,
                &format!("Direct subtract of u16 value `{}` exceeds bounds.", sub),
            );
        }
    }
    outputs::mainfn_append("");

    return Ok(());
}

fn as_types_u24_u8(part: LinePart) -> Result<(), VError> {
    let varname = part.get_next().next;
    let varname_part = part.get_next();
    let varname_res: String;
    let sub = varname_part.get_next().next;
    let sub_part = varname_part.get_next();
    let sub_res: String;

    builtins::mark_as_used("minus_equals__u24_u24d");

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

    outputs::mainfn_append(&format!("   ; minus_equals__u24_u8 {varname} {sub}"));

    if !fn_args::is_type_u8(&sub_part) {
        return Err(VError::Handled);
    }
    match fn_args::get_u8_value_str(&sub_part) {
        Some(val_str) => {
            sub_res = val_str;
        }
        None => {
            return Err(VError::Handled);
        }
    };

    outputs::mainfn_append(&format!("   lda #<{varname_res}"));
    outputs::mainfn_append("   sta ZP_PTR_1");
    outputs::mainfn_append(&format!("   lda #>{varname_res}"));
    outputs::mainfn_append("   sta ZP_PTR_1+1");
    //
    outputs::mainfn_append(&format!("   lda {sub_res}"));
    outputs::mainfn_append("   sta r0");
    outputs::mainfn_append("   lda #0");
    outputs::mainfn_append("   sta r0+1");
    outputs::mainfn_append("   lda #0");
    outputs::mainfn_append("   sta r0+2");
    //
    outputs::mainfn_append("   jsr _minus_equals__u24_u24d");
    outputs::mainfn_append("");

    return Ok(());
}

fn as_types_u24_u16(part: LinePart) -> Result<(), VError> {
    let varname = part.get_next().next;
    let varname_part = part.get_next();
    let varname_res: String;
    let sub = varname_part.get_next().next;
    let sub_part = varname_part.get_next();
    let sub_res: String;

    builtins::mark_as_used("minus_equals__u24_u24d");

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

    outputs::mainfn_append(&format!("   ; minus_equals__u24_u16 {varname} {sub}"));

    if !fn_args::is_type_u16(&sub_part) {
        return Err(VError::Handled);
    }
    match fn_args::get_u16_value_str(&sub_part) {
        Some(val_str) => {
            sub_res = val_str;
        }
        None => {
            return Err(VError::Handled);
        }
    };

    if sub_part.is_varname() {
        outputs::mainfn_append(&format!("   lda #<{varname_res}"));
        outputs::mainfn_append("   sta ZP_PTR_1");
        outputs::mainfn_append(&format!("   lda #>{varname_res}"));
        outputs::mainfn_append("   sta ZP_PTR_1+1");
        //
        outputs::mainfn_append(&format!("   lda {sub_res}"));
        outputs::mainfn_append("   sta r0");
        outputs::mainfn_append(&format!("   lda {sub_res}+1"));
        outputs::mainfn_append("   sta r0+1");
        outputs::mainfn_append("   lda #0");
        outputs::mainfn_append("   sta r0+2");
        //
        outputs::mainfn_append("   jsr _minus_equals__u24_u24d");
    } else {
        let sub_val = &sub_res[1..].parse::<i64>().unwrap();
        let sub_hexstr: String = format!("{:04X}", sub_val);
        // b0 is the low byte
        let sub_hex_b0 = &sub_hexstr[2..4];
        // b1 is the high byte
        let sub_hex_b1 = &sub_hexstr[0..2];

        outputs::mainfn_append(&format!("   lda #<{varname_res}"));
        outputs::mainfn_append("   sta ZP_PTR_1");
        outputs::mainfn_append(&format!("   lda #>{varname_res}"));
        outputs::mainfn_append("   sta ZP_PTR_1+1");
        //
        outputs::mainfn_append(&format!("   lda #${sub_hex_b0}"));
        outputs::mainfn_append("   sta r0");
        outputs::mainfn_append(&format!("   lda #${sub_hex_b1}"));
        outputs::mainfn_append("   sta r0+1");
        outputs::mainfn_append("   lda #0");
        outputs::mainfn_append("   sta r0+2");
        //
        outputs::mainfn_append("   jsr _minus_equals__u24_u24d");
    }
    outputs::mainfn_append("");

    return Ok(());
}

fn as_types_u24_u24(part: LinePart) -> Result<(), VError> {
    let varname = part.get_next().next;
    let varname_part = part.get_next();
    let varname_res: String;
    let sub = varname_part.get_next().next;
    let sub_part = varname_part.get_next();
    let sub_res: String;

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

    outputs::mainfn_append(&format!("   ; minus_equals__u24_u24 {varname} {sub}"));

    if !fn_args::is_type_u24(&sub_part) {
        return errmsg(
            part.ln_no,
            &format!("Expected a u24 type; got `{}` instead.", sub),
        );
    }
    match fn_args::get_u24_value_str(&sub_part) {
        Some(val_str) => {
            sub_res = val_str;
        }
        None => {
            return errmsg(
                part.ln_no,
                &format!("Failed to get u24 value of `{}`", sub_part.next),
            );
        }
    };

    if sub_res.starts_with("#") {
        builtins::mark_as_used("minus_equals__u24_u24d");

        let sub_val = &sub_res[1..].parse::<i64>().unwrap();
        let sub_hexstr: String = format!("{:06X}", sub_val);
        // b0 is the low byte
        let sub_hex_b0 = &sub_hexstr[4..6];
        // b1 is the med byte
        let sub_hex_b1 = &sub_hexstr[2..4];
        // b2 is the high byte
        let sub_hex_b2 = &sub_hexstr[0..2];

        outputs::mainfn_append(&format!("   lda #<{varname_res}"));
        outputs::mainfn_append("   sta ZP_PTR_1");
        outputs::mainfn_append(&format!("   lda #>{varname_res}"));
        outputs::mainfn_append("   sta ZP_PTR_1+1");
        //
        outputs::mainfn_append(&format!("   lda #${sub_hex_b0}"));
        outputs::mainfn_append("   sta r0");
        outputs::mainfn_append(&format!("   lda #${sub_hex_b1}"));
        outputs::mainfn_append("   sta r0+1");
        outputs::mainfn_append(&format!("   lda #${sub_hex_b2}"));
        outputs::mainfn_append("   sta r0+2");
        //
        outputs::mainfn_append("   jsr _minus_equals__u24_u24d");
    } else {
        builtins::mark_as_used("minus_equals__u24_u24");

        outputs::mainfn_append(&format!("   lda #<{varname_res}"));
        outputs::mainfn_append("   sta ZP_PTR_1");
        outputs::mainfn_append(&format!("   lda #>{varname_res}"));
        outputs::mainfn_append("   sta ZP_PTR_1+1");
        //
        outputs::mainfn_append(&format!("   lda #<{sub_res}"));
        outputs::mainfn_append("   sta ZP_PTR_2");
        outputs::mainfn_append(&format!("   lda #>{sub_res}"));
        outputs::mainfn_append("   sta ZP_PTR_2+1");
        //
        outputs::mainfn_append("   jsr _minus_equals__u24_u24");
    }
    outputs::mainfn_append("");

    return Ok(());
}

pub fn now(part: LinePart) -> Result<(), VError> {
    match &part.next[..] {
        "minus_equals__i8_i8" => {
            return as_types_i8_i8(part);
        }
        //--------------------------------------------------------------------//
        "minus_equals__i16_i16" => {
            return as_types_i16_i16(part);
        }
        //--------------------------------------------------------------------//
        "minus_equals__i24_i24" => {
            return as_types_i24_i24(part);
        }
        //--------------------------------------------------------------------//
        "minus_equals__u8_u8" => {
            return as_types_u8_u8(part);
        }
        //--------------------------------------------------------------------//
        "minus_equals__u16_u8" => {
            return as_types_u16_u8(part);
        }
        "minus_equals__u16_u16" => {
            return as_types_u16_u16(part);
        }
        //--------------------------------------------------------------------//
        "minus_equals__u24_u8" => {
            return as_types_u24_u8(part);
        }
        "minus_equals__u24_u16" => {
            return as_types_u24_u16(part);
        }
        "minus_equals__u24_u24" => {
            return as_types_u24_u24(part);
        }
        //--------------------------------------------------------------------//
        _ => {
            return errmsg(
                part.ln_no,
                &format!("Unhandled builtin function variant `{}`.", part.next),
            );
        }
    }
}
