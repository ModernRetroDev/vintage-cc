use crate::vll::builtins;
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
    let sub = varname_part.get_next().next;
    let sub_part = varname_part.get_next();
    let resolved: String;

    builtins::mark_as_used(&part.next);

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

    outputs::mainfn_append(&format!("   ; modulus_equals__i8 {} {}", varname, sub));
    outputs::mainfn_append(&format!("   lda {}", varname_full));
    outputs::mainfn_append(&format!("   ldy {}", resolved));
    outputs::mainfn_append("   jsr _modulus_equals__i8");
    outputs::mainfn_append(&format!("   sta {}", varname_full));
    outputs::mainfn_append("");

    return Ok(());
}

fn as_type_i16(part: LinePart) -> Result<(), VError> {
    let varname = part.get_next().next;
    let varname_part = part.get_next();
    let varname_res: String;
    let mmod = varname_part.get_next().next;
    let mod_part = varname_part.get_next();
    let mod_res: String;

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

    if !fn_args::is_type_i16(&mod_part) {
        return Err(VError::Handled);
    }
    match fn_args::get_i16_value_str(&mod_part) {
        Some(val_str) => {
            mod_res = val_str;
        }
        None => {
            return Err(VError::Handled);
        }
    };

    outputs::mainfn_append(&format!("   ; modulus_equals__i16 {varname} {mmod}"));
    //
    outputs::mainfn_append(&format!("   lda #<{varname_res}"));
    outputs::mainfn_append("   sta ZP_PTR_1");
    outputs::mainfn_append(&format!("   lda #>{varname_res}"));
    outputs::mainfn_append("   sta ZP_PTR_1+1");

    if mod_res.starts_with("#") {
        outputs::mainfn_append(&format!("   lda #<{}", &mod_res[1..]));
        outputs::mainfn_append("   sta r0");
        outputs::mainfn_append(&format!("   lda #>{}", &mod_res[1..]));
        outputs::mainfn_append("   sta r0+1");
        //
        outputs::mainfn_append(&format!("   lda #<r0"));
        outputs::mainfn_append("   sta ZP_PTR_2");
        outputs::mainfn_append(&format!("   lda #>r0"));
        outputs::mainfn_append("   sta ZP_PTR_2+1");
    } else {
        outputs::mainfn_append(&format!("   lda #<{mod_res}"));
        outputs::mainfn_append("   sta ZP_PTR_2");
        outputs::mainfn_append(&format!("   lda #>{mod_res}"));
        outputs::mainfn_append("   sta ZP_PTR_2+1");
    }

    outputs::mainfn_append("   jsr _modulus_equals__i16");
    outputs::mainfn_append("");

    return Ok(());
}

fn as_type_i24(part: LinePart) -> Result<(), VError> {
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
            &format!("Expected an i24 type; got `{}` instead.", sub),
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

    outputs::mainfn_append(&format!("   ; modulus_equals__i24 {varname} {sub}"));
    //
    outputs::mainfn_append(&format!("   lda #<{varname_res}"));
    outputs::mainfn_append("   sta ZP_PTR_1");
    outputs::mainfn_append(&format!("   lda #>{varname_res}"));
    outputs::mainfn_append("   sta ZP_PTR_1+1");

    if sub_res.starts_with("#") {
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
        outputs::mainfn_append(&format!("   lda #<r0"));
        outputs::mainfn_append("   sta ZP_PTR_2");
        outputs::mainfn_append(&format!("   lda #>r0"));
        outputs::mainfn_append("   sta ZP_PTR_2+1");
    } else {
        outputs::mainfn_append(&format!("   lda #<{sub_res}"));
        outputs::mainfn_append("   sta ZP_PTR_2");
        outputs::mainfn_append(&format!("   lda #>{sub_res}"));
        outputs::mainfn_append("   sta ZP_PTR_2+1");
    }
    outputs::mainfn_append("   jsr _modulus_equals__i24");
    outputs::mainfn_append("");

    return Ok(());
}

fn as_type_u8(part: LinePart) -> Result<(), VError> {
    let varname = part.get_next().next;
    let varname_part = part.get_next();
    let sub = varname_part.get_next().next;
    let sub_part = varname_part.get_next();
    let resolved: String;

    builtins::mark_as_used(&part.next);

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

    outputs::mainfn_append(&format!("   ; modulus_equals__u8 {} {}", varname, sub));
    outputs::mainfn_append(&format!("   lda {}", varname_full));
    outputs::mainfn_append(&format!("   ldy {}", resolved));
    outputs::mainfn_append("   jsr _modulus_equals__u8");
    outputs::mainfn_append(&format!("   sta {}", varname_full));
    outputs::mainfn_append("");

    return Ok(());
}

fn as_type_u16(part: LinePart) -> Result<(), VError> {
    let varname = part.get_next().next;
    let varname_part = part.get_next();
    let varname_res: String;
    let sub = varname_part.get_next().next;
    let mod_part = varname_part.get_next();
    let mod_res: String;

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

    if !fn_args::is_type_u16(&mod_part) {
        return errmsg(
            part.ln_no,
            &format!("Expected a u16 type; got `{}` instead.", mod_part.next),
        );
    }
    match fn_args::get_u16_value_str(&mod_part) {
        Some(val_str) => {
            mod_res = val_str;
        }
        None => {
            return errmsg(
                part.ln_no,
                &format!("Failed to get u16 value of `{}`", mod_part.next),
            );
        }
    };

    outputs::mainfn_append(&format!("   ; modulus_equals__u16 {varname} {sub}"));
    //
    outputs::mainfn_append(&format!("   lda #<{varname_res}"));
    outputs::mainfn_append("   sta ZP_PTR_1");
    outputs::mainfn_append(&format!("   lda #>{varname_res}"));
    outputs::mainfn_append("   sta ZP_PTR_1+1");

    if mod_res.starts_with("#") {
        outputs::mainfn_append(&format!("   lda #<{}", &mod_res[1..]));
        outputs::mainfn_append("   sta r0");
        outputs::mainfn_append(&format!("   lda #>{}", &mod_res[1..]));
        outputs::mainfn_append("   sta r0+1");
        //
        outputs::mainfn_append(&format!("   lda #<r0"));
        outputs::mainfn_append("   sta ZP_PTR_2");
        outputs::mainfn_append(&format!("   lda #>r0"));
        outputs::mainfn_append("   sta ZP_PTR_2+1");
    } else {
        outputs::mainfn_append(&format!("   lda #<{mod_res}"));
        outputs::mainfn_append("   sta ZP_PTR_2");
        outputs::mainfn_append(&format!("   lda #>{mod_res}"));
        outputs::mainfn_append("   sta ZP_PTR_2+1");
    }

    outputs::mainfn_append("   jsr _modulus_equals__u16");
    outputs::mainfn_append("");

    return Ok(());
}

fn as_type_u24(part: LinePart) -> Result<(), VError> {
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

    outputs::mainfn_append(&format!("   ; modulus_equals__u24 {varname} {sub}"));
    //
    outputs::mainfn_append(&format!("   lda #<{varname_res}"));
    outputs::mainfn_append("   sta ZP_PTR_1");
    outputs::mainfn_append(&format!("   lda #>{varname_res}"));
    outputs::mainfn_append("   sta ZP_PTR_1+1");

    if sub_res.starts_with("#") {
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
        outputs::mainfn_append(&format!("   lda #<r0"));
        outputs::mainfn_append("   sta ZP_PTR_2");
        outputs::mainfn_append(&format!("   lda #>r0"));
        outputs::mainfn_append("   sta ZP_PTR_2+1");
    } else {
        outputs::mainfn_append(&format!("   lda #<{sub_res}"));
        outputs::mainfn_append("   sta ZP_PTR_2");
        outputs::mainfn_append(&format!("   lda #>{sub_res}"));
        outputs::mainfn_append("   sta ZP_PTR_2+1");
    }
    outputs::mainfn_append("   jsr _modulus_equals__u24");
    outputs::mainfn_append("");

    return Ok(());
}

pub fn now(part: LinePart) -> Result<(), VError> {
    match &part.next[..] {
        "modulus_equals__i8" => {
            return as_type_i8(part);
        }
        "modulus_equals__i16" => {
            return as_type_i16(part);
        }
        "modulus_equals__i24" => {
            return as_type_i24(part);
        }
        //--------------------------------------------------------------------//
        "modulus_equals__u8" => {
            return as_type_u8(part);
        }
        "modulus_equals__u16" => {
            return as_type_u16(part);
        }
        "modulus_equals__u24" => {
            return as_type_u24(part);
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
