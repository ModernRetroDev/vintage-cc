use crate::vll::check;
use crate::vll::fn_args;
use crate::vll::get;
use crate::vll::outputs;

use crate::vll::line_part::LinePart;

use crate::vll::errmsg::errmsg;
use crate::vll::errmsg::warnmsg;
use crate::vll::errmsg::VError;

pub fn as_types_u24_char(part: LinePart) -> Result<(), VError> {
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
    if vartype != "u24" {
        warnmsg(
            part.ln_no,
            &format!(
                "Expected a u24 type; got `{}`, which is type `{}`",
                lhs, vartype
            ),
        )
    }

    rhs_res = fn_args::get_char_value_str(&rhs_part)?;

    outputs::mainfn_append(&format!("   ; equals__u24_char {} {}", lhs, rhs));

    if rhs_res.starts_with("#") {
        let rhs_val = &rhs_res[1..].parse::<i64>().unwrap();
        let rhs_hexstr: String = format!("{:02X}", rhs_val);
        //
        outputs::mainfn_append(&format!("   lda #${rhs_hexstr}"));
        outputs::mainfn_append(&format!("   sta {lhs_res}"));
        outputs::mainfn_append("   lda #0");
        outputs::mainfn_append(&format!("   sta {lhs_res}+1"));
        outputs::mainfn_append(&format!("   sta {lhs_res}+2"));
    } else {
        outputs::mainfn_append(&format!("   lda {rhs_res}"));
        outputs::mainfn_append(&format!("   sta {lhs_res}"));
        outputs::mainfn_append("   lda #0");
        outputs::mainfn_append(&format!("   sta {lhs_res}+1"));
        outputs::mainfn_append(&format!("   sta {lhs_res}+2"));
    }
    outputs::mainfn_append("");

    return Ok(());
}

pub fn as_types_u24_u8(part: LinePart, bool_as_u8: bool) -> Result<(), VError> {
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
    if vartype != "u24" {
        warnmsg(
            part.ln_no,
            &format!(
                "Expected a u24 type; got `{}`, which is type `{}`",
                lhs, vartype
            ),
        )
    }

    if bool_as_u8 {
        rhs_res = get::var_fullname(&rhs_part.next).clone();
    } else {
        rhs_res = fn_args::get_u8_value_str(&rhs_part)?;
    }

    if bool_as_u8 {
        outputs::mainfn_append(&format!("   ; equals__u24_bool {} {}", lhs, rhs));
    } else {
        outputs::mainfn_append(&format!("   ; equals__u24_u8 {} {}", lhs, rhs));
    }

    if rhs_res.starts_with("#") {
        let rhs_val = &rhs_res[1..].parse::<i64>().unwrap();
        let rhs_hexstr: String = format!("{:02X}", rhs_val);
        //
        outputs::mainfn_append(&format!("   lda #${rhs_hexstr}"));
        outputs::mainfn_append(&format!("   sta {lhs_res}"));
        outputs::mainfn_append("   lda #0");
        outputs::mainfn_append(&format!("   sta {lhs_res}+1"));
        outputs::mainfn_append(&format!("   sta {lhs_res}+2"));
    } else {
        outputs::mainfn_append(&format!("   lda {rhs_res}"));
        outputs::mainfn_append(&format!("   sta {lhs_res}"));
        outputs::mainfn_append("   lda #0");
        outputs::mainfn_append(&format!("   sta {lhs_res}+1"));
        outputs::mainfn_append(&format!("   sta {lhs_res}+2"));
    }
    outputs::mainfn_append("");

    return Ok(());
}

pub fn as_types_u24_u16(part: LinePart) -> Result<(), VError> {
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
    if vartype != "u24" {
        warnmsg(
            part.ln_no,
            &format!(
                "Expected a u24 type; got `{}`, which is type `{}`",
                lhs, vartype
            ),
        )
    }

    rhs_res = fn_args::get_u16_value_str(&rhs_part)?;

    outputs::mainfn_append(&format!("   ; equals__u24_u16 {} {}", lhs, rhs));

    if rhs_res.starts_with("#") {
        let rhs_val = &rhs_res[1..].parse::<i64>().unwrap();
        let rhs_hexstr: String = format!("{:04X}", rhs_val);
        // b0 is the low byte
        let rhs_hex_b0 = &rhs_hexstr[2..4];
        // b1 is the high byte
        let rhs_hex_b1 = &rhs_hexstr[0..2];

        outputs::mainfn_append(&format!("   lda #${rhs_hex_b0}"));
        outputs::mainfn_append(&format!("   sta {lhs_res}"));
        outputs::mainfn_append(&format!("   lda #${rhs_hex_b1}"));
        outputs::mainfn_append(&format!("   sta {lhs_res}+1"));
        outputs::mainfn_append("   lda #0");
        outputs::mainfn_append(&format!("   sta {lhs_res}+2"));
    } else {
        outputs::mainfn_append(&format!("   lda {rhs_res}"));
        outputs::mainfn_append(&format!("   sta {lhs_res}"));
        outputs::mainfn_append(&format!("   lda {rhs_res}+1"));
        outputs::mainfn_append(&format!("   sta {lhs_res}+1"));
        outputs::mainfn_append("   lda #0");
        outputs::mainfn_append(&format!("   sta {lhs_res}+2"));
    }
    outputs::mainfn_append("");

    return Ok(());
}

pub fn as_types_u24_u24(part: LinePart) -> Result<(), VError> {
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
    if vartype != "u24" {
        warnmsg(
            part.ln_no,
            &format!(
                "Expected a u24 type; got `{}`, which is type `{}`",
                lhs, vartype
            ),
        )
    }

    rhs_res = fn_args::get_u24_value_str(&rhs_part)?;

    outputs::mainfn_append(&format!("   ; equals__u24_u24 {} {}", lhs, rhs));

    if rhs_res.starts_with("#") {
        let rhs_val = &rhs_res[1..].parse::<i64>().unwrap();
        let rhs_hexstr: String = format!("{:06X}", rhs_val);
        // b0 is the low byte
        let rhs_hex_b0 = &rhs_hexstr[4..6];
        // b1 is the med byte
        let rhs_hex_b1 = &rhs_hexstr[2..4];
        // b2 is the high byte
        let rhs_hex_b2 = &rhs_hexstr[0..2];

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

pub fn as_types_u24_u8ptr(part: LinePart) -> Result<(), VError> {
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
    if vartype != "u24" {
        warnmsg(
            part.ln_no,
            &format!(
                "Expected a u24 type; got `{}`, which is type `{}`",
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
    if vartype_rhs != "u8:ptr" {
        warnmsg(
            part.ln_no,
            &format!(
                "Expected a u8ptr type; got `{}`, which is type `{}`",
                rhs, vartype_rhs
            ),
        )
    }

    outputs::mainfn_append(&format!("   ; equals__u24_u8ptr {} {}", lhs, rhs));

    outputs::mainfn_append(&format!("   lda {rhs_res}"));
    outputs::mainfn_append(&format!("   sta ZP_PTR_1"));
    outputs::mainfn_append(&format!("   lda {rhs_res}+1"));
    outputs::mainfn_append(&format!("   sta ZP_PTR_1+1"));
    outputs::mainfn_append(&format!("   ldy #0"));
    //
    outputs::mainfn_append(&format!("   lda (ZP_PTR_1),y"));
    outputs::mainfn_append(&format!("   sta {lhs_res}"));
    outputs::mainfn_append("   lda #0");
    outputs::mainfn_append(&format!("   sta {lhs_res}+1"));
    outputs::mainfn_append(&format!("   sta {lhs_res}+2"));
    outputs::mainfn_append("");

    return Ok(());
}

pub fn as_types_u24_u16ptr(part: LinePart) -> Result<(), VError> {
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
    if vartype != "u24" {
        warnmsg(
            part.ln_no,
            &format!(
                "Expected a u24 type; got `{}`, which is type `{}`",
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
    if vartype_rhs != "u16:ptr" {
        warnmsg(
            part.ln_no,
            &format!(
                "Expected a u16ptr type; got `{}`, which is type `{}`",
                rhs, vartype_rhs
            ),
        )
    }

    outputs::mainfn_append(&format!("   ; equals__u24_u16ptr {} {}", lhs, rhs));

    outputs::mainfn_append(&format!("   lda {rhs_res}"));
    outputs::mainfn_append(&format!("   sta ZP_PTR_1"));
    outputs::mainfn_append(&format!("   lda {rhs_res}+1"));
    outputs::mainfn_append(&format!("   sta ZP_PTR_1+1"));
    outputs::mainfn_append(&format!("   ldy #0"));
    //
    outputs::mainfn_append(&format!("   lda (ZP_PTR_1),y"));
    outputs::mainfn_append(&format!("   sta {lhs_res}"));
    outputs::mainfn_append(&format!("   iny"));
    outputs::mainfn_append(&format!("   lda (ZP_PTR_1),y"));
    outputs::mainfn_append(&format!("   sta {lhs_res}+1"));
    outputs::mainfn_append("   lda #0");
    outputs::mainfn_append(&format!("   sta {lhs_res}+2"));
    outputs::mainfn_append("");

    return Ok(());
}

pub fn as_types_u24_u24ptr(part: LinePart) -> Result<(), VError> {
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
    if vartype != "u24" {
        warnmsg(
            part.ln_no,
            &format!(
                "Expected a u24 type; got `{}`, which is type `{}`",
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
    if !(vartype_rhs == "u24:ptr" || vartype_rhs == "ptr") {
        warnmsg(
            part.ln_no,
            &format!(
                "Expected a u24ptr type; got `{}`, which is type `{}`",
                rhs, vartype_rhs
            ),
        )
    }

    outputs::mainfn_append(&format!("   ; equals__u24_u24ptr {} {}", lhs, rhs));

    outputs::mainfn_append(&format!("   lda {rhs_res}"));
    outputs::mainfn_append(&format!("   sta ZP_PTR_1"));
    outputs::mainfn_append(&format!("   lda {rhs_res}+1"));
    outputs::mainfn_append(&format!("   sta ZP_PTR_1+1"));
    outputs::mainfn_append(&format!("   ldy #0"));
    //
    outputs::mainfn_append(&format!("   lda (ZP_PTR_1),y"));
    outputs::mainfn_append(&format!("   sta {lhs_res}"));
    outputs::mainfn_append(&format!("   iny"));
    outputs::mainfn_append(&format!("   lda (ZP_PTR_1),y"));
    outputs::mainfn_append(&format!("   sta {lhs_res}+1"));
    outputs::mainfn_append(&format!("   iny"));
    outputs::mainfn_append(&format!("   lda (ZP_PTR_1),y"));
    outputs::mainfn_append(&format!("   sta {lhs_res}+2"));
    outputs::mainfn_append("");

    return Ok(());
}

pub fn as_types_u24ptr_u24(part: LinePart) -> Result<(), VError> {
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
    if !(vartype == "u24:ptr" || vartype == "ptr") {
        warnmsg(
            part.ln_no,
            &format!(
                "Expected a u24ptr type; got `{}`, which is type `{}`",
                lhs, vartype
            ),
        )
    }

    if !fn_args::is_type_u24(&rhs_part) {
        return Err(VError::Handled);
    }
    rhs_res = fn_args::get_u24_value_str(&rhs_part)?;

    outputs::mainfn_append(&format!("   ; equals__u24ptr_u24 {} {}", lhs, rhs));
    outputs::mainfn_append(&format!("   lda {lhs_res}"));
    outputs::mainfn_append(&format!("   sta ZP_PTR_1"));
    outputs::mainfn_append(&format!("   lda {lhs_res}+1"));
    outputs::mainfn_append(&format!("   sta ZP_PTR_1+1"));
    outputs::mainfn_append(&format!("   ldy #0"));

    if rhs_res.starts_with("#") {
        let rhs_val = &rhs_res[1..].parse::<i64>().unwrap();
        let rhs_hexstr: String = format!("{:06X}", rhs_val);
        // b0 is the low byte
        let rhs_hex_b0 = &rhs_hexstr[4..6];
        // b1 is the med byte
        let rhs_hex_b1 = &rhs_hexstr[2..4];
        // b2 is the high byte
        let rhs_hex_b2 = &rhs_hexstr[0..2];

        outputs::mainfn_append(&format!("   lda #${rhs_hex_b0}"));
        outputs::mainfn_append(&format!("   sta (ZP_PTR_1),y"));
        outputs::mainfn_append(&format!("   iny"));
        outputs::mainfn_append(&format!("   lda #${rhs_hex_b1}"));
        outputs::mainfn_append(&format!("   sta (ZP_PTR_1),y"));
        outputs::mainfn_append(&format!("   iny"));
        outputs::mainfn_append(&format!("   lda #${rhs_hex_b2}"));
        outputs::mainfn_append(&format!("   sta (ZP_PTR_1),y"));
        outputs::mainfn_append(&format!("   iny"));
    } else {
        outputs::mainfn_append(&format!("   lda {rhs_res}"));
        outputs::mainfn_append(&format!("   sta (ZP_PTR_1),y"));
        outputs::mainfn_append(&format!("   iny"));
        outputs::mainfn_append(&format!("   lda {rhs_res}+1"));
        outputs::mainfn_append(&format!("   sta (ZP_PTR_1),y"));
        outputs::mainfn_append(&format!("   iny"));
        outputs::mainfn_append(&format!("   lda {rhs_res}+2"));
        outputs::mainfn_append(&format!("   sta (ZP_PTR_1),y"));
    }

    outputs::mainfn_append("");

    return Ok(());
}

pub fn as_types_u16_dataaddr(part: LinePart) -> Result<(), VError> {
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
    if vartype != "u16" {
        warnmsg(
            part.ln_no,
            &format!(
                "Expected a u16 type; got `{}`, which is type `{}`",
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

    outputs::mainfn_append(&format!("   ; equals__u16_dataaddr {} {}", lhs, rhs));

    outputs::mainfn_append(&format!("   lda {rhs_res}{addr_adder}"));
    outputs::mainfn_append(&format!("   sta {lhs_res}"));
    outputs::mainfn_append(&format!("   lda {rhs_res}{addr_adder}+1"));
    outputs::mainfn_append(&format!("   sta {lhs_res}+1"));

    outputs::mainfn_append("");

    return Ok(());
}

pub fn as_types_u24_dataaddr(part: LinePart) -> Result<(), VError> {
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
    if vartype != "u24" {
        warnmsg(
            part.ln_no,
            &format!(
                "Expected a u24 type; got `{}`, which is type `{}`",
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

    outputs::mainfn_append(&format!("   ; equals__u24_dataaddr {} {}", lhs, rhs));

    outputs::mainfn_append(&format!("   lda {rhs_res}{addr_adder}"));
    outputs::mainfn_append(&format!("   sta {lhs_res}"));
    outputs::mainfn_append(&format!("   lda {rhs_res}{addr_adder}+1"));
    outputs::mainfn_append(&format!("   sta {lhs_res}+1"));
    outputs::mainfn_append("   lda #0");
    outputs::mainfn_append(&format!("   sta {lhs_res}+2"));

    outputs::mainfn_append("");

    return Ok(());
}
