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
    let adder = varname_part.get_next().next;
    let adder_part = varname_part.get_next();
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

    if !fn_args::is_type_i8(&adder_part) {
        return Err(VError::Handled);
    }
    match fn_args::get_i8_value_str(&adder_part) {
        Some(val_str) => {
            resolved = val_str;
        }
        None => {
            return Err(VError::Handled);
        }
    };

    outputs::mainfn_append(&format!("   ; plus_equals__i8_i8 {} {}", varname, adder));
    outputs::mainfn_append(&format!("   lda {}", varname_full));
    outputs::mainfn_append("   clc ; clear carry");
    outputs::mainfn_append(&format!("   adc {}", resolved));
    outputs::mainfn_append(&format!("   sta {}", varname_full));
    outputs::mainfn_append("");

    return Ok(());
}

fn as_types_i16_i8(part: LinePart) -> Result<(), VError> {
    let varname = part.get_next().next;
    let varname_part = part.get_next();
    let varname_res: String;
    let adder = varname_part.get_next().next;
    let adder_part = varname_part.get_next();
    let adder_res: String;

    builtins::mark_as_used("plus_equals__u16_u8");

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

    if !fn_args::is_type_i8(&adder_part) {
        return Err(VError::Handled);
    }
    match fn_args::get_i8_value_str(&adder_part) {
        Some(val_str) => {
            adder_res = val_str;
        }
        None => {
            return Err(VError::Handled);
        }
    };

    outputs::mainfn_append(&format!("   ; plus_equals__i16_i8 {varname} {adder}"));

    outputs::mainfn_append(&format!("   lda #<{varname_res}"));
    outputs::mainfn_append("   sta ZP_PTR_1");
    outputs::mainfn_append(&format!("   lda #>{varname_res}"));
    outputs::mainfn_append("   sta ZP_PTR_1+1");

    if adder_res.starts_with("#") {
        outputs::mainfn_append(&format!("   lda {adder_res}"));
        outputs::mainfn_append("   jsr _plus_equals__u16_u8d");
    } else {
        outputs::mainfn_append(&format!("   lda #<{adder_res}"));
        outputs::mainfn_append("   sta ZP_PTR_2");
        outputs::mainfn_append(&format!("   lda #>{adder_res}"));
        outputs::mainfn_append("   sta ZP_PTR_2+1");
        //
        outputs::mainfn_append("   jsr _plus_equals__u16_u8");
    }
    outputs::mainfn_append("");

    return Ok(());
}

fn as_types_i16_i16(part: LinePart) -> Result<(), VError> {
    let varname = part.get_next().next;
    let varname_part = part.get_next();
    let varname_res: String;
    let adder = varname_part.get_next().next;
    let adder_part = varname_part.get_next();
    let adder_res: String;

    builtins::mark_as_used("plus_equals__u16_u16");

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

    if !fn_args::is_type_i16(&adder_part) {
        return Err(VError::Handled);
    }
    match fn_args::get_i16_value_str(&adder_part) {
        Some(val_str) => {
            adder_res = val_str;
        }
        None => {
            return Err(VError::Handled);
        }
    };

    outputs::mainfn_append(&format!("   ; plus_equals__i16_i16 {varname} {adder}"));

    outputs::mainfn_append(&format!("   lda #<{varname_res}"));
    outputs::mainfn_append("   sta ZP_PTR_1");
    outputs::mainfn_append(&format!("   lda #>{varname_res}"));
    outputs::mainfn_append("   sta ZP_PTR_1+1");

    if adder_res.starts_with("#") {
        outputs::mainfn_append(&format!("   lda #<{}", &adder_res[1..]));
        outputs::mainfn_append(&format!("   ldx #>{}", &adder_res[1..]));
        outputs::mainfn_append("   jsr _plus_equals__u16_u16d");
    } else {
        outputs::mainfn_append(&format!("   lda #<{adder_res}"));
        outputs::mainfn_append("   sta ZP_PTR_2");
        outputs::mainfn_append(&format!("   lda #>{adder_res}"));
        outputs::mainfn_append("   sta ZP_PTR_2+1");
        //
        outputs::mainfn_append("   jsr _plus_equals__u16_u16");
    }
    outputs::mainfn_append("");

    return Ok(());
}

fn as_types_i24_i8(part: LinePart) -> Result<(), VError> {
    let varname = part.get_next().next;
    let varname_part = part.get_next();
    let varname_res: String;
    let adder = varname_part.get_next().next;
    let adder_part = varname_part.get_next();
    let adder_res: String;

    builtins::mark_as_used("plus_equals__u24_u24d");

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

    if !fn_args::is_type_i8(&adder_part) {
        return Err(VError::Handled);
    }
    match fn_args::get_i8_value_str(&adder_part) {
        Some(val_str) => {
            adder_res = val_str;
        }
        None => {
            return Err(VError::Handled);
        }
    };

    outputs::mainfn_append(&format!("   ; plus_equals__i24_i8 {varname} {adder}"));

    outputs::mainfn_append(&format!("   lda #<{varname_res}"));
    outputs::mainfn_append("   sta ZP_PTR_1");
    outputs::mainfn_append(&format!("   lda #>{varname_res}"));
    outputs::mainfn_append("   sta ZP_PTR_1+1");
    //
    outputs::mainfn_append(&format!("   lda {adder_res}"));
    outputs::mainfn_append("   sta r0");
    outputs::mainfn_append("   lda #0");
    outputs::mainfn_append("   sta r0+1");
    outputs::mainfn_append("   sta r0+2");
    //
    outputs::mainfn_append("   jsr _plus_equals__u24_u24d");

    return Ok(());
}

fn as_types_i24_i16(part: LinePart) -> Result<(), VError> {
    let varname = part.get_next().next;
    let varname_part = part.get_next();
    let varname_res: String;
    let adder = varname_part.get_next().next;
    let adder_part = varname_part.get_next();
    let adder_res: String;

    builtins::mark_as_used("plus_equals__u24_u24d");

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
                        "Expected an i24 type; got `{}`, which is type `{}`",
                        varname, vtype
                    ),
                )
            }
        }
        None => {}
    }

    if !fn_args::is_type_i16(&adder_part) {
        return Err(VError::Handled);
    }
    match fn_args::get_i16_value_str(&adder_part) {
        Some(val_str) => {
            adder_res = val_str;
        }
        None => {
            return Err(VError::Handled);
        }
    };

    outputs::mainfn_append(&format!("   ; plus_equals__i24_i16 {varname} {adder}"));

    outputs::mainfn_append(&format!("   lda #<{varname_res}"));
    outputs::mainfn_append("   sta ZP_PTR_1");
    outputs::mainfn_append(&format!("   lda #>{varname_res}"));
    outputs::mainfn_append("   sta ZP_PTR_1+1");

    if adder_res.starts_with("#") {
        outputs::mainfn_append(&format!("   lda #<{}", &adder_res[1..]));
        outputs::mainfn_append("   sta r0");
        outputs::mainfn_append(&format!("   ldx #>{}", &adder_res[1..]));
        outputs::mainfn_append("   sta r0+1");
        outputs::mainfn_append("   lda #0");
        outputs::mainfn_append("   sta r0+2");
        outputs::mainfn_append("   jsr _plus_equals__u24_u24d");
    } else {
        outputs::mainfn_append(&format!("   lda {adder_res}"));
        outputs::mainfn_append("   sta r0");
        outputs::mainfn_append(&format!("   lda {adder_res}+1"));
        outputs::mainfn_append("   sta r0+1");
        outputs::mainfn_append("   lda #0");
        outputs::mainfn_append("   sta r0+2");
        //
        outputs::mainfn_append("   jsr _plus_equals__u24_u24d");
    }
    outputs::mainfn_append("");

    return Ok(());
}

fn as_types_i24_i24(part: LinePart) -> Result<(), VError> {
    let varname = part.get_next().next;
    let varname_part = part.get_next();
    let varname_res: String;
    let adder = varname_part.get_next().next;
    let adder_part = varname_part.get_next();
    let adder_res: String;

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

    if !fn_args::is_type_i24(&adder_part) {
        return errmsg(
            part.ln_no,
            &format!("Expected an i24 type; got `{}` instead.", adder),
        );
    }
    match fn_args::get_i24_value_str(&adder_part) {
        Some(val_str) => {
            adder_res = val_str;
        }
        None => {
            return errmsg(
                part.ln_no,
                &format!("Failed to get i24 value of `{}`", adder_part.next),
            );
        }
    };

    outputs::mainfn_append(&format!("   ; plus_equals__i24_i24 {varname} {adder}"));

    outputs::mainfn_append(&format!("   lda #<{varname_res}"));
    outputs::mainfn_append("   sta ZP_PTR_1");
    outputs::mainfn_append(&format!("   lda #>{varname_res}"));
    outputs::mainfn_append("   sta ZP_PTR_1+1");

    if adder_res.starts_with("#") {
        builtins::mark_as_used("plus_equals__u24_u24d");

        let adder_val = &adder_res[1..].parse::<i64>().unwrap();
        let adder_hexstr: String = format!("{:06X}", adder_val);
        // b0 is the low byte
        let adder_hex_b0 = &adder_hexstr[4..6];
        // b1 is the med byte
        let adder_hex_b1 = &adder_hexstr[2..4];
        // b2 is the high byte
        let adder_hex_b2 = &adder_hexstr[0..2];

        outputs::mainfn_append(&format!("   lda #${adder_hex_b0}"));
        outputs::mainfn_append("   sta r0");
        outputs::mainfn_append(&format!("   lda #${adder_hex_b1}"));
        outputs::mainfn_append("   sta r0+1");
        outputs::mainfn_append(&format!("   lda #${adder_hex_b2}"));
        outputs::mainfn_append("   sta r0+2");
        //
        outputs::mainfn_append("   jsr _plus_equals__u24_u24d");
    } else {
        builtins::mark_as_used("plus_equals__u24_u24");

        outputs::mainfn_append(&format!("   lda #<{adder_res}"));
        outputs::mainfn_append("   sta ZP_PTR_2");
        outputs::mainfn_append(&format!("   lda #>{adder_res}"));
        outputs::mainfn_append("   sta ZP_PTR_2+1");
        //
        outputs::mainfn_append("   jsr _plus_equals__u24_u24");
    }
    outputs::mainfn_append("");

    return Ok(());
}

fn as_types_u8_u8(part: LinePart) -> Result<(), VError> {
    let varname = part.get_next().next;
    let varname_part = part.get_next();
    let adder = varname_part.get_next().next;
    let adder_part = varname_part.get_next();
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

    if !fn_args::is_type_u8(&adder_part) {
        return Err(VError::Handled);
    }
    match fn_args::get_u8_value_str(&adder_part) {
        Some(val_str) => {
            resolved = val_str;
        }
        None => {
            return Err(VError::Handled);
        }
    };

    outputs::mainfn_append(&format!("   ; plus_equals__u8_u8 {} {}", varname, adder));
    outputs::mainfn_append(&format!("   lda {}", varname_full));
    outputs::mainfn_append("   clc ; clear carry");
    outputs::mainfn_append(&format!("   adc {}", resolved));
    outputs::mainfn_append(&format!("   sta {}", varname_full));
    outputs::mainfn_append("");

    return Ok(());
}

fn as_types_ptr_u8(part: LinePart) -> Result<(), VError> {
    let varname = part.get_next().next;
    let varname_part = part.get_next();
    let varname_res: String;
    let adder = varname_part.get_next().next;
    let adder_part = varname_part.get_next();
    let adder_res: String;

    builtins::mark_as_used("plus_equals__u16_u8");

    if !varname_part.is_varname() {
        return errmsg(part.ln_no, &format!("Expected varname, got `{}`", varname));
    }

    //------------------------------------------------------------------------//
    // Extract the variable name                                              //
    //------------------------------------------------------------------------//
    varname_res = get::var_fullname(&varname);
    match outputs::get_vartype(&varname_res) {
        Some(vtype) => {
            if !(vtype == "ptr" || vtype.ends_with(":ptr")) {
                warnmsg(
                    part.ln_no,
                    &format!(
                        "Expected a ptr type; got `{}`, which is type `{}`",
                        varname, vtype
                    ),
                )
            }
        }
        None => {}
    }

    outputs::mainfn_append(&format!("   ; plus_equals__ptr_u8 {varname} {adder}"));

    if adder_part.is_varname() {
        adder_res = get::var_fullname(&adder);

        match outputs::get_vartype(&adder_res) {
            Some(vtype) => {
                if vtype != "u8" {
                    warnmsg(
                        part.ln_no,
                        &format!(
                            "Expected a u8 type; got `{}`, which is type `{}`",
                            adder, vtype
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
        outputs::mainfn_append(&format!("   lda #<{adder_res}"));
        outputs::mainfn_append("   sta ZP_PTR_2");
        outputs::mainfn_append(&format!("   lda #>{adder_res}"));
        outputs::mainfn_append("   sta ZP_PTR_2+1");
        //
        outputs::mainfn_append("   jsr _plus_equals__u16_u8");
    } else {
        let adder_val = adder.parse::<i64>().unwrap();
        if adder_val <= 0xFF {
            outputs::mainfn_append(&format!("   lda #<{varname_res}"));
            outputs::mainfn_append("   sta ZP_PTR_1");
            outputs::mainfn_append(&format!("   lda #>{varname_res}"));
            outputs::mainfn_append("   sta ZP_PTR_1+1");
            //
            outputs::mainfn_append(&format!("   lda #{adder}"));
            outputs::mainfn_append("   jsr _plus_equals__u16_u8d");
        } else {
            return errmsg(
                part.ln_no,
                &format!("Direct add of U8 value `{}` exceeds bounds.", adder),
            );
        }
    }
    outputs::mainfn_append("");

    return Ok(());
}

fn as_types_u16_u8(part: LinePart) -> Result<(), VError> {
    let varname = part.get_next().next;
    let varname_part = part.get_next();
    let varname_res: String;
    let adder = varname_part.get_next().next;
    let adder_part = varname_part.get_next();
    let adder_res: String;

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

    outputs::mainfn_append(&format!("   ; plus_equals__u16_u8 {varname} {adder}"));

    if adder_part.is_varname() {
        adder_res = get::var_fullname(&adder);

        match outputs::get_vartype(&adder_res) {
            Some(vtype) => {
                if vtype != "u8" {
                    warnmsg(
                        part.ln_no,
                        &format!(
                            "Expected a u8 type; got `{}`, which is type `{}`",
                            adder, vtype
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
        outputs::mainfn_append(&format!("   lda #<{adder_res}"));
        outputs::mainfn_append("   sta ZP_PTR_2");
        outputs::mainfn_append(&format!("   lda #>{adder_res}"));
        outputs::mainfn_append("   sta ZP_PTR_2+1");
        //
        outputs::mainfn_append("   jsr _plus_equals__u16_u8");
    } else {
        let adder_val = adder.parse::<i64>().unwrap();
        if adder_val <= 0xFF {
            outputs::mainfn_append(&format!("   lda #<{varname_res}"));
            outputs::mainfn_append("   sta ZP_PTR_1");
            outputs::mainfn_append(&format!("   lda #>{varname_res}"));
            outputs::mainfn_append("   sta ZP_PTR_1+1");
            //
            outputs::mainfn_append(&format!("   lda #{adder}"));
            outputs::mainfn_append("   jsr _plus_equals__u16_u8d");
        } else {
            return errmsg(
                part.ln_no,
                &format!("Direct add of u8 value `{}` exceeds bounds.", adder),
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
    let adder = varname_part.get_next().next;
    let adder_part = varname_part.get_next();
    let adder_res: String;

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

    outputs::mainfn_append(&format!("   ; plus_equals__u16_u16 {varname} {adder}"));

    if adder_part.is_varname() {
        adder_res = get::var_fullname(&adder);

        match outputs::get_vartype(&adder_res) {
            Some(vtype) => {
                if vtype != "u16" {
                    warnmsg(
                        part.ln_no,
                        &format!(
                            "Expected a u16 type; got `{}`, which is type `{}`",
                            adder, vtype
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
        outputs::mainfn_append(&format!("   lda #<{adder_res}"));
        outputs::mainfn_append("   sta ZP_PTR_2");
        outputs::mainfn_append(&format!("   lda #>{adder_res}"));
        outputs::mainfn_append("   sta ZP_PTR_2+1");
        //
        outputs::mainfn_append("   jsr _plus_equals__u16_u16");
    } else {
        let adder_val = adder.parse::<i64>().unwrap();
        if adder_val <= 0xFF {
            outputs::mainfn_append(&format!("   lda #<{varname_res}"));
            outputs::mainfn_append("   sta ZP_PTR_1");
            outputs::mainfn_append(&format!("   lda #>{varname_res}"));
            outputs::mainfn_append("   sta ZP_PTR_1+1");
            //
            outputs::mainfn_append(&format!("   lda #{adder}"));
            outputs::mainfn_append("   jsr _plus_equals__u16_u8d");
        } else if adder_val <= 0xFFFF {
            outputs::mainfn_append(&format!("   lda #<{varname_res}"));
            outputs::mainfn_append("   sta ZP_PTR_1");
            outputs::mainfn_append(&format!("   lda #>{varname_res}"));
            outputs::mainfn_append("   sta ZP_PTR_1+1");
            //
            outputs::mainfn_append(&format!("   lda #<{adder}"));
            outputs::mainfn_append(&format!("   ldx #>{adder}"));
            outputs::mainfn_append("   jsr _plus_equals__u16_u16d");
        } else {
            return errmsg(
                part.ln_no,
                &format!("Direct add of u8 value `{}` exceeds bounds.", adder),
            );
        }
    }
    outputs::mainfn_append("");

    return Ok(());
}

fn as_types_u16ptr_u16(part: LinePart) -> Result<(), VError> {
    let varname = part.get_next().next;
    let varname_part = part.get_next();
    let varname_res: String;
    let adder = varname_part.get_next().next;
    let adder_part = varname_part.get_next();
    let adder_res: String;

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
            if vtype != "u16:ptr" {
                warnmsg(
                    part.ln_no,
                    &format!(
                        "Expected a u16ptr type; got `{}`, which is type `{}`",
                        varname, vtype
                    ),
                )
            }
        }
        None => {}
    }

    outputs::mainfn_append(&format!("   ; plus_equals__u16ptr_u16 {varname} {adder}"));

    if adder_part.is_varname() {
        adder_res = get::var_fullname(&adder);

        match outputs::get_vartype(&adder_res) {
            Some(vtype) => {
                if vtype != "u16" {
                    warnmsg(
                        part.ln_no,
                        &format!(
                            "Expected a u16 type; got `{}`, which is type `{}`",
                            adder, vtype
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
        outputs::mainfn_append(&format!("   lda #<{adder_res}"));
        outputs::mainfn_append("   sta ZP_PTR_2");
        outputs::mainfn_append(&format!("   lda #>{adder_res}"));
        outputs::mainfn_append("   sta ZP_PTR_2+1");
        //
        outputs::mainfn_append("   jsr _plus_equals__u16ptr_u16");
    } else {
        let adder_val = adder.parse::<i64>().unwrap();
        if adder_val <= 0xFF {
            outputs::mainfn_append(&format!("   lda #<{varname_res}"));
            outputs::mainfn_append("   sta ZP_PTR_1");
            outputs::mainfn_append(&format!("   lda #>{varname_res}"));
            outputs::mainfn_append("   sta ZP_PTR_1+1");
            //
            outputs::mainfn_append(&format!("   lda #{adder}"));
            outputs::mainfn_append(&format!("   ldx #0"));
            outputs::mainfn_append("   jsr _plus_equals__u16ptr_u16d");
        } else if adder_val <= 0xFFFF {
            outputs::mainfn_append(&format!("   lda #<{varname_res}"));
            outputs::mainfn_append("   sta ZP_PTR_1");
            outputs::mainfn_append(&format!("   lda #>{varname_res}"));
            outputs::mainfn_append("   sta ZP_PTR_1+1");
            //
            outputs::mainfn_append(&format!("   lda #<{adder}"));
            outputs::mainfn_append(&format!("   ldx #>{adder}"));
            outputs::mainfn_append("   jsr _plus_equals__u16ptr_u16d");
        } else {
            return errmsg(
                part.ln_no,
                &format!("Direct add of u8 value `{}` exceeds bounds.", adder),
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
    let adder = varname_part.get_next().next;
    let adder_part = varname_part.get_next();
    let adder_res: String;

    builtins::mark_as_used("plus_equals__u24_u24d");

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

    outputs::mainfn_append(&format!("   ; plus_equals__u24_u8 {varname} {adder}"));

    if !fn_args::is_type_u8(&adder_part) {
        return Err(VError::Handled);
    }
    match fn_args::get_u8_value_str(&adder_part) {
        Some(val_str) => {
            adder_res = val_str;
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
    outputs::mainfn_append(&format!("   lda {adder_res}"));
    outputs::mainfn_append("   sta r0");
    outputs::mainfn_append("   lda #0");
    outputs::mainfn_append("   sta r0+1");
    outputs::mainfn_append("   lda #0");
    outputs::mainfn_append("   sta r0+2");
    //
    outputs::mainfn_append("   jsr _plus_equals__u24_u24d");
    outputs::mainfn_append("");

    return Ok(());
}

fn as_types_u24_u16(part: LinePart) -> Result<(), VError> {
    let varname = part.get_next().next;
    let varname_part = part.get_next();
    let varname_res: String;
    let adder = varname_part.get_next().next;
    let adder_part = varname_part.get_next();
    let adder_res: String;

    builtins::mark_as_used("plus_equals__u24_u24d");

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

    outputs::mainfn_append(&format!("   ; plus_equals__u24_u16 {varname} {adder}"));

    if !fn_args::is_type_u16(&adder_part) {
        return Err(VError::Handled);
    }
    match fn_args::get_u16_value_str(&adder_part) {
        Some(val_str) => {
            adder_res = val_str;
        }
        None => {
            return Err(VError::Handled);
        }
    };

    if adder_part.is_varname() {
        outputs::mainfn_append(&format!("   lda #<{varname_res}"));
        outputs::mainfn_append("   sta ZP_PTR_1");
        outputs::mainfn_append(&format!("   lda #>{varname_res}"));
        outputs::mainfn_append("   sta ZP_PTR_1+1");
        //
        outputs::mainfn_append(&format!("   lda {adder_res}"));
        outputs::mainfn_append("   sta r0");
        outputs::mainfn_append(&format!("   lda {adder_res}+1"));
        outputs::mainfn_append("   sta r0+1");
        outputs::mainfn_append("   lda #0");
        outputs::mainfn_append("   sta r0+2");
        //
        outputs::mainfn_append("   jsr _plus_equals__u24_u24d");
    } else {
        let adder_val = &adder_res[1..].parse::<i64>().unwrap();
        let adder_hexstr: String = format!("{:04X}", adder_val);
        // b0 is the low byte
        let adder_hex_b0 = &adder_hexstr[2..4];
        // b1 is the high byte
        let adder_hex_b1 = &adder_hexstr[0..2];

        outputs::mainfn_append(&format!("   lda #<{varname_res}"));
        outputs::mainfn_append("   sta ZP_PTR_1");
        outputs::mainfn_append(&format!("   lda #>{varname_res}"));
        outputs::mainfn_append("   sta ZP_PTR_1+1");
        //
        outputs::mainfn_append(&format!("   lda #${adder_hex_b0}"));
        outputs::mainfn_append("   sta r0");
        outputs::mainfn_append(&format!("   lda #${adder_hex_b1}"));
        outputs::mainfn_append("   sta r0+1");
        outputs::mainfn_append("   lda #0");
        outputs::mainfn_append("   sta r0+2");
        //
        outputs::mainfn_append("   jsr _plus_equals__u24_u24d");
    }
    outputs::mainfn_append("");

    return Ok(());
}

fn as_types_u24_u24(part: LinePart) -> Result<(), VError> {
    let varname = part.get_next().next;
    let varname_part = part.get_next();
    let varname_res: String;
    let adder = varname_part.get_next().next;
    let adder_part = varname_part.get_next();
    let adder_res: String;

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

    outputs::mainfn_append(&format!("   ; plus_equals__u24_u24 {varname} {adder}"));

    if !fn_args::is_type_u24(&adder_part) {
        return errmsg(
            part.ln_no,
            &format!("EQUALS: Expected a u24 type; got `{}` instead.", adder),
        );
    }
    match fn_args::get_u24_value_str(&adder_part) {
        Some(val_str) => {
            adder_res = val_str;
        }
        None => {
            return errmsg(
                part.ln_no,
                &format!("Failed to get u24 value of `{}`", adder_part.next),
            );
        }
    };

    if adder_res.starts_with("#") {
        builtins::mark_as_used("plus_equals__u24_u24d");

        let adder_val = &adder_res[1..].parse::<i64>().unwrap();
        let adder_hexstr: String = format!("{:06X}", adder_val);
        // b0 is the low byte
        let adder_hex_b0 = &adder_hexstr[4..6];
        // b1 is the med byte
        let adder_hex_b1 = &adder_hexstr[2..4];
        // b2 is the high byte
        let adder_hex_b2 = &adder_hexstr[0..2];

        outputs::mainfn_append(&format!("   lda #<{varname_res}"));
        outputs::mainfn_append("   sta ZP_PTR_1");
        outputs::mainfn_append(&format!("   lda #>{varname_res}"));
        outputs::mainfn_append("   sta ZP_PTR_1+1");
        //
        outputs::mainfn_append(&format!("   lda #${adder_hex_b0}"));
        outputs::mainfn_append("   sta r0");
        outputs::mainfn_append(&format!("   lda #${adder_hex_b1}"));
        outputs::mainfn_append("   sta r0+1");
        outputs::mainfn_append(&format!("   lda #${adder_hex_b2}"));
        outputs::mainfn_append("   sta r0+2");
        //
        outputs::mainfn_append("   jsr _plus_equals__u24_u24d");
    } else {
        builtins::mark_as_used("plus_equals__u24_u24");

        outputs::mainfn_append(&format!("   lda #<{varname_res}"));
        outputs::mainfn_append("   sta ZP_PTR_1");
        outputs::mainfn_append(&format!("   lda #>{varname_res}"));
        outputs::mainfn_append("   sta ZP_PTR_1+1");
        //
        outputs::mainfn_append(&format!("   lda #<{adder_res}"));
        outputs::mainfn_append("   sta ZP_PTR_2");
        outputs::mainfn_append(&format!("   lda #>{adder_res}"));
        outputs::mainfn_append("   sta ZP_PTR_2+1");
        //
        outputs::mainfn_append("   jsr _plus_equals__u24_u24");
    }
    outputs::mainfn_append("");

    return Ok(());
}

pub fn now(part: LinePart) -> Result<(), VError> {
    match &part.next[..] {
        "plus_equals__i8_i8" => {
            return as_types_i8_i8(part);
        }
        //--------------------------------------------------------------------//
        "plus_equals__i16_i8" => {
            return as_types_i16_i8(part);
        }
        "plus_equals__i16_i16" => {
            return as_types_i16_i16(part);
        }
        //--------------------------------------------------------------------//
        "plus_equals__i24_i8" => {
            return as_types_i24_i8(part);
        }
        "plus_equals__i24_i16" => {
            return as_types_i24_i16(part);
        }
        "plus_equals__i24_i24" => {
            return as_types_i24_i24(part);
        }
        //--------------------------------------------------------------------//
        "plus_equals__u8_u8" => {
            return as_types_u8_u8(part);
        }
        "plus_equals__ptr_u8" => {
            return as_types_ptr_u8(part);
        }
        //--------------------------------------------------------------------//
        "plus_equals__u16_u8" => {
            return as_types_u16_u8(part);
        }
        "plus_equals__u16_u16" => {
            return as_types_u16_u16(part);
        }
        "plus_equals__u16ptr_u16" => {
            return as_types_u16ptr_u16(part);
        }
        //--------------------------------------------------------------------//
        "plus_equals__u24_u8" => {
            return as_types_u24_u8(part);
        }
        "plus_equals__u24_u16" => {
            return as_types_u24_u16(part);
        }
        "plus_equals__u24_u24" => {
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
