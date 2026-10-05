use crate::vll::fn_args;
use crate::vll::get;
use crate::vll::outputs;

use crate::vll::line_part::LinePart;

use crate::vll::errmsg::errmsg;
use crate::vll::errmsg::warnmsg;
use crate::vll::errmsg::VError;

pub fn as_types_i24_bool(part: LinePart) -> Result<(), VError> {
    // set an i24 value from a bool value
    let lhs = part.get_next().next;
    let lhs_part = part.get_next();
    let rhs = lhs_part.get_next().next;
    let rhs_part = lhs_part.get_next();
    let lhs_res: String;
    let rhs_res: String;

    if !lhs_part.is_varname() {
        return errmsg(part.ln_no, &format!("Expected varname, got `{}`", lhs));
    }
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
    if vartype != "i24" {
        warnmsg(
            part.ln_no,
            &format!(
                "Expected an i24 type; got `{}`, which is type `{}`",
                lhs, vartype
            ),
        )
    }

    if rhs_part.is_varname() {
        rhs_res = get::var_fullname(&rhs);
    } else {
        if rhs == "false" {
            rhs_res = format!("#0");
        } else if rhs == "true" {
            rhs_res = format!("#1");
        } else {
            return errmsg(
                part.ln_no,
                &format!("Unsupported bool type `{}`; expected true or false.", lhs),
            );
        }
    }

    outputs::mainfn_append(&format!("   ; equals__i24_bool {} {}", lhs, rhs));
    outputs::mainfn_append(&format!("   lda {}", rhs_res));
    outputs::mainfn_append(&format!("   sta {}", lhs_res));
    outputs::mainfn_append("   lda #0");
    outputs::mainfn_append(&format!("   sta {}+1", lhs_res));
    outputs::mainfn_append(&format!("   sta {}+2", lhs_res));
    outputs::mainfn_append("");

    return Ok(());
}

pub fn as_types_i24_i8(part: LinePart) -> Result<(), VError> {
    // set an i24 value from an i8 value
    let lhs = part.get_next().next;
    let lhs_part = part.get_next();
    let rhs = lhs_part.get_next().next;
    let rhs_part = lhs_part.get_next();
    let lhs_res: String;
    let rhs_res: String;

    if !lhs_part.is_varname() {
        return errmsg(part.ln_no, &format!("Expected varname, got `{}`", lhs));
    }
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
    if vartype != "i24" {
        warnmsg(
            part.ln_no,
            &format!(
                "Expected an i24 type; got `{}`, which is type `{}`",
                lhs, vartype
            ),
        )
    }

    if !fn_args::is_type_i8(&rhs_part) {
        return errmsg(
            part.ln_no,
            &format!("Provided value `{}`, is not of i8 type.", rhs_part.next),
        );
    }
    match fn_args::get_i8_value_str(&rhs_part) {
        Some(val_str) => {
            rhs_res = val_str;
        }
        None => {
            return errmsg(
                part.ln_no,
                &format!("Failed to get i8 value of `{}`", rhs_part.next),
            );
        }
    };

    outputs::mainfn_append(&format!("   ; equals__i24_i8 {} {}", lhs, rhs));

    outputs::mainfn_append(&format!("   lda {rhs_res}"));
    outputs::mainfn_append(&format!("   tax"));
    outputs::mainfn_append(&format!("   and #$80 ; and it against 0b10000000"));
    outputs::mainfn_append(&format!("   cmp #$80"));
    outputs::mainfn_append(&format!("   bne :+"));
    outputs::mainfn_append(&format!("   ; else: negative value"));
    outputs::mainfn_append(&format!("   lda #$FF"));
    outputs::mainfn_append(&format!("   sta {lhs_res}+2"));
    outputs::mainfn_append(&format!("   sta {lhs_res}+1"));
    outputs::mainfn_append(&format!("   txa"));
    outputs::mainfn_append(&format!("   sta {lhs_res}"));
    outputs::mainfn_append(&format!("   bra :++"));
    outputs::mainfn_append(&format!(":"));
    outputs::mainfn_append(&format!("   ; positive value"));
    outputs::mainfn_append(&format!("   lda #0"));
    outputs::mainfn_append(&format!("   sta {lhs_res}+2"));
    outputs::mainfn_append(&format!("   sta {lhs_res}+1"));
    outputs::mainfn_append(&format!("   txa"));
    outputs::mainfn_append(&format!("   sta {lhs_res}"));
    outputs::mainfn_append(&format!(":"));

    outputs::mainfn_append("");

    return Ok(());
}

pub fn as_types_i24_i16(part: LinePart) -> Result<(), VError> {
    // // set an i24 value from an i16 value
    let lhs = part.get_next().next;
    let lhs_part = part.get_next();
    let rhs = lhs_part.get_next().next;
    let rhs_part = lhs_part.get_next();
    let lhs_res: String;
    let rhs_res: String;

    if !lhs_part.is_varname() {
        return errmsg(part.ln_no, &format!("Expected varname, got `{}`", lhs));
    }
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
    if vartype != "i24" {
        warnmsg(
            part.ln_no,
            &format!(
                "Expected an i24 type; got `{}`, which is type `{}`",
                lhs, vartype
            ),
        )
    }

    if !fn_args::is_type_i16(&rhs_part) {
        return errmsg(
            part.ln_no,
            &format!("Provided value `{}`, is not of i16 type.", rhs_part.next),
        );
    }
    match fn_args::get_i16_value_str(&rhs_part) {
        Some(val_str) => {
            rhs_res = val_str;
        }
        None => {
            return errmsg(
                part.ln_no,
                &format!("Failed to get i16 value of `{}`", rhs_part.next),
            );
        }
    };

    outputs::mainfn_append(&format!("   ; equals__i24_i16 {} {}", lhs, rhs));

    if rhs_res.starts_with("#") {
        outputs::mainfn_append(&format!("   ; check high byte for sign bit"));
        outputs::mainfn_append(&format!("   lda #>{}", &rhs_res[1..]));
        outputs::mainfn_append(&format!("   sta {lhs_res}+1"));
        outputs::mainfn_append(&format!("   tax"));
        outputs::mainfn_append(&format!("   and #$80 ; and it against 0b10000000"));
        outputs::mainfn_append(&format!("   cmp #$80"));
        outputs::mainfn_append(&format!("   bne :+"));
        outputs::mainfn_append(&format!("   ; else: negative value"));
        outputs::mainfn_append(&format!("   lda #$FF"));
        outputs::mainfn_append(&format!("   sta {lhs_res}+2"));
        outputs::mainfn_append(&format!("   txa"));
        outputs::mainfn_append(&format!("   sta {lhs_res}+1"));
        outputs::mainfn_append(&format!("   ; copy over the low byte"));
        outputs::mainfn_append(&format!("   lda #<{}", &rhs_res[1..]));
        outputs::mainfn_append(&format!("   sta {lhs_res}"));
        outputs::mainfn_append(&format!("   bra :++"));
        outputs::mainfn_append(&format!(":"));
        outputs::mainfn_append(&format!("   ; positive value"));
        outputs::mainfn_append(&format!("   lda #0"));
        outputs::mainfn_append(&format!("   sta {lhs_res}+2"));
        outputs::mainfn_append(&format!("   txa"));
        outputs::mainfn_append(&format!("   sta {lhs_res}+1"));
        outputs::mainfn_append(&format!("   ; copy over the low byte"));
        outputs::mainfn_append(&format!("   lda #<{}", &rhs_res[1..]));
        outputs::mainfn_append(&format!("   sta {lhs_res}"));
        outputs::mainfn_append(&format!(":"));
    } else {
        outputs::mainfn_append(&format!("   ; check high byte for sign bit"));
        outputs::mainfn_append(&format!("   lda {rhs_res}+1"));
        outputs::mainfn_append(&format!("   sta {lhs_res}+1"));
        outputs::mainfn_append(&format!("   tax"));
        outputs::mainfn_append(&format!("   and #$80 ; and it against 0b10000000"));
        outputs::mainfn_append(&format!("   cmp #$80"));
        outputs::mainfn_append(&format!("   bne :+"));
        outputs::mainfn_append(&format!("   ; else: negative value"));
        outputs::mainfn_append(&format!("   lda #$FF"));
        outputs::mainfn_append(&format!("   sta {lhs_res}+2"));
        outputs::mainfn_append(&format!("   txa"));
        outputs::mainfn_append(&format!("   sta {lhs_res}+1"));
        outputs::mainfn_append(&format!("   ; copy over the low byte"));
        outputs::mainfn_append(&format!("   lda {rhs_res}"));
        outputs::mainfn_append(&format!("   sta {lhs_res}"));
        outputs::mainfn_append(&format!("   bra :++"));
        outputs::mainfn_append(&format!(":"));
        outputs::mainfn_append(&format!("   ; positive value"));
        outputs::mainfn_append(&format!("   lda #0"));
        outputs::mainfn_append(&format!("   sta {lhs_res}+2"));
        outputs::mainfn_append(&format!("   txa"));
        outputs::mainfn_append(&format!("   sta {lhs_res}+1"));
        outputs::mainfn_append(&format!("   ; copy over the low byte"));
        outputs::mainfn_append(&format!("   lda {rhs_res}"));
        outputs::mainfn_append(&format!("   sta {lhs_res}"));
        outputs::mainfn_append(&format!(":"));
    }

    outputs::mainfn_append("");

    return Ok(());
}

pub fn as_types_i24_i24(part: LinePart) -> Result<(), VError> {
    let lhs = part.get_next().next;
    let lhs_part = part.get_next();
    let rhs = lhs_part.get_next().next;
    let rhs_part = lhs_part.get_next();
    let lhs_res: String;
    let rhs_res: String;

    if !lhs_part.is_varname() {
        return errmsg(part.ln_no, &format!("Expected varname, got `{}`", lhs));
    }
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
    if vartype != "i24" {
        warnmsg(
            part.ln_no,
            &format!(
                "Expected a i24 type; got `{}`, which is type `{}`",
                lhs, vartype
            ),
        )
    }

    if !fn_args::is_type_i24(&rhs_part) {
        return errmsg(
            part.ln_no,
            &format!("Expected an i24 type; got `{}` instead.", rhs),
        );
    }
    match fn_args::get_i24_value_str(&rhs_part) {
        Some(val_str) => {
            rhs_res = val_str;
        }
        None => {
            return errmsg(
                part.ln_no,
                &format!("Failed to get i24 value of `{}`", rhs_part.next),
            );
        }
    };

    outputs::mainfn_append(&format!("   ; equals__i24_i24 {} {}", lhs, rhs));

    if rhs_res.starts_with("#$") {
        // b0 is the low byte
        let rhs_hex_b0 = &rhs_res[6..8];
        // b1 is the med byte
        let rhs_hex_b1 = &rhs_res[4..6];
        // b2 is the high byte
        let rhs_hex_b2 = &rhs_res[2..4];

        outputs::mainfn_append(&format!("   lda #${rhs_hex_b0}"));
        outputs::mainfn_append(&format!("   sta {lhs_res}"));
        outputs::mainfn_append(&format!("   lda #${rhs_hex_b1}"));
        outputs::mainfn_append(&format!("   sta {lhs_res}+1"));
        outputs::mainfn_append(&format!("   lda #${rhs_hex_b2}"));
        outputs::mainfn_append(&format!("   sta {lhs_res}+2"));
    } else {
        outputs::mainfn_append(&format!("   lda {rhs_res}"));
        outputs::mainfn_append(&format!("   sta {lhs_res}"));
        outputs::mainfn_append(&format!("   lda {rhs_res}+1"));
        outputs::mainfn_append(&format!("   sta {lhs_res}+1"));
        outputs::mainfn_append(&format!("   lda {rhs_res}+2"));
        outputs::mainfn_append(&format!("   sta {lhs_res}+2"));
    }

    outputs::mainfn_append("");

    return Ok(());
}

pub fn as_types_i24_i8ptr(_part: LinePart) -> Result<(), VError> {
    todo!();
    // let lhs      = part.get_next().next;
    // let lhs_part = part.get_next();
    // let rhs      = lhs_part.get_next().next;
    // let lhs_res:  String;
    // let rhs_res:  String;

    // if !lhs_part.is_varname() {
    //     println!("ERROR: ln:{} Expected varname, got `{}`",
    //         part.ln_no, lhs);
    //     return true;
    // }
    // lhs_res = get::var_fullname(&lhs);

    // //------------------------------------------------------------------------//
    // // Extract the variable name                                              //
    // //------------------------------------------------------------------------//
    // let vartype: String;
    // match outputs::get_vartype(&lhs_res) {
    //     Some(vtype) => { vartype = vtype; },
    //     None => {
    //         println!("ERROR: ln:{} Undeclared variable `{}`.",
    //             part.ln_no, lhs);
    //         return true;
    //     },
    // }
    // if vartype != "u24" {
    //     println!(
    //         "WARNING: ln:{} EQUALS: Expected a u24 type; got `{}`, which is type `{}`",
    //         part.ln_no, lhs, vartype)
    // }

    // let vartype_rhs: String;
    // rhs_res = get::var_fullname(&rhs);
    // match outputs::get_vartype(&rhs_res) {
    //     Some(vtype) => { vartype_rhs = vtype; },
    //     None => {
    //         println!("ERROR: ln:{} Undeclared variable `{}`.",
    //             part.ln_no, rhs);
    //         return true;
    //     },
    // }
    // if vartype_rhs != "u8:ptr" {
    //     println!(
    //         "WARNING: ln:{} EQUALS: Expected a u8ptr type; got `{}`, which is type `{}`",
    //         part.ln_no, rhs, vartype_rhs)
    // }

    // outputs::mainfn_append(
    //     &format!("   ; equals__u24_u8ptr {} {}", lhs, rhs));

    // outputs::mainfn_append(&format!("   lda {rhs_res}"));
    // outputs::mainfn_append(&format!("   sta ZP_PTR_1"));
    // outputs::mainfn_append(&format!("   lda {rhs_res}+1"));
    // outputs::mainfn_append(&format!("   sta ZP_PTR_1+1"));
    // outputs::mainfn_append(&format!("   ldy #0"));
    // //
    // outputs::mainfn_append(&format!("   lda (ZP_PTR_1),y"));
    // outputs::mainfn_append(&format!("   sta {lhs_res}"));
    // outputs::mainfn_append(         "   lda #0");
    // outputs::mainfn_append(&format!("   sta {lhs_res}+1"));
    // outputs::mainfn_append(&format!("   sta {lhs_res}+2"));
    // outputs::mainfn_append("");

    // return false;
}

pub fn as_types_i24_i16ptr(_part: LinePart) -> Result<(), VError> {
    todo!();
    // let lhs      = part.get_next().next;
    // let lhs_part = part.get_next();
    // let rhs      = lhs_part.get_next().next;
    // let lhs_res:  String;
    // let rhs_res:  String;

    // if !lhs_part.is_varname() {
    //     println!("ERROR: ln:{} Expected varname, got `{}`",
    //         part.ln_no, lhs);
    //     return true;
    // }
    // lhs_res = get::var_fullname(&lhs);

    // //------------------------------------------------------------------------//
    // // Extract the variable name                                              //
    // //------------------------------------------------------------------------//
    // let vartype: String;
    // match outputs::get_vartype(&lhs_res) {
    //     Some(vtype) => { vartype = vtype; },
    //     None => {
    //         println!("ERROR: ln:{} Undeclared variable `{}`.",
    //             part.ln_no, lhs);
    //         return true;
    //     },
    // }
    // if vartype != "u24" {
    //     println!(
    //         "WARNING: ln:{} EQUALS: Expected a u24 type; got `{}`, which is type `{}`",
    //         part.ln_no, lhs, vartype)
    // }

    // let vartype_rhs: String;
    // rhs_res = get::var_fullname(&rhs);
    // match outputs::get_vartype(&rhs_res) {
    //     Some(vtype) => { vartype_rhs = vtype; },
    //     None => {
    //         println!("ERROR: ln:{} Undeclared variable `{}`.",
    //             part.ln_no, rhs);
    //         return true;
    //     },
    // }
    // if vartype_rhs != "u16:ptr" {
    //     println!(
    //         "WARNING: ln:{} EQUALS: Expected a u16ptr type; got `{}`, which is type `{}`",
    //         part.ln_no, rhs, vartype_rhs)
    // }

    // outputs::mainfn_append(&format!("   ; equals__u24_u16ptr {} {}",
    //     lhs, rhs));

    // outputs::mainfn_append(&format!("   lda {rhs_res}"));
    // outputs::mainfn_append(&format!("   sta ZP_PTR_1"));
    // outputs::mainfn_append(&format!("   lda {rhs_res}+1"));
    // outputs::mainfn_append(&format!("   sta ZP_PTR_1+1"));
    // outputs::mainfn_append(&format!("   ldy #0"));
    // //
    // outputs::mainfn_append(&format!("   lda (ZP_PTR_1),y"));
    // outputs::mainfn_append(&format!("   sta {lhs_res}"));
    // outputs::mainfn_append(&format!("   iny"));
    // outputs::mainfn_append(&format!("   lda (ZP_PTR_1),y"));
    // outputs::mainfn_append(&format!("   sta {lhs_res}+1"));
    // outputs::mainfn_append(         "   lda #0");
    // outputs::mainfn_append(&format!("   sta {lhs_res}+2"));
    // outputs::mainfn_append("");

    // return false;
}

pub fn as_types_i24_i24ptr(_part: LinePart) -> Result<(), VError> {
    todo!();
    // let lhs      = part.get_next().next;
    // let lhs_part = part.get_next();
    // let rhs      = lhs_part.get_next().next;
    // let lhs_res:  String;
    // let rhs_res:  String;

    // if !lhs_part.is_varname() {
    //     println!("ERROR: ln:{} Expected varname, got `{}`",
    //         part.ln_no, lhs);
    //     return true;
    // }
    // lhs_res = get::var_fullname(&lhs);

    // //------------------------------------------------------------------------//
    // // Extract the variable name                                              //
    // //------------------------------------------------------------------------//
    // let vartype: String;
    // match outputs::get_vartype(&lhs_res) {
    //     Some(vtype) => { vartype = vtype; },
    //     None => {
    //         println!("ERROR: ln:{} Undeclared variable `{}`.",
    //             part.ln_no, lhs);
    //         return true;
    //     },
    // }
    // if vartype != "u24" {
    //     println!(
    //         "WARNING: ln:{} EQUALS: Expected a u24 type; got `{}`, which is type `{}`",
    //         part.ln_no, lhs, vartype)
    // }

    // let vartype_rhs: String;
    // rhs_res = get::var_fullname(&rhs);
    // match outputs::get_vartype(&rhs_res) {
    //     Some(vtype) => { vartype_rhs = vtype; },
    //     None => {
    //         println!("ERROR: ln:{} Undeclared variable `{}`.",
    //             part.ln_no, lhs);
    //         return true;
    //     },
    // }
    // if ! (vartype_rhs == "u24:ptr" || vartype_rhs == "ptr") {
    //     println!(
    //         "WARNING: ln:{} EQUALS: Expected a u24ptr type; got `{}`, which is type `{}`",
    //         part.ln_no, rhs, vartype_rhs)
    // }

    // outputs::mainfn_append(&format!("   ; equals__u24_u24ptr {} {}",
    //     lhs, rhs));

    // outputs::mainfn_append(&format!("   lda {rhs_res}"));
    // outputs::mainfn_append(&format!("   sta ZP_PTR_1"));
    // outputs::mainfn_append(&format!("   lda {rhs_res}+1"));
    // outputs::mainfn_append(&format!("   sta ZP_PTR_1+1"));
    // outputs::mainfn_append(&format!("   ldy #0"));
    // //
    // outputs::mainfn_append(&format!("   lda (ZP_PTR_1),y"));
    // outputs::mainfn_append(&format!("   sta {lhs_res}"));
    // outputs::mainfn_append(&format!("   iny"));
    // outputs::mainfn_append(&format!("   lda (ZP_PTR_1),y"));
    // outputs::mainfn_append(&format!("   sta {lhs_res}+1"));
    // outputs::mainfn_append(&format!("   iny"));
    // outputs::mainfn_append(&format!("   lda (ZP_PTR_1),y"));
    // outputs::mainfn_append(&format!("   sta {lhs_res}+2"));
    // outputs::mainfn_append("");

    // return false;
}

pub fn as_types_i24ptr_i24(_part: LinePart) -> Result<(), VError> {
    todo!();
    // let lhs      = part.get_next().next;
    // let lhs_part = part.get_next();
    // let rhs      = lhs_part.get_next().next;
    // let rhs_part = lhs_part.get_next();
    // let lhs_res:  String;
    // let rhs_res:  String;

    // if !lhs_part.is_varname() {
    //     println!("ERROR: ln:{} Expected varname, got `{}`",
    //         part.ln_no, lhs);
    //     return true;
    // }
    // lhs_res = get::var_fullname(&lhs);

    // //------------------------------------------------------------------------//
    // // Extract the variable name                                              //
    // //------------------------------------------------------------------------//
    // let vartype: String;
    // match outputs::get_vartype(&lhs_res) {
    //     Some(vtype) => { vartype = vtype; },
    //     None => {
    //         println!("ERROR: ln:{} Undeclared variable `{}`.",
    //             part.ln_no, lhs);
    //         return true;
    //     },
    // }
    // if ! (vartype == "u24:ptr" || vartype == "ptr") {
    //     println!(
    //         "WARNING: ln:{} EQUALS: Expected a u24ptr type; got `{}`, which is type `{}`",
    //         part.ln_no, lhs, vartype)
    // }

    // if !fn_args::is_type_u24(&rhs_part) {
    //     return true;
    // }
    // match fn_args::get_u24_value_str(&rhs_part) {
    //     Some(val_str) => { rhs_res = val_str; },
    //     None => {
    //         println!("ERROR: ln:{} Failed to get u24 value of `{}`",
    //             part.ln_no, rhs_part.next);
    //         return true;
    //     },
    // };

    // outputs::mainfn_append(&format!("   ; equals__u24ptr_u24 {} {}",
    //     lhs, rhs));
    // outputs::mainfn_append(&format!("   lda {lhs_res}"));
    // outputs::mainfn_append(&format!("   sta ZP_PTR_1"));
    // outputs::mainfn_append(&format!("   lda {lhs_res}+1"));
    // outputs::mainfn_append(&format!("   sta ZP_PTR_1+1"));
    // outputs::mainfn_append(&format!("   ldy #0"));

    // if rhs_res.starts_with("#") {
    //     let rhs_val = &rhs_res[1..].parse::<i64>().unwrap();
    //     let rhs_hexstr: String = format!("{:06X}", rhs_val);
    //     // b0 is the low byte
    //     let rhs_hex_b0 = &rhs_hexstr[4..6];
    //     // b1 is the med byte
    //     let rhs_hex_b1 = &rhs_hexstr[2..4];
    //     // b2 is the high byte
    //     let rhs_hex_b2 = &rhs_hexstr[0..2];

    //     outputs::mainfn_append(&format!("   lda #${rhs_hex_b0}"));
    //     outputs::mainfn_append(&format!("   sta (ZP_PTR_1),y"));
    //     outputs::mainfn_append(&format!("   iny"));
    //     outputs::mainfn_append(&format!("   lda #${rhs_hex_b1}"));
    //     outputs::mainfn_append(&format!("   sta (ZP_PTR_1),y"));
    //     outputs::mainfn_append(&format!("   iny"));
    //     outputs::mainfn_append(&format!("   lda #${rhs_hex_b2}"));
    //     outputs::mainfn_append(&format!("   sta (ZP_PTR_1),y"));
    //     outputs::mainfn_append(&format!("   iny"));
    // } else {
    //     outputs::mainfn_append(&format!("   lda {rhs_res}"));
    //     outputs::mainfn_append(&format!("   sta (ZP_PTR_1),y"));
    //     outputs::mainfn_append(&format!("   iny"));
    //     outputs::mainfn_append(&format!("   lda {rhs_res}+1"));
    //     outputs::mainfn_append(&format!("   sta (ZP_PTR_1),y"));
    //     outputs::mainfn_append(&format!("   iny"));
    //     outputs::mainfn_append(&format!("   lda {rhs_res}+2"));
    //     outputs::mainfn_append(&format!("   sta (ZP_PTR_1),y"));
    // }

    // outputs::mainfn_append("");

    // return false;
}
