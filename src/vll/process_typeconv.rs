use crate::vll::builtins;
use crate::vll::fn_args;
use crate::vll::get;
use crate::vll::outputs;

use crate::vll::line_part::LinePart;

use crate::vll::errmsg::errmsg;
use crate::vll::errmsg::warnmsg;
use crate::vll::errmsg::VError;

pub fn as_types_u8_i8(part: LinePart) -> Result<(), VError> {
    // converts a u8 to an i8
    let lhs = part.get_next().next;
    let lhs_part = part.get_next();
    let rhs = lhs_part.get_next().next;
    let rhs_part = lhs_part.get_next();
    let lhs_res: String;
    let rhs_res: String;

    builtins::mark_as_used("typeconv__8_8");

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
    if vartype != "i8" {
        warnmsg(
            part.ln_no,
            &format!(
                "Expected an i8 type; got `{}`, which is type `{}`",
                lhs, vartype
            ),
        );
    }

    if !fn_args::is_type_u8(&rhs_part) {
        return errmsg(
            part.ln_no,
            &format!("Expected a u8 type; got `{}` instead.", rhs),
        );
    }
    match fn_args::get_u8_value_str(&rhs_part) {
        Some(val_str) => {
            rhs_res = val_str;
        }
        None => {
            return errmsg(
                part.ln_no,
                &format!("Failed to get u8 value of `{}`", rhs_part.next),
            );
        }
    };

    let errvar_res = get::errvar_fullname();

    outputs::mainfn_append(&format!("   ; typeconv__u8_i8 {} {}", lhs, rhs));
    //
    outputs::mainfn_append(&format!("   lda #<{lhs_res}"));
    outputs::mainfn_append("   sta ZP_PTR_1");
    outputs::mainfn_append(&format!("   lda #>{lhs_res}"));
    outputs::mainfn_append("   sta ZP_PTR_1+1");
    //
    outputs::mainfn_append(&format!("   lda {}", rhs_res));
    //
    outputs::mainfn_append("   jsr _typeconv__8_8");
    outputs::mainfn_append(&format!("   sta {errvar_res}"));
    outputs::mainfn_append("");

    return Ok(());
}

pub fn as_types_u8_i16(part: LinePart) -> Result<(), VError> {
    // converts a u8 to an i16
    let lhs = part.get_next().next;
    let lhs_part = part.get_next();
    let rhs = lhs_part.get_next().next;
    let rhs_part = lhs_part.get_next();
    let lhs_res: String;
    let rhs_res: String;

    builtins::mark_as_used("typeconv__8_16");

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
        );
    }

    if !fn_args::is_type_u8(&rhs_part) {
        return errmsg(
            part.ln_no,
            &format!("Expected a u8 type; got `{}` instead.", rhs),
        );
    }
    match fn_args::get_u8_value_str(&rhs_part) {
        Some(val_str) => {
            rhs_res = val_str;
        }
        None => {
            return errmsg(
                part.ln_no,
                &format!("Failed to get u8 value of `{}`", rhs_part.next),
            );
        }
    };

    let errvar_res = get::errvar_fullname();

    outputs::mainfn_append(&format!("   ; typeconv__u8_i16 {} {}", lhs, rhs));
    //
    outputs::mainfn_append(&format!("   lda #<{lhs_res}"));
    outputs::mainfn_append("   sta ZP_PTR_1");
    outputs::mainfn_append(&format!("   lda #>{lhs_res}"));
    outputs::mainfn_append("   sta ZP_PTR_1+1");
    //
    outputs::mainfn_append(&format!("   lda {}", rhs_res));
    //
    outputs::mainfn_append("   jsr _typeconv__8_16");
    outputs::mainfn_append("   lda #0 ; u8->i16 will always fit");
    outputs::mainfn_append(&format!("   sta {errvar_res}"));
    outputs::mainfn_append("");

    return Ok(());
}

pub fn as_types_u8_i24(part: LinePart) -> Result<(), VError> {
    // converts a u8 to an i24
    let lhs = part.get_next().next;
    let lhs_part = part.get_next();
    let rhs = lhs_part.get_next().next;
    let rhs_part = lhs_part.get_next();
    let lhs_res: String;
    let rhs_res: String;

    builtins::mark_as_used("typeconv__8_24");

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
        );
    }

    if !fn_args::is_type_u8(&rhs_part) {
        return errmsg(
            part.ln_no,
            &format!("Expected a u8 type; got `{}` instead.", rhs),
        );
    }
    match fn_args::get_u8_value_str(&rhs_part) {
        Some(val_str) => {
            rhs_res = val_str;
        }
        None => {
            return errmsg(
                part.ln_no,
                &format!("Failed to get u8 value of `{}`", rhs_part.next),
            );
        }
    };

    let errvar_res = get::errvar_fullname();

    outputs::mainfn_append(&format!("   ; typeconv__u8_i24 {} {}", lhs, rhs));
    //
    outputs::mainfn_append(&format!("   lda #<{lhs_res}"));
    outputs::mainfn_append("   sta ZP_PTR_1");
    outputs::mainfn_append(&format!("   lda #>{lhs_res}"));
    outputs::mainfn_append("   sta ZP_PTR_1+1");
    //
    outputs::mainfn_append(&format!("   lda {}", rhs_res));
    //
    outputs::mainfn_append("   jsr _typeconv__8_24");
    outputs::mainfn_append("   lda #0 ; u8->i24 will always fit");
    outputs::mainfn_append(&format!("   sta {errvar_res}"));
    outputs::mainfn_append("");

    return Ok(());
}

pub fn as_types_u16_i8(part: LinePart) -> Result<(), VError> {
    // converts a u16 to an i8
    let lhs = part.get_next().next;
    let lhs_part = part.get_next();
    let rhs = lhs_part.get_next().next;
    let rhs_part = lhs_part.get_next();
    let lhs_res: String;
    let rhs_res: String;

    builtins::mark_as_used("typeconv__16_8");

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
    if vartype != "i8" {
        warnmsg(
            part.ln_no,
            &format!(
                "Expected an i8 type; got `{}`, which is type `{}`",
                lhs, vartype
            ),
        );
    }

    if !fn_args::is_type_u16(&rhs_part) {
        return errmsg(
            part.ln_no,
            &format!("Expected a u16 type; got `{}` instead.", rhs),
        );
    }
    match fn_args::get_u16_value_str(&rhs_part) {
        Some(val_str) => {
            rhs_res = val_str;
        }
        None => {
            return errmsg(
                part.ln_no,
                &format!("Failed to get u16 value of `{}`", rhs_part.next),
            );
        }
    };

    let errvar_res = get::errvar_fullname();

    outputs::mainfn_append(&format!("   ; typeconv__u16_i8 {} {}", lhs, rhs));
    //
    outputs::mainfn_append(&format!("   lda #<{lhs_res}"));
    outputs::mainfn_append("   sta ZP_PTR_1");
    outputs::mainfn_append(&format!("   lda #>{lhs_res}"));
    outputs::mainfn_append("   sta ZP_PTR_1+1");
    //
    if rhs_res.starts_with("#") {
        outputs::mainfn_append(&format!("   lda #<{}", &rhs_res[1..]));
        outputs::mainfn_append(&format!("   ldx #>{}", &rhs_res[1..]));
    } else {
        outputs::mainfn_append(&format!("   lda {rhs_res}"));
        outputs::mainfn_append(&format!("   ldx {rhs_res}+1"));
    }
    //
    outputs::mainfn_append("   jsr _typeconv__16_8");
    outputs::mainfn_append(&format!("   sta {errvar_res}"));
    outputs::mainfn_append("");

    return Ok(());
}

pub fn as_types_u16_i16(part: LinePart) -> Result<(), VError> {
    // converts a u16 to an i16
    let lhs = part.get_next().next;
    let lhs_part = part.get_next();
    let rhs = lhs_part.get_next().next;
    let rhs_part = lhs_part.get_next();
    let lhs_res: String;
    let rhs_res: String;

    builtins::mark_as_used("typeconv__16_16");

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
        );
    }

    if !fn_args::is_type_u16(&rhs_part) {
        return errmsg(
            part.ln_no,
            &format!("Expected a u16 type; got `{}` instead.", rhs),
        );
    }
    match fn_args::get_u16_value_str(&rhs_part) {
        Some(val_str) => {
            rhs_res = val_str;
        }
        None => {
            return errmsg(
                part.ln_no,
                &format!("Failed to get u16 value of `{}`", rhs_part.next),
            );
        }
    };

    let errvar_res = get::errvar_fullname();

    outputs::mainfn_append(&format!("   ; typeconv__u16_i16 {} {}", lhs, rhs));
    //
    outputs::mainfn_append(&format!("   lda #<{lhs_res}"));
    outputs::mainfn_append("   sta ZP_PTR_1");
    outputs::mainfn_append(&format!("   lda #>{lhs_res}"));
    outputs::mainfn_append("   sta ZP_PTR_1+1");
    //
    if rhs_res.starts_with("#") {
        outputs::mainfn_append(&format!("   lda #<{}", &rhs_res[1..]));
        outputs::mainfn_append(&format!("   ldx #>{}", &rhs_res[1..]));
    } else {
        outputs::mainfn_append(&format!("   lda {rhs_res}"));
        outputs::mainfn_append(&format!("   ldx {rhs_res}+1"));
    }
    //
    outputs::mainfn_append("   jsr _typeconv__16_16");
    outputs::mainfn_append(&format!("   sta {errvar_res}"));
    outputs::mainfn_append("");

    return Ok(());
}

pub fn as_types_u16_i24(part: LinePart) -> Result<(), VError> {
    // converts a u16 to an i24
    let lhs = part.get_next().next;
    let lhs_part = part.get_next();
    let rhs = lhs_part.get_next().next;
    let rhs_part = lhs_part.get_next();
    let lhs_res: String;
    let rhs_res: String;

    builtins::mark_as_used("typeconv__16_24");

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
        );
    }

    if !fn_args::is_type_u16(&rhs_part) {
        return errmsg(
            part.ln_no,
            &format!("Expected a u16 type; got `{}` instead.", rhs),
        );
    }
    match fn_args::get_u16_value_str(&rhs_part) {
        Some(val_str) => {
            rhs_res = val_str;
        }
        None => {
            return errmsg(
                part.ln_no,
                &format!("Failed to get u16 value of `{}`", rhs_part.next),
            );
        }
    };

    let errvar_res = get::errvar_fullname();

    outputs::mainfn_append(&format!("   ; typeconv__u16_i24 {} {}", lhs, rhs));
    //
    outputs::mainfn_append(&format!("   lda #<{lhs_res}"));
    outputs::mainfn_append("   sta ZP_PTR_1");
    outputs::mainfn_append(&format!("   lda #>{lhs_res}"));
    outputs::mainfn_append("   sta ZP_PTR_1+1");
    //
    if rhs_res.starts_with("#") {
        outputs::mainfn_append(&format!("   lda #<{}", &rhs_res[1..]));
        outputs::mainfn_append(&format!("   ldx #>{}", &rhs_res[1..]));
    } else {
        outputs::mainfn_append(&format!("   lda {rhs_res}"));
        outputs::mainfn_append(&format!("   ldx {rhs_res}+1"));
    }
    //
    outputs::mainfn_append("   jsr _typeconv__16_24");
    outputs::mainfn_append("   lda #0 ; u16->i24 will always fit");
    outputs::mainfn_append(&format!("   sta {errvar_res}"));
    outputs::mainfn_append("");

    return Ok(());
}

pub fn as_types_u24_i8(part: LinePart) -> Result<(), VError> {
    // converts a u24 to an i8
    let lhs = part.get_next().next;
    let lhs_part = part.get_next();
    let rhs = lhs_part.get_next().next;
    let rhs_part = lhs_part.get_next();
    let lhs_res: String;
    let rhs_res: String;

    builtins::mark_as_used("typeconv__24_8");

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
    if vartype != "i8" {
        warnmsg(
            part.ln_no,
            &format!(
                "Expected an i8 type; got `{}`, which is type `{}`",
                lhs, vartype
            ),
        );
    }

    if !fn_args::is_type_u24(&rhs_part) {
        return errmsg(
            part.ln_no,
            &format!("Expected a u24 type; got `{}` instead.", rhs),
        );
    }
    match fn_args::get_u24_value_str(&rhs_part) {
        Some(val_str) => {
            rhs_res = val_str;
        }
        None => {
            return errmsg(
                part.ln_no,
                &format!("Failed to get u24 value of `{}`", rhs_part.next),
            );
        }
    };

    let errvar_res = get::errvar_fullname();

    outputs::mainfn_append(&format!("   ; typeconv__u24_i8 {} {}", lhs, rhs));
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
    outputs::mainfn_append("   jsr _typeconv__24_8");
    outputs::mainfn_append(&format!("   sta {errvar_res}"));
    outputs::mainfn_append("");

    return Ok(());
}

pub fn as_types_u24_i16(part: LinePart) -> Result<(), VError> {
    // converts a u24 to an i16
    let lhs = part.get_next().next;
    let lhs_part = part.get_next();
    let rhs = lhs_part.get_next().next;
    let rhs_part = lhs_part.get_next();
    let lhs_res: String;
    let rhs_res: String;

    builtins::mark_as_used("typeconv__24_16");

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
        );
    }

    if !fn_args::is_type_u24(&rhs_part) {
        return errmsg(
            part.ln_no,
            &format!("Expected a u24 type; got `{}` instead.", rhs),
        );
    }
    match fn_args::get_u24_value_str(&rhs_part) {
        Some(val_str) => {
            rhs_res = val_str;
        }
        None => {
            return errmsg(
                part.ln_no,
                &format!("Failed to get u24 value of `{}`", rhs_part.next),
            );
        }
    };

    let errvar_res = get::errvar_fullname();

    outputs::mainfn_append(&format!("   ; typeconv__u24_i16 {} {}", lhs, rhs));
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
    outputs::mainfn_append("   jsr _typeconv__24_16");
    outputs::mainfn_append(&format!("   sta {errvar_res}"));
    outputs::mainfn_append("");

    return Ok(());
}

pub fn as_types_u24_i24(part: LinePart) -> Result<(), VError> {
    // converts a u24 to an i24
    let lhs = part.get_next().next;
    let lhs_part = part.get_next();
    let rhs = lhs_part.get_next().next;
    let rhs_part = lhs_part.get_next();
    let lhs_res: String;
    let rhs_res: String;

    builtins::mark_as_used("typeconv__24_24");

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
        );
    }

    if !fn_args::is_type_u24(&rhs_part) {
        return errmsg(
            part.ln_no,
            &format!("Expected a u24 type; got `{}` instead.", rhs),
        );
    }
    match fn_args::get_u24_value_str(&rhs_part) {
        Some(val_str) => {
            rhs_res = val_str;
        }
        None => {
            return errmsg(
                part.ln_no,
                &format!("Failed to get u24 value of `{}`", rhs_part.next),
            );
        }
    };

    let errvar_res = get::errvar_fullname();

    outputs::mainfn_append(&format!("   ; typeconv__u24_i24 {} {}", lhs, rhs));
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
    outputs::mainfn_append("   jsr _typeconv__24_24");
    outputs::mainfn_append(&format!("   sta {errvar_res}"));
    outputs::mainfn_append("");

    return Ok(());
}

//----------------------------------------------------------------------------//

pub fn as_types_i8_u8(part: LinePart) -> Result<(), VError> {
    // converts an i8 to a u8
    let lhs = part.get_next().next;
    let lhs_part = part.get_next();
    let rhs = lhs_part.get_next().next;
    let rhs_part = lhs_part.get_next();
    let lhs_res: String;
    let rhs_res: String;

    builtins::mark_as_used("typeconv__8_8");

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
    if vartype != "u8" {
        warnmsg(
            part.ln_no,
            &format!(
                "Expected a u8 type; got `{}`, which is type `{}`",
                lhs, vartype
            ),
        );
    }

    if !fn_args::is_type_i8(&rhs_part) {
        return errmsg(
            part.ln_no,
            &format!("Expected an i8 type; got `{}` instead.", rhs),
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

    let errvar_res = get::errvar_fullname();

    outputs::mainfn_append(&format!("   ; typeconv__i8_u8 {} {}", lhs, rhs));
    //
    outputs::mainfn_append(&format!("   lda #<{lhs_res}"));
    outputs::mainfn_append("   sta ZP_PTR_1");
    outputs::mainfn_append(&format!("   lda #>{lhs_res}"));
    outputs::mainfn_append("   sta ZP_PTR_1+1");
    //
    outputs::mainfn_append(&format!("   lda {}", rhs_res));
    //
    outputs::mainfn_append("   jsr _typeconv__8_8");
    outputs::mainfn_append(&format!("   sta {errvar_res}"));
    outputs::mainfn_append("");

    return Ok(());
}

pub fn as_types_i8_u16(part: LinePart) -> Result<(), VError> {
    // converts an i8 to a u16
    let lhs = part.get_next().next;
    let lhs_part = part.get_next();
    let rhs = lhs_part.get_next().next;
    let rhs_part = lhs_part.get_next();
    let lhs_res: String;
    let rhs_res: String;

    builtins::mark_as_used("typeconv__8_16");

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
    if vartype != "u16" {
        warnmsg(
            part.ln_no,
            &format!(
                "Expected a u16 type; got `{}`, which is type `{}`",
                lhs, vartype
            ),
        );
    }

    if !fn_args::is_type_i8(&rhs_part) {
        return errmsg(
            part.ln_no,
            &format!("Expected an i8 type; got `{}` instead.", rhs),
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

    let errvar_res = get::errvar_fullname();

    outputs::mainfn_append(&format!("   ; typeconv__i8_u16 {} {}", lhs, rhs));
    //
    outputs::mainfn_append(&format!("   lda #<{lhs_res}"));
    outputs::mainfn_append("   sta ZP_PTR_1");
    outputs::mainfn_append(&format!("   lda #>{lhs_res}"));
    outputs::mainfn_append("   sta ZP_PTR_1+1");
    //
    outputs::mainfn_append(&format!("   lda {}", rhs_res));
    //
    outputs::mainfn_append("   jsr _typeconv__8_16");
    outputs::mainfn_append(&format!("   sta {errvar_res}"));
    outputs::mainfn_append("");

    return Ok(());
}

pub fn as_types_i8_u24(part: LinePart) -> Result<(), VError> {
    // converts an i8 to a u24
    let lhs = part.get_next().next;
    let lhs_part = part.get_next();
    let rhs = lhs_part.get_next().next;
    let rhs_part = lhs_part.get_next();
    let lhs_res: String;
    let rhs_res: String;

    builtins::mark_as_used("typeconv__8_24");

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
    if vartype != "u24" {
        warnmsg(
            part.ln_no,
            &format!(
                "Expected a u24 type; got `{}`, which is type `{}`",
                lhs, vartype
            ),
        );
    }

    if !fn_args::is_type_i8(&rhs_part) {
        return errmsg(
            part.ln_no,
            &format!("Expected an i8 type; got `{}` instead.", rhs),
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

    let errvar_res = get::errvar_fullname();

    outputs::mainfn_append(&format!("   ; typeconv__i8_u24 {} {}", lhs, rhs));
    //
    outputs::mainfn_append(&format!("   lda #<{lhs_res}"));
    outputs::mainfn_append("   sta ZP_PTR_1");
    outputs::mainfn_append(&format!("   lda #>{lhs_res}"));
    outputs::mainfn_append("   sta ZP_PTR_1+1");
    //
    outputs::mainfn_append(&format!("   lda {}", rhs_res));
    //
    outputs::mainfn_append("   jsr _typeconv__8_24");
    outputs::mainfn_append(&format!("   sta {errvar_res}"));
    outputs::mainfn_append("");

    return Ok(());
}

pub fn as_types_i16_u8(part: LinePart) -> Result<(), VError> {
    // converts an i16 to a u8
    let lhs = part.get_next().next;
    let lhs_part = part.get_next();
    let rhs = lhs_part.get_next().next;
    let rhs_part = lhs_part.get_next();
    let lhs_res: String;
    let rhs_res: String;

    builtins::mark_as_used("typeconv__16_8");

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
    if vartype != "u8" {
        warnmsg(
            part.ln_no,
            &format!(
                "Expected a u8 type; got `{}`, which is type `{}`",
                lhs, vartype
            ),
        );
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

    let errvar_res = get::errvar_fullname();

    outputs::mainfn_append(&format!("   ; typeconv__i16_u8 {} {}", lhs, rhs));
    //
    outputs::mainfn_append(&format!("   lda #<{lhs_res}"));
    outputs::mainfn_append("   sta ZP_PTR_1");
    outputs::mainfn_append(&format!("   lda #>{lhs_res}"));
    outputs::mainfn_append("   sta ZP_PTR_1+1");
    //
    if rhs_res.starts_with("#") {
        outputs::mainfn_append(&format!("   lda #<{}", &rhs_res[1..]));
        outputs::mainfn_append(&format!("   ldx #>{}", &rhs_res[1..]));
    } else {
        outputs::mainfn_append(&format!("   lda {rhs_res}"));
        outputs::mainfn_append(&format!("   ldx {rhs_res}+1"));
    }
    //
    outputs::mainfn_append("   jsr _typeconv__16_8");
    outputs::mainfn_append(&format!("   sta {errvar_res}"));
    outputs::mainfn_append("");

    return Ok(());
}

pub fn as_types_i16_u16(part: LinePart) -> Result<(), VError> {
    // converts an i16 to a u16
    let lhs = part.get_next().next;
    let lhs_part = part.get_next();
    let rhs = lhs_part.get_next().next;
    let rhs_part = lhs_part.get_next();
    let lhs_res: String;
    let rhs_res: String;

    builtins::mark_as_used("typeconv__16_16");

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
    if vartype != "u16" {
        warnmsg(
            part.ln_no,
            &format!(
                "Expected a u16 type; got `{}`, which is type `{}`",
                lhs, vartype
            ),
        );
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

    let errvar_res = get::errvar_fullname();

    outputs::mainfn_append(&format!("   ; typeconv__i16_u16 {} {}", lhs, rhs));
    //
    outputs::mainfn_append(&format!("   lda #<{lhs_res}"));
    outputs::mainfn_append("   sta ZP_PTR_1");
    outputs::mainfn_append(&format!("   lda #>{lhs_res}"));
    outputs::mainfn_append("   sta ZP_PTR_1+1");
    //
    if rhs_res.starts_with("#") {
        outputs::mainfn_append(&format!("   lda #<{}", &rhs_res[1..]));
        outputs::mainfn_append(&format!("   ldx #>{}", &rhs_res[1..]));
    } else {
        outputs::mainfn_append(&format!("   lda {rhs_res}"));
        outputs::mainfn_append(&format!("   ldx {rhs_res}+1"));
    }
    //
    outputs::mainfn_append("   jsr _typeconv__16_16");
    outputs::mainfn_append(&format!("   sta {errvar_res}"));
    outputs::mainfn_append("");

    return Ok(());
}

pub fn as_types_i16_u24(part: LinePart) -> Result<(), VError> {
    // converts an i16 to a u24
    let lhs = part.get_next().next;
    let lhs_part = part.get_next();
    let rhs = lhs_part.get_next().next;
    let rhs_part = lhs_part.get_next();
    let lhs_res: String;
    let rhs_res: String;

    builtins::mark_as_used("typeconv__16_24");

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
    if vartype != "u24" {
        warnmsg(
            part.ln_no,
            &format!(
                "Expected a u24 type; got `{}`, which is type `{}`",
                lhs, vartype
            ),
        );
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

    let errvar_res = get::errvar_fullname();

    outputs::mainfn_append(&format!("   ; typeconv__i16_u24 {} {}", lhs, rhs));
    //
    outputs::mainfn_append(&format!("   lda #<{lhs_res}"));
    outputs::mainfn_append("   sta ZP_PTR_1");
    outputs::mainfn_append(&format!("   lda #>{lhs_res}"));
    outputs::mainfn_append("   sta ZP_PTR_1+1");
    //
    if rhs_res.starts_with("#") {
        outputs::mainfn_append(&format!("   lda #<{}", &rhs_res[1..]));
        outputs::mainfn_append(&format!("   ldx #>{}", &rhs_res[1..]));
    } else {
        outputs::mainfn_append(&format!("   lda {rhs_res}"));
        outputs::mainfn_append(&format!("   ldx {rhs_res}+1"));
    }
    //
    outputs::mainfn_append("   jsr _typeconv__16_24");
    outputs::mainfn_append(&format!("   sta {errvar_res}"));
    outputs::mainfn_append("");

    return Ok(());
}

pub fn as_types_i24_u8(part: LinePart) -> Result<(), VError> {
    // converts an i24 to a u8
    let lhs = part.get_next().next;
    let lhs_part = part.get_next();
    let rhs = lhs_part.get_next().next;
    let rhs_part = lhs_part.get_next();
    let lhs_res: String;
    let rhs_res: String;

    builtins::mark_as_used("typeconv__24_8");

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
    if vartype != "u8" {
        warnmsg(
            part.ln_no,
            &format!(
                "Expected a u8 type; got `{}`, which is type `{}`",
                lhs, vartype
            ),
        );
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

    let errvar_res = get::errvar_fullname();

    outputs::mainfn_append(&format!("   ; typeconv__i24_u8 {} {}", lhs, rhs));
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
    outputs::mainfn_append("   jsr _typeconv__24_8");
    outputs::mainfn_append(&format!("   sta {errvar_res}"));
    outputs::mainfn_append("");

    return Ok(());
}

pub fn as_types_i24_u16(part: LinePart) -> Result<(), VError> {
    // converts an i24 to a u16
    let lhs = part.get_next().next;
    let lhs_part = part.get_next();
    let rhs = lhs_part.get_next().next;
    let rhs_part = lhs_part.get_next();
    let lhs_res: String;
    let rhs_res: String;

    builtins::mark_as_used("typeconv__24_16");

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
    if vartype != "u16" {
        warnmsg(
            part.ln_no,
            &format!(
                "Expected a u16 type; got `{}`, which is type `{}`",
                lhs, vartype
            ),
        );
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

    let errvar_res = get::errvar_fullname();

    outputs::mainfn_append(&format!("   ; typeconv__i24_u16 {} {}", lhs, rhs));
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
    outputs::mainfn_append("   jsr _typeconv__24_16");
    outputs::mainfn_append(&format!("   sta {errvar_res}"));
    outputs::mainfn_append("");

    return Ok(());
}

pub fn as_types_i24_u24(part: LinePart) -> Result<(), VError> {
    // converts an i24 to a u24
    let lhs = part.get_next().next;
    let lhs_part = part.get_next();
    let rhs = lhs_part.get_next().next;
    let rhs_part = lhs_part.get_next();
    let lhs_res: String;
    let rhs_res: String;

    builtins::mark_as_used("typeconv__24_24");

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
    if vartype != "u24" {
        warnmsg(
            part.ln_no,
            &format!(
                "Expected a u24 type; got `{}`, which is type `{}`",
                lhs, vartype
            ),
        );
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

    let errvar_res = get::errvar_fullname();

    outputs::mainfn_append(&format!("   ; typeconv__i24_u24 {} {}", lhs, rhs));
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
    outputs::mainfn_append("   jsr _typeconv__24_24");
    outputs::mainfn_append(&format!("   sta {errvar_res}"));
    outputs::mainfn_append("");

    return Ok(());
}

pub fn now(part: LinePart) -> Result<(), VError> {
    match &part.next[..] {
        //--------------------------------------------------------------------//
        "typeconv__u8_i8" => {
            return as_types_u8_i8(part);
        }
        "typeconv__u8_i16" => {
            return as_types_u8_i16(part);
        }
        "typeconv__u8_i24" => {
            return as_types_u8_i24(part);
        }
        "typeconv__u16_i8" => {
            return as_types_u16_i8(part);
        }
        "typeconv__u16_i16" => {
            return as_types_u16_i16(part);
        }
        "typeconv__u16_i24" => {
            return as_types_u16_i24(part);
        }
        "typeconv__u24_i8" => {
            return as_types_u24_i8(part);
        }
        "typeconv__u24_i16" => {
            return as_types_u24_i16(part);
        }
        "typeconv__u24_i24" => {
            return as_types_u24_i24(part);
        }
        //--------------------------------------------------------------------//
        "typeconv__i8_u8" => {
            return as_types_i8_u8(part);
        }
        "typeconv__i8_u16" => {
            return as_types_i8_u16(part);
        }
        "typeconv__i8_u24" => {
            return as_types_i8_u24(part);
        }
        "typeconv__i16_u8" => {
            return as_types_i16_u8(part);
        }
        "typeconv__i16_u16" => {
            return as_types_i16_u16(part);
        }
        "typeconv__i16_u24" => {
            return as_types_i16_u24(part);
        }
        "typeconv__i24_u8" => {
            return as_types_i24_u8(part);
        }
        "typeconv__i24_u16" => {
            return as_types_i24_u16(part);
        }
        "typeconv__i24_u24" => {
            return as_types_i24_u24(part);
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
