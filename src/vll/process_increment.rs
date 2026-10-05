use crate::vll::get;
use crate::vll::outputs;

use crate::vll::line_part::LinePart;

use crate::vll::errmsg::errmsg;
use crate::vll::errmsg::warnmsg;
use crate::vll::errmsg::VError;

fn as_type_i8(part: LinePart) -> Result<(), VError> {
    let thisvar = part.get_next().next;
    let thisvar_part = part.get_next();
    let thisvar_res: String;

    // read in the variable name
    if !thisvar_part.is_varname() {
        return errmsg(part.ln_no, &format!("Expected varname, got `{}`", thisvar));
    }
    thisvar_res = get::var_fullname(&thisvar);

    let vtype = outputs::get_vartype(&thisvar_res).unwrap();
    if vtype != "i8" {
        warnmsg(
            part.ln_no,
            &format!(
                "Expected an i8 type; got `{}`, which is type `{}`",
                thisvar, vtype
            ),
        )
    }

    outputs::mainfn_append(&format!("   ; increment__i8 {thisvar}"));
    outputs::mainfn_append(&format!("   lda {thisvar_res}"));
    outputs::mainfn_append("   clc ; clear carry");
    outputs::mainfn_append("   adc #1");
    outputs::mainfn_append(&format!("   sta {thisvar_res}"));
    outputs::mainfn_append("");

    return Ok(());
}

fn as_type_i16(part: LinePart) -> Result<(), VError> {
    let thisvar = part.get_next().next;
    let thisvar_part = part.get_next();
    let thisvar_res: String;

    // read in the variable name
    if !thisvar_part.is_varname() {
        return errmsg(part.ln_no, &format!("Expected varname, got `{}`", thisvar));
    }
    thisvar_res = get::var_fullname(&thisvar);

    let vtype = outputs::get_vartype(&thisvar_res).unwrap();
    if vtype != "i16" {
        warnmsg(
            part.ln_no,
            &format!(
                "Expected an i16 type; got `{}`, which is type `{}`",
                thisvar, vtype
            ),
        )
    }

    outputs::mainfn_append(&format!("   ; increment__i16 {thisvar}"));
    outputs::mainfn_append(&format!("   lda {thisvar_res}"));
    outputs::mainfn_append("   clc ; clear carry");
    outputs::mainfn_append("   adc #1");
    outputs::mainfn_append(&format!("   sta {thisvar_res}"));
    //
    outputs::mainfn_append(&format!("   lda {thisvar_res}+1"));
    outputs::mainfn_append("   adc #0");
    outputs::mainfn_append(&format!("   sta {thisvar_res}+1"));
    outputs::mainfn_append("");

    return Ok(());
}

fn as_type_i24(part: LinePart) -> Result<(), VError> {
    let thisvar = part.get_next().next;
    let thisvar_part = part.get_next();
    let thisvar_res: String;

    // read in the variable name
    if !thisvar_part.is_varname() {
        return errmsg(part.ln_no, &format!("Expected varname, got `{}`", thisvar));
    }
    thisvar_res = get::var_fullname(&thisvar);

    let vtype = outputs::get_vartype(&thisvar_res).unwrap();
    if vtype != "i24" {
        warnmsg(
            part.ln_no,
            &format!(
                "Expected an i24 type; got `{}`, which is type `{}`",
                thisvar, vtype
            ),
        )
    }

    outputs::mainfn_append(&format!("   ; increment__i24 {thisvar}"));
    outputs::mainfn_append(&format!("   lda {thisvar_res}"));
    outputs::mainfn_append("   clc ; clear carry");
    outputs::mainfn_append("   adc #1");
    outputs::mainfn_append(&format!("   sta {thisvar_res}"));
    //
    outputs::mainfn_append(&format!("   lda {thisvar_res}+1"));
    outputs::mainfn_append("   adc #0");
    outputs::mainfn_append(&format!("   sta {thisvar_res}+1"));
    //
    outputs::mainfn_append(&format!("   lda {thisvar_res}+2"));
    outputs::mainfn_append("   adc #0");
    outputs::mainfn_append(&format!("   sta {thisvar_res}+2"));
    outputs::mainfn_append("");

    return Ok(());
}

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

    outputs::mainfn_append(&format!("   ; increment__ptr {thisvar}"));
    outputs::mainfn_append(&format!("   lda {thisvar_res}"));
    outputs::mainfn_append("   clc ; clear carry");
    outputs::mainfn_append("   adc #1");
    outputs::mainfn_append(&format!("   sta {thisvar_res}"));
    //
    outputs::mainfn_append(&format!("   lda {thisvar_res}+1"));
    outputs::mainfn_append("   adc #0");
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

    outputs::mainfn_append(&format!("   ; increment__u8 {thisvar}"));
    outputs::mainfn_append(&format!("   lda {thisvar_res}"));
    outputs::mainfn_append("   clc ; clear carry");
    outputs::mainfn_append("   adc #1");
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

    outputs::mainfn_append(&format!("   ; increment__u16 {thisvar}"));
    outputs::mainfn_append(&format!("   lda {thisvar_res}"));
    outputs::mainfn_append("   clc ; clear carry");
    outputs::mainfn_append("   adc #1");
    outputs::mainfn_append(&format!("   sta {thisvar_res}"));
    //
    outputs::mainfn_append(&format!("   lda {thisvar_res}+1"));
    outputs::mainfn_append("   adc #0");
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

    outputs::mainfn_append(&format!("   ; increment__u24 {thisvar}"));
    outputs::mainfn_append(&format!("   lda {thisvar_res}"));
    outputs::mainfn_append("   clc ; clear carry");
    outputs::mainfn_append("   adc #1");
    outputs::mainfn_append(&format!("   sta {thisvar_res}"));
    //
    outputs::mainfn_append(&format!("   lda {thisvar_res}+1"));
    outputs::mainfn_append("   adc #0");
    outputs::mainfn_append(&format!("   sta {thisvar_res}+1"));
    //
    outputs::mainfn_append(&format!("   lda {thisvar_res}+2"));
    outputs::mainfn_append("   adc #0");
    outputs::mainfn_append(&format!("   sta {thisvar_res}+2"));
    outputs::mainfn_append("");

    return Ok(());
}

pub fn now(part: LinePart) -> Result<(), VError> {
    match &part.next[..] {
        //--------------------------------------------------------------------//
        "increment__i8" => {
            return as_type_i8(part);
        }
        "increment__i16" => {
            return as_type_i16(part);
        }
        "increment__i24" => {
            return as_type_i24(part);
        }
        //--------------------------------------------------------------------//
        "increment__ptr" => {
            return as_type_ptr(part);
        }
        //--------------------------------------------------------------------//
        "increment__u8" => {
            return as_type_u8(part);
        }
        "increment__u16" => {
            return as_type_u16(part);
        }
        "increment__u24" => {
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
