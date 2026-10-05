use crate::vll::get;
use crate::vll::outputs;

use crate::vll::line_part::LinePart;

use crate::vll::errmsg::errmsg;
use crate::vll::errmsg::warnmsg;
use crate::vll::errmsg::VError;

fn as_type_ptr(part: LinePart) -> Result<(), VError> {
    let thisvar = part.get_next().next;
    let thisvar_part = part.get_next();
    let thisvar_res: String;

    // read in the variable name
    if !thisvar_part.is_varname() {
        return errmsg(part.ln_no, &format!("Expected varname, got `{}`", thisvar));
    }
    thisvar_res = get::var_fullname(&thisvar);

    let vtype = outputs::get_vartype(&thisvar_res).unwrap();
    if !vtype.ends_with(":ptr") {
        warnmsg(
            part.ln_no,
            &format!(
                "Expected a ptr type; got `{}`, which is type `{}`",
                thisvar, vtype
            ),
        )
    }

    outputs::mainfn_append(&format!("   ; decrement__ptr {thisvar}"));
    outputs::mainfn_append(&format!("   lda {thisvar_res}"));
    outputs::mainfn_append("   sec ; set carry");
    outputs::mainfn_append("   sbc #1");
    outputs::mainfn_append(&format!("   sta {thisvar_res}"));
    //
    outputs::mainfn_append(&format!("   lda {thisvar_res}+1"));
    outputs::mainfn_append("   sbc #0");
    outputs::mainfn_append(&format!("   sta {thisvar_res}+1"));
    outputs::mainfn_append("");

    return Ok(());
}

fn as_type_u8(part: LinePart) -> Result<(), VError> {
    let thisvar = part.get_next().next;
    let thisvar_part = part.get_next();
    let thisvar_res: String;

    // read in the variable name
    if !thisvar_part.is_varname() {
        return errmsg(part.ln_no, &format!("Expected varname, got `{}`", thisvar));
    }
    thisvar_res = get::var_fullname(&thisvar);

    let vtype = outputs::get_vartype(&thisvar_res).unwrap();
    if vtype != "u8" {
        warnmsg(
            part.ln_no,
            &format!(
                "Expected a u8 type; got `{}`, which is type `{}`",
                thisvar, vtype
            ),
        )
    }

    outputs::mainfn_append(&format!("   ; decrement__u8 {thisvar}"));
    outputs::mainfn_append(&format!("   lda {thisvar_res}"));
    outputs::mainfn_append("   sec ; set carry");
    outputs::mainfn_append("   sbc #1");
    outputs::mainfn_append(&format!("   sta {thisvar_res}"));
    outputs::mainfn_append("");

    return Ok(());
}

fn as_type_u16(part: LinePart) -> Result<(), VError> {
    let thisvar = part.get_next().next;
    let thisvar_part = part.get_next();
    let thisvar_res: String;

    // read in the variable name
    if !thisvar_part.is_varname() {
        return errmsg(part.ln_no, &format!("Expected varname, got `{}`", thisvar));
    }
    thisvar_res = get::var_fullname(&thisvar);

    let vtype = outputs::get_vartype(&thisvar_res).unwrap();
    if vtype != "u16" {
        warnmsg(
            part.ln_no,
            &format!(
                "Expected a u16 type; got `{}`, which is type `{}`",
                thisvar, vtype
            ),
        )
    }

    outputs::mainfn_append(&format!("   ; decrement__u16 {thisvar}"));
    outputs::mainfn_append(&format!("   lda {thisvar_res}"));
    outputs::mainfn_append("   sec ; set carry");
    outputs::mainfn_append("   sbc #1");
    outputs::mainfn_append(&format!("   sta {thisvar_res}"));
    //
    outputs::mainfn_append(&format!("   lda {thisvar_res}+1"));
    outputs::mainfn_append("   sbc #0");
    outputs::mainfn_append(&format!("   sta {thisvar_res}+1"));
    outputs::mainfn_append("");

    return Ok(());
}

fn as_type_u24(part: LinePart) -> Result<(), VError> {
    let thisvar = part.get_next().next;
    let thisvar_part = part.get_next();
    let thisvar_res: String;

    // read in the variable name
    if !thisvar_part.is_varname() {
        return errmsg(part.ln_no, &format!("Expected varname, got `{}`", thisvar));
    }
    thisvar_res = get::var_fullname(&thisvar);

    let vtype = outputs::get_vartype(&thisvar_res).unwrap();
    if vtype != "u24" {
        warnmsg(
            part.ln_no,
            &format!(
                "Expected a u24 type; got `{}`, which is type `{}`",
                thisvar, vtype
            ),
        )
    }

    outputs::mainfn_append(&format!("   ; decrement__u24 {thisvar}"));
    outputs::mainfn_append(&format!("   lda {thisvar_res}"));
    outputs::mainfn_append("   sec ; set carry");
    outputs::mainfn_append("   sbc #1");
    outputs::mainfn_append(&format!("   sta {thisvar_res}"));
    //
    outputs::mainfn_append(&format!("   lda {thisvar_res}+1"));
    outputs::mainfn_append("   sbc #0");
    outputs::mainfn_append(&format!("   sta {thisvar_res}+1"));
    //
    outputs::mainfn_append(&format!("   lda {thisvar_res}+2"));
    outputs::mainfn_append("   sbc #0");
    outputs::mainfn_append(&format!("   sta {thisvar_res}+2"));
    outputs::mainfn_append("");

    return Ok(());
}

pub fn now(part: LinePart) -> Result<(), VError> {
    if part.next == "decrement__ptr" {
        return as_type_ptr(part);
    } else if part.next == "decrement__u8" {
        return as_type_u8(part);
    } else if part.next == "decrement__u16" {
        return as_type_u16(part);
    } else if part.next == "decrement__u24" {
        return as_type_u24(part);
    } else {
        return errmsg(
            part.ln_no,
            &format!("Unhandled builtin function variant `{}`.", part.next),
        );
    }
}
