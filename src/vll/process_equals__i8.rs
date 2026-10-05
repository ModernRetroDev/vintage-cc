use crate::vll::fn_args;
use crate::vll::get;
use crate::vll::outputs;

use crate::vll::line_part::LinePart;

use crate::vll::errmsg::errmsg;
use crate::vll::errmsg::warnmsg;
use crate::vll::errmsg::VError;

pub fn as_types_i8_i8(part: LinePart) -> Result<(), VError> {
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
    if vartype != "i8" {
        warnmsg(
            part.ln_no,
            &format!(
                "Expected an i8 type; got `{}`, which is type `{}`",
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

    outputs::mainfn_append(&format!("   ; equals__i8_i8 {} {}", lhs, rhs));
    outputs::mainfn_append(&format!("   lda {}", rhs_res));
    outputs::mainfn_append(&format!("   sta {}", lhs_res));
    outputs::mainfn_append("");

    return Ok(());
}

pub fn as_types_i8_i8ptr(part: LinePart) -> Result<(), VError> {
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
    if vartype != "i8" {
        warnmsg(
            part.ln_no,
            &format!(
                "Expected an i8 type; got `{}`, which is type `{}`",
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
    if !(vartype_rhs == "i8:ptr" || vartype_rhs == "ptr") {
        warnmsg(
            part.ln_no,
            &format!(
                "Expected an i8ptr type; got `{}`, which is type `{}`",
                rhs, vartype_rhs
            ),
        )
    }

    outputs::mainfn_append(&format!("   ; equals__i8_i8ptr {} {}", lhs, rhs));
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

pub fn as_types_i8ptr_i8(part: LinePart) -> Result<(), VError> {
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
    if !(vartype == "i8:ptr" || vartype == "ptr") {
        warnmsg(
            part.ln_no,
            &format!(
                "Expected an i8ptr type; got `{}`, which is type `{}`",
                lhs, vartype
            ),
        )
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

    outputs::mainfn_append(&format!("   ; equals__i8ptr_i8 {} {}", lhs, rhs));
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

pub fn as_types_i8ptr_i16(_part: LinePart) -> Result<(), VError> {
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
    // if vartype != "u8:ptr" {
    //     println!(
    //         "WARNING: ln:{} EQUALS: Expected a u8ptr type; got `{}`, which is type `{}`",
    //         part.ln_no, lhs, vartype)
    // }

    // if !fn_args::is_type_u16(&rhs_part) {
    //     println!(
    //         "ERROR: ln:{} EQUALS: Expected a u16 type; got `{}` instead.",
    //         part.ln_no, rhs);
    //     return true;
    // }
    // match fn_args::get_u16_value_str(&rhs_part) {
    //     Some(val_str) => { rhs_res = val_str; },
    //     None => {
    //         println!("ERROR: ln:{} Failed to get u16 value of `{}`",
    //             part.ln_no, rhs_part.next);
    //         return true;
    //     },
    // };

    // outputs::mainfn_append(&format!("   ; equals__u8ptr_u16 {} {}",
    //     lhs, rhs));
    // outputs::mainfn_append(&format!("   lda {lhs_res}"));
    // outputs::mainfn_append(&format!("   sta ZP_PTR_1"));
    // outputs::mainfn_append(&format!("   lda {lhs_res}+1"));
    // outputs::mainfn_append(&format!("   sta ZP_PTR_1+1"));
    // outputs::mainfn_append(&format!("   ldy #0"));
    // outputs::mainfn_append(&format!("   lda {}", rhs_res));
    // outputs::mainfn_append(&format!("   sta (ZP_PTR_1),y"));
    // outputs::mainfn_append("");

    // return false;
}

pub fn as_types_i8ptr_i24(_part: LinePart) -> Result<(), VError> {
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
    // if vartype != "u8:ptr" {
    //     println!(
    //         "WARNING: ln:{} EQUALS: Expected a u8ptr type; got `{}`, which is type `{}`",
    //         part.ln_no, lhs, vartype)
    // }

    // if !fn_args::is_type_u24(&rhs_part) {
    //     println!(
    //         "ERROR: ln:{} EQUALS: Expected a u24 type; got `{}` instead.",
    //         part.ln_no, rhs);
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

    // outputs::mainfn_append(&format!("   ; equals__u8ptr_u24 {} {}",
    //     lhs, rhs));
    // outputs::mainfn_append(&format!("   lda {lhs_res}"));
    // outputs::mainfn_append(&format!("   sta ZP_PTR_1"));
    // outputs::mainfn_append(&format!("   lda {lhs_res}+1"));
    // outputs::mainfn_append(&format!("   sta ZP_PTR_1+1"));
    // outputs::mainfn_append(&format!("   ldy #0"));
    // outputs::mainfn_append(&format!("   lda {}", rhs_res));
    // outputs::mainfn_append(&format!("   sta (ZP_PTR_1),y"));
    // outputs::mainfn_append("");

    // return false;
}
