use crate::vll::fn_args;
use crate::vll::get;
use crate::vll::outputs;

use crate::vll::line_part::LinePart;

use crate::vll::errmsg::errmsg;
use crate::vll::errmsg::warnmsg;
use crate::vll::errmsg::VError;

pub fn as_types_i16_bool(part: LinePart) -> Result<(), VError> {
    // set an i16 value from a bool value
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
    if vartype != "i16" {
        warnmsg(
            part.ln_no,
            &format!(
                "Expected an i16 type; got `{}`, which is type `{}`",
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

    outputs::mainfn_append(&format!("   ; equals__i16_bool {} {}", lhs, rhs));
    outputs::mainfn_append(&format!("   lda {}", rhs_res));
    outputs::mainfn_append(&format!("   sta {}", lhs_res));
    outputs::mainfn_append("   lda #0");
    outputs::mainfn_append(&format!("   sta {}+1", lhs_res));
    outputs::mainfn_append("");

    return Ok(());
}

pub fn as_types_i16_i8(part: LinePart) -> Result<(), VError> {
    // set an i16 value from an i8 value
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
    if vartype != "i16" {
        warnmsg(
            part.ln_no,
            &format!(
                "Expected an i16 type; got `{}`, which is type `{}`",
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

    outputs::mainfn_append(&format!("   ; equals__i16_i8 {} {}", lhs, rhs));

    outputs::mainfn_append(&format!("   lda {rhs_res}"));
    outputs::mainfn_append(&format!("   tax"));
    outputs::mainfn_append(&format!("   and #$80 ; and it against 0b10000000"));
    outputs::mainfn_append(&format!("   cmp #$80"));
    outputs::mainfn_append(&format!("   bne :+"));
    outputs::mainfn_append(&format!("   ; else: negative value"));
    outputs::mainfn_append(&format!("   lda #$FF"));
    outputs::mainfn_append(&format!("   sta {lhs_res}+1"));
    outputs::mainfn_append(&format!("   txa"));
    outputs::mainfn_append(&format!("   sta {lhs_res}"));
    outputs::mainfn_append(&format!("   bra :++"));
    outputs::mainfn_append(&format!(":"));
    outputs::mainfn_append(&format!("   ; positive value"));
    outputs::mainfn_append(&format!("   lda #0"));
    outputs::mainfn_append(&format!("   sta {lhs_res}+1"));
    outputs::mainfn_append(&format!("   txa"));
    outputs::mainfn_append(&format!("   sta {lhs_res}"));
    outputs::mainfn_append(&format!(":"));

    outputs::mainfn_append("");

    return Ok(());
}

pub fn as_types_i16_i16(part: LinePart) -> Result<(), VError> {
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
    if vartype != "i16" {
        warnmsg(
            part.ln_no,
            &format!(
                "Expected an i16 type; got `{}`, which is type `{}`",
                lhs, vartype
            ),
        )
    }

    if !fn_args::is_type_i16(&rhs_part) {
        return errmsg(
            part.ln_no,
            &format!("Expected an i16 type; got `{}` instead.", rhs),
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

    outputs::mainfn_append(&format!("   ; equals__i16_i16 {} {}", lhs, rhs));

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

pub fn as_types_i16_i16ptr(part: LinePart) -> Result<(), VError> {
    let lhs = part.get_next().next;
    let lhs_part = part.get_next();
    let rhs = lhs_part.get_next().next;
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
    if vartype != "i16" {
        warnmsg(
            part.ln_no,
            &format!(
                "Expected a i16 type; got `{}`, which is type `{}`",
                lhs, vartype
            ),
        )
    }

    let vartype_rhs: String;
    rhs_res = get::var_fullname(&rhs);
    match outputs::get_vartype(&rhs_res) {
        Some(vtype) => {
            vartype_rhs = vtype;
        }
        None => {
            return errmsg(part.ln_no, &format!("Undeclared variable `{}`.", lhs));
        }
    }
    if !(vartype_rhs == "i16:ptr" || vartype_rhs == "ptr") {
        warnmsg(
            part.ln_no,
            &format!(
                "Expected a i16ptr type; got `{}`, which is type `{}`",
                rhs, vartype_rhs
            ),
        )
    }

    outputs::mainfn_append(&format!("   ; equals__i16_i16ptr {} {}", lhs, rhs));

    outputs::mainfn_append(&format!("   lda {rhs_res}"));
    outputs::mainfn_append(&format!("   sta ZP_PTR_1"));
    outputs::mainfn_append(&format!("   lda {rhs_res}+1"));
    outputs::mainfn_append(&format!("   sta ZP_PTR_1+1"));
    outputs::mainfn_append(&format!("   ldy #0"));
    outputs::mainfn_append(&format!("   lda (ZP_PTR_1),y"));
    outputs::mainfn_append(&format!("   sta {lhs_res}"));
    outputs::mainfn_append(&format!("   iny"));
    outputs::mainfn_append(&format!("   lda (ZP_PTR_1),y"));
    outputs::mainfn_append(&format!("   sta {lhs_res}+1"));
    outputs::mainfn_append("");

    return Ok(());
}

pub fn as_types_i16ptr_i16(part: LinePart) -> Result<(), VError> {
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
    if !(vartype == "i16:ptr" || vartype == "ptr") {
        warnmsg(
            part.ln_no,
            &format!(
                "Expected an i16ptr type; got `{}`, which is type `{}`",
                lhs, vartype
            ),
        )
    }

    if !fn_args::is_type_i16(&rhs_part) {
        return Err(VError::Handled);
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

    outputs::mainfn_append(&format!("   ; equals__i16ptr_i16 {} {}", lhs, rhs));
    outputs::mainfn_append(&format!("   lda {lhs_res}"));
    outputs::mainfn_append(&format!("   sta ZP_PTR_1"));
    outputs::mainfn_append(&format!("   lda {lhs_res}+1"));
    outputs::mainfn_append(&format!("   sta ZP_PTR_1+1"));
    outputs::mainfn_append(&format!("   ldy #0"));

    if rhs_res.starts_with("#") {
        outputs::mainfn_append(&format!("   lda #<{}", &rhs_res[1..]));
        outputs::mainfn_append(&format!("   sta (ZP_PTR_1),y"));
        outputs::mainfn_append(&format!("   iny"));
        outputs::mainfn_append(&format!("   lda #>{}", &rhs_res[1..]));
        outputs::mainfn_append(&format!("   sta (ZP_PTR_1),y"));
    } else {
        outputs::mainfn_append(&format!("   lda {rhs_res}"));
        outputs::mainfn_append(&format!("   sta (ZP_PTR_1),y"));
        outputs::mainfn_append(&format!("   iny"));
        outputs::mainfn_append(&format!("   lda {rhs_res}+1"));
        outputs::mainfn_append(&format!("   sta (ZP_PTR_1),y"));
    }

    outputs::mainfn_append("");

    return Ok(());
}
