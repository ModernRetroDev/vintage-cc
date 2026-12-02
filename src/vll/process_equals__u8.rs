use crate::vll::check;
use crate::vll::fn_args;
use crate::vll::get;
use crate::vll::outputs;

use crate::vll::line_part::LinePart;

use crate::vll::errmsg::errmsg;
use crate::vll::errmsg::warnmsg;
use crate::vll::errmsg::VError;

pub fn as_types_bool_bool(part: LinePart) -> Result<(), VError> {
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
    let vartype: String;
    match outputs::get_vartype(&lhs_res) {
        Some(vtype) => {
            vartype = vtype;
        }
        None => {
            return errmsg(part.ln_no, &format!("Undeclared variable `{}`.", lhs));
        }
    }
    if !(vartype == "bool" || vartype == "u8") {
        warnmsg(
            part.ln_no,
            &format!(
                "Expected a bool type; got `{}`, which is type `{}`",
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
                &format!("Unsupported bool type `{}`; expected true or false.", rhs),
            );
        }
    }

    outputs::mainfn_append(&format!("   ; equals__bool_bool {} {}", lhs, rhs));
    outputs::mainfn_append(&format!("   lda {}", rhs_res));
    outputs::mainfn_append(&format!("   sta {}", lhs_res));
    outputs::mainfn_append("");

    return Ok(());
}

pub fn as_types_bool_boolptr(part: LinePart) -> Result<(), VError> {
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
    if !(vartype == "bool") {
        warnmsg(
            part.ln_no,
            &format!(
                "Expected a bool type; got `{}`, which is type `{}`",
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
            return errmsg(part.ln_no, &format!("Undeclared variable `{}`.", rhs));
        }
    }
    if !(vartype_rhs == "bool:ptr" || vartype_rhs == "ptr") {
        warnmsg(
            part.ln_no,
            &format!(
                "Expected a boolptr type; got `{}`, which is type `{}`",
                rhs, vartype_rhs
            ),
        )
    }

    outputs::mainfn_append(&format!("   ; equals__bool_boolptr {} {}", lhs, rhs));
    outputs::mainfn_append(&format!("   lda {rhs_res}"));
    outputs::mainfn_append(&format!("   sta ZP_PTR_1"));
    outputs::mainfn_append(&format!("   lda {rhs_res}+1"));
    outputs::mainfn_append(&format!("   sta ZP_PTR_1+1"));
    outputs::mainfn_append(&format!("   ldy #0"));
    outputs::mainfn_append(&format!("   lda (ZP_PTR_1),y"));
    outputs::mainfn_append(&format!("   sta {}", lhs_res));
    outputs::mainfn_append("");

    return Ok(());
}

pub fn as_types_boolptr_bool(part: LinePart) -> Result<(), VError> {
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
    let vartype: String;
    match outputs::get_vartype(&lhs_res) {
        Some(vtype) => {
            vartype = vtype;
        }
        None => {
            return errmsg(part.ln_no, &format!("Undeclared variable `{}`.", lhs));
        }
    }
    if !(vartype == "bool:ptr" || vartype == "ptr") {
        warnmsg(
            part.ln_no,
            &format!(
                "Expected a boolptr type; got `{}`, which is type `{}`",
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
                &format!("Unsupported bool type `{}`; expected true or false.", rhs),
            );
        }
    }

    outputs::mainfn_append(&format!("   ; equals__boolptr_bool {} {}", lhs, rhs));
    outputs::mainfn_append(&format!("   lda {lhs_res}"));
    outputs::mainfn_append(&format!("   sta ZP_PTR_1"));
    outputs::mainfn_append(&format!("   lda {lhs_res}+1"));
    outputs::mainfn_append(&format!("   sta ZP_PTR_1+1"));
    outputs::mainfn_append(&format!("   ldy #0"));
    outputs::mainfn_append(&format!("   lda {}", rhs_res));
    outputs::mainfn_append(&format!("   sta (ZP_PTR_1),y"));
    outputs::mainfn_append("");

    return Ok(());
}

pub fn as_types_char_char(part: LinePart) -> Result<(), VError> {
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
    let vartype: String;
    match outputs::get_vartype(&lhs_res) {
        Some(vtype) => {
            vartype = vtype;
        }
        None => {
            return errmsg(part.ln_no, &format!("Undeclared variable `{}`.", lhs));
        }
    }
    if !(vartype == "u8" || vartype == "char") {
        warnmsg(
            part.ln_no,
            &format!(
                "Expected a char type; got `{}`, which is type `{}`",
                lhs, vartype
            ),
        );
    }

    rhs_res = fn_args::get_char_value_str(&rhs_part)?;

    outputs::mainfn_append(&format!("   ; equals__char_char {} {}", lhs, rhs));
    outputs::mainfn_append(&format!("   lda {}", rhs_res));
    outputs::mainfn_append(&format!("   sta {}", lhs_res));
    outputs::mainfn_append("");

    return Ok(());
}

pub fn as_types_char_u8(part: LinePart) -> Result<(), VError> {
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
    let vartype: String;
    match outputs::get_vartype(&lhs_res) {
        Some(vtype) => {
            vartype = vtype;
        }
        None => {
            return errmsg(part.ln_no, &format!("Undeclared variable `{}`.", lhs));
        }
    }
    if !(vartype == "u8" || vartype == "char") {
        warnmsg(
            part.ln_no,
            &format!(
                "Expected a char type; got `{}`, which is type `{}`",
                lhs, vartype
            ),
        );
    }

    rhs_res = fn_args::get_char_value_str(&rhs_part)?;

    outputs::mainfn_append(&format!("   ; equals__char_u8 {} {}", lhs, rhs));
    outputs::mainfn_append(&format!("   lda {}", rhs_res));
    outputs::mainfn_append(&format!("   sta {}", lhs_res));
    outputs::mainfn_append("");

    return Ok(());
}

pub fn as_types_u8_char(part: LinePart) -> Result<(), VError> {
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
    let vartype: String;
    match outputs::get_vartype(&lhs_res) {
        Some(vtype) => {
            vartype = vtype;
        }
        None => {
            return errmsg(part.ln_no, &format!("Undeclared variable `{}`.", lhs));
        }
    }
    if !(vartype == "u8" || vartype == "char") {
        warnmsg(
            part.ln_no,
            &format!(
                "Expected a u8 type; got `{}`, which is type `{}`",
                lhs, vartype
            ),
        );
    }

    rhs_res = fn_args::get_char_value_str(&rhs_part)?;

    outputs::mainfn_append(&format!("   ; equals__u8_char {} {}", lhs, rhs));
    outputs::mainfn_append(&format!("   lda {}", rhs_res));
    outputs::mainfn_append(&format!("   sta {}", lhs_res));
    outputs::mainfn_append("");

    return Ok(());
}

pub fn as_types_u8_u8(part: LinePart) -> Result<(), VError> {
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
    let vartype: String;
    match outputs::get_vartype(&lhs_res) {
        Some(vtype) => {
            vartype = vtype;
        }
        None => {
            return errmsg(part.ln_no, &format!("Undeclared variable `{}`.", lhs));
        }
    }
    if !(vartype == "u8" || vartype == "char") {
        warnmsg(
            part.ln_no,
            &format!(
                "Expected a u8 type; got `{}`, which is type `{}`",
                lhs, vartype
            ),
        );
    }

    rhs_res = fn_args::get_u8_value_str(&rhs_part)?;

    outputs::mainfn_append(&format!("   ; equals__u8_u8 {} {}", lhs, rhs));
    outputs::mainfn_append(&format!("   lda {}", rhs_res));
    outputs::mainfn_append(&format!("   sta {}", lhs_res));
    outputs::mainfn_append("");

    return Ok(());
}

pub fn as_types_u8_u8ptr(part: LinePart) -> Result<(), VError> {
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
    if !(vartype == "u8" || vartype == "char") {
        warnmsg(
            part.ln_no,
            &format!(
                "Expected a u8 type; got `{}`, which is type `{}`",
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
            return errmsg(part.ln_no, &format!("Undeclared variable `{}`.", rhs));
        }
    }
    if !(vartype_rhs == "u8:ptr" || vartype_rhs == "char:ptr" || vartype_rhs == "ptr") {
        warnmsg(
            part.ln_no,
            &format!(
                "Expected a u8ptr type; got `{}`, which is type `{}`",
                rhs, vartype_rhs
            ),
        )
    }

    outputs::mainfn_append(&format!("   ; equals__u8_u8ptr {} {}", lhs, rhs));
    outputs::mainfn_append(&format!("   lda {rhs_res}"));
    outputs::mainfn_append(&format!("   sta ZP_PTR_1"));
    outputs::mainfn_append(&format!("   lda {rhs_res}+1"));
    outputs::mainfn_append(&format!("   sta ZP_PTR_1+1"));
    outputs::mainfn_append(&format!("   ldy #0"));
    outputs::mainfn_append(&format!("   lda (ZP_PTR_1),y"));
    outputs::mainfn_append(&format!("   sta {}", lhs_res));
    outputs::mainfn_append("");

    return Ok(());
}

pub fn as_types_u8_sb(part: LinePart) -> Result<(), VError> {
    let lhs = part.get_next().next;
    let lhs_part = part.get_next();
    let rhs = lhs_part.get_next().next;
    let rhs_part = lhs_part.get_next();
    let sb_no = rhs_part.get_next().next;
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
    if !(vartype == "u8" || vartype == "char") {
        warnmsg(
            part.ln_no,
            &format!(
                "Expected a u8 type; got `{}`, which is type `{}`",
                lhs, vartype
            ),
        );
    }

    rhs_res = get::var_fullname(&rhs);
    let ld_ln = match &sb_no[..] {
        "0" => format!("   lda {rhs_res}"),
        "1" => format!("   lda {rhs_res}+1"),
        "2" => format!("   lda {rhs_res}+2"),
        "3" => format!("   lda {rhs_res}+3"),
        _ => {
            return errmsg(part.ln_no, &format!("Unhandled subbyte_no `{}`.", sb_no));
        }
    };

    outputs::mainfn_append(&format!("   ; equals__u8_sb {} {} {}", lhs, rhs, sb_no));
    outputs::mainfn_append(&ld_ln);
    outputs::mainfn_append(&format!("   sta {lhs_res}"));
    outputs::mainfn_append("");

    return Ok(());
}

pub fn as_types_u8_sbptr(part: LinePart) -> Result<(), VError> {
    let lhs = part.get_next().next;
    let lhs_part = part.get_next();
    let rhs = lhs_part.get_next().next;
    let rhs_part = lhs_part.get_next();
    let sb_no = rhs_part.get_next().next;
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
    if !(vartype == "u8" || vartype == "char") {
        warnmsg(
            part.ln_no,
            &format!(
                "Expected a u8 type; got `{}`, which is type `{}`",
                lhs, vartype
            ),
        )
    }

    rhs_res = get::var_fullname(&rhs);
    let ld_ln = match &sb_no[..] {
        "0" => format!("   ldy #0"),
        "1" => format!("   ldy #1"),
        "2" => format!("   ldy #2"),
        "3" => format!("   ldy #3"),
        _ => {
            return errmsg(part.ln_no, &format!("Unhandled subbyte_no `{}`.", sb_no));
        }
    };

    outputs::mainfn_append(&format!("   ; equals__u8_sbptr {} {} {}", lhs, rhs, sb_no));
    outputs::mainfn_append(&format!("   lda {rhs_res}"));
    outputs::mainfn_append(&format!("   sta ZP_PTR_1"));
    outputs::mainfn_append(&format!("   lda {rhs_res}+1"));
    outputs::mainfn_append(&format!("   sta ZP_PTR_1+1"));
    outputs::mainfn_append(&ld_ln);
    outputs::mainfn_append(&format!("   lda (ZP_PTR_1),y"));
    outputs::mainfn_append(&format!("   sta {}", lhs_res));
    outputs::mainfn_append("");

    return Ok(());
}

pub fn as_types_sb_u8(part: LinePart) -> Result<(), VError> {
    let lhs = part.get_next().next;
    let lhs_part = part.get_next();
    let sb_no = lhs_part.get_next().next;
    let rhs = lhs_part.get_next().get_next().next;
    let lhs_res: String;
    let rhs_res: String;

    check::is_varname(lhs_part)?;
    lhs_res = get::var_fullname(&lhs);

    if outputs::get_vartype(&lhs_res).is_none() {
        return errmsg(part.ln_no, &format!("Undeclared variable `{}`.", lhs));
    }

    rhs_res = get::var_fullname(&rhs);

    outputs::mainfn_append(&format!("   ; equals__sb_u8 {} {} {}", lhs, rhs, sb_no));
    outputs::mainfn_append(&format!("   lda {rhs_res}"));
    outputs::mainfn_append(&format!("   sta {lhs_res}+{sb_no}"));
    outputs::mainfn_append("");

    return Ok(());
}

pub fn as_types_sbptr_u8(part: LinePart) -> Result<(), VError> {
    let lhs = part.get_next().next;
    let lhs_part = part.get_next();
    let sb_no = lhs_part.get_next().next;
    let rhs = lhs_part.get_next().get_next().next;
    let lhs_res: String;
    let rhs_res: String;

    check::is_varname(lhs_part)?;
    lhs_res = get::var_fullname(&lhs);

    if outputs::get_vartype(&lhs_res).is_none() {
        return errmsg(part.ln_no, &format!("Undeclared variable `{}`.", lhs));
    }

    rhs_res = get::var_fullname(&rhs);

    outputs::mainfn_append(&format!("   ; equals__sbptr_u8 {} {} {}", lhs, sb_no, rhs));
    outputs::mainfn_append(&format!("   lda {lhs_res}"));
    outputs::mainfn_append(&format!("   sta ZP_PTR_1"));
    outputs::mainfn_append(&format!("   lda {lhs_res}+1"));
    outputs::mainfn_append(&format!("   sta ZP_PTR_1+1"));
    outputs::mainfn_append(&format!("   ldy #{sb_no}"));
    outputs::mainfn_append(&format!("   lda {rhs_res}"));
    outputs::mainfn_append(&format!("   sta (ZP_PTR_1),y"));
    outputs::mainfn_append("");

    return Ok(());
}

pub fn as_types_sb_sb(part: LinePart) -> Result<(), VError> {
    let lhs = part.get_next().next;
    let lhs_part = part.get_next();
    let sb_no_to = lhs_part.get_next().next;
    let rhs = lhs_part.get_next().get_next().next;
    let rhs_part = lhs_part.get_next().get_next();
    let sb_no_from = rhs_part.get_next().next;
    let lhs_res: String;
    let rhs_res: String;

    check::is_varname(lhs_part)?;
    lhs_res = get::var_fullname(&lhs);

    if outputs::get_vartype(&lhs_res).is_none() {
        return errmsg(part.ln_no, &format!("Undeclared variable `{}`.", lhs));
    }

    rhs_res = get::var_fullname(&rhs);
    let ld_ln = match &sb_no_from[..] {
        "0" => format!("   lda {rhs_res}"),
        "1" => format!("   lda {rhs_res}+1"),
        "2" => format!("   lda {rhs_res}+2"),
        "3" => format!("   lda {rhs_res}+3"),
        _ => {
            return errmsg(
                part.ln_no,
                &format!("Unhandled subbyte_no `{}`.", sb_no_from),
            );
        }
    };

    outputs::mainfn_append(&format!(
        "   ; equals__sb_sb {} {} {} {}",
        lhs, sb_no_to, rhs, sb_no_from
    ));
    outputs::mainfn_append(&ld_ln);
    outputs::mainfn_append(&format!("   sta {lhs_res}+{sb_no_to}"));
    outputs::mainfn_append("");

    return Ok(());
}

pub fn as_types_sbptr_sbptr(part: LinePart) -> Result<(), VError> {
    let lhs = part.get_next().next;
    let lhs_part = part.get_next();
    let sb_no_to = lhs_part.get_next().next;
    let rhs = lhs_part.get_next().get_next().next;
    let rhs_part = lhs_part.get_next().get_next();
    let sb_no_from = rhs_part.get_next().next;
    let lhs_res: String;
    let rhs_res: String;

    check::is_varname(lhs_part)?;
    lhs_res = get::var_fullname(&lhs);

    if outputs::get_vartype(&lhs_res).is_none() {
        return errmsg(part.ln_no, &format!("Undeclared variable `{}`.", lhs));
    }

    rhs_res = get::var_fullname(&rhs);
    let ld_ln = match &sb_no_from[..] {
        "0" => format!("   ldy #0"),
        "1" => format!("   ldy #1"),
        "2" => format!("   ldy #2"),
        "3" => format!("   ldy #3"),
        _ => {
            return errmsg(
                part.ln_no,
                &format!("Unhandled subbyte_no `{}`.", sb_no_from),
            );
        }
    };

    outputs::mainfn_append(&format!(
        "   ; equals__sbptr_sbptr {} {} {} {}",
        lhs, sb_no_to, rhs, sb_no_from
    ));
    outputs::mainfn_append(&format!("   lda {lhs_res}"));
    outputs::mainfn_append(&format!("   sta ZP_PTR_1"));
    outputs::mainfn_append(&format!("   lda {lhs_res}+1"));
    outputs::mainfn_append(&format!("   sta ZP_PTR_1+1"));
    //
    outputs::mainfn_append(&format!("   lda {rhs_res}"));
    outputs::mainfn_append(&format!("   sta ZP_PTR_2"));
    outputs::mainfn_append(&format!("   lda {rhs_res}+1"));
    outputs::mainfn_append(&format!("   sta ZP_PTR_2+1"));
    outputs::mainfn_append(&ld_ln);
    //
    outputs::mainfn_append(&format!("   ldy #{sb_no_to}"));
    outputs::mainfn_append(&format!("   sta (ZP_PTR_1),y"));
    outputs::mainfn_append("");

    return Ok(());
}

pub fn as_types_u8_u16(part: LinePart) -> Result<(), VError> {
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

    rhs_res = fn_args::get_u16_value_str(&rhs_part)?;

    outputs::mainfn_append(&format!("   ; equals__u8_u16 {} {}", lhs, rhs));

    if rhs_res.starts_with("#") {
        outputs::mainfn_append(&format!("   lda #<{}", &rhs_res[1..]));
        outputs::mainfn_append(&format!("   sta {lhs_res}"));
    } else {
        outputs::mainfn_append(&format!("   lda {rhs_res}"));
        outputs::mainfn_append(&format!("   sta {lhs_res}"));
    }

    outputs::mainfn_append("");

    return Ok(());
}

pub fn as_types_u8ptr_u8(part: LinePart) -> Result<(), VError> {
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
    let vartype: String;
    match outputs::get_vartype(&lhs_res) {
        Some(vtype) => {
            vartype = vtype;
        }
        None => {
            return errmsg(part.ln_no, &format!("Undeclared variable `{}`.", lhs));
        }
    }
    if !(vartype == "u8:ptr" || vartype == "char:ptr" || vartype == "ptr") {
        warnmsg(
            part.ln_no,
            &format!(
                "Expected a u8ptr type; got `{}`, which is type `{}`",
                lhs, vartype
            ),
        )
    }

    rhs_res = fn_args::get_u8_value_str(&rhs_part)?;

    outputs::mainfn_append(&format!("   ; equals__u8ptr_u8 {} {}", lhs, rhs));
    outputs::mainfn_append(&format!("   lda {lhs_res}"));
    outputs::mainfn_append(&format!("   sta ZP_PTR_1"));
    outputs::mainfn_append(&format!("   lda {lhs_res}+1"));
    outputs::mainfn_append(&format!("   sta ZP_PTR_1+1"));
    outputs::mainfn_append(&format!("   ldy #0"));
    outputs::mainfn_append(&format!("   lda {}", rhs_res));
    outputs::mainfn_append(&format!("   sta (ZP_PTR_1),y"));
    outputs::mainfn_append("");

    return Ok(());
}

pub fn as_types_u8ptr_u16(part: LinePart) -> Result<(), VError> {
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
    let vartype: String;
    match outputs::get_vartype(&lhs_res) {
        Some(vtype) => {
            vartype = vtype;
        }
        None => {
            return errmsg(part.ln_no, &format!("Undeclared variable `{}`.", lhs));
        }
    }
    if vartype != "u8:ptr" {
        warnmsg(
            part.ln_no,
            &format!(
                "Expected a u8ptr type; got `{}`, which is type `{}`",
                lhs, vartype
            ),
        )
    }

    rhs_res = fn_args::get_u16_value_str(&rhs_part)?;

    outputs::mainfn_append(&format!("   ; equals__u8ptr_u16 {} {}", lhs, rhs));
    outputs::mainfn_append(&format!("   lda {lhs_res}"));
    outputs::mainfn_append(&format!("   sta ZP_PTR_1"));
    outputs::mainfn_append(&format!("   lda {lhs_res}+1"));
    outputs::mainfn_append(&format!("   sta ZP_PTR_1+1"));
    outputs::mainfn_append(&format!("   ldy #0"));
    outputs::mainfn_append(&format!("   lda {}", rhs_res));
    outputs::mainfn_append(&format!("   sta (ZP_PTR_1),y"));
    outputs::mainfn_append("");

    return Ok(());
}

pub fn as_types_u8ptr_u24(part: LinePart) -> Result<(), VError> {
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
    let vartype: String;
    match outputs::get_vartype(&lhs_res) {
        Some(vtype) => {
            vartype = vtype;
        }
        None => {
            return errmsg(part.ln_no, &format!("Undeclared variable `{}`.", lhs));
        }
    }
    if vartype != "u8:ptr" {
        warnmsg(
            part.ln_no,
            &format!(
                "Expected a u8ptr type; got `{}`, which is type `{}`",
                lhs, vartype
            ),
        )
    }

    rhs_res = fn_args::get_u24_value_str(&rhs_part)?;

    outputs::mainfn_append(&format!("   ; equals__u8ptr_u24 {} {}", lhs, rhs));
    outputs::mainfn_append(&format!("   lda {lhs_res}"));
    outputs::mainfn_append(&format!("   sta ZP_PTR_1"));
    outputs::mainfn_append(&format!("   lda {lhs_res}+1"));
    outputs::mainfn_append(&format!("   sta ZP_PTR_1+1"));
    outputs::mainfn_append(&format!("   ldy #0"));
    outputs::mainfn_append(&format!("   lda {}", rhs_res));
    outputs::mainfn_append(&format!("   sta (ZP_PTR_1),y"));
    outputs::mainfn_append("");

    return Ok(());
}
