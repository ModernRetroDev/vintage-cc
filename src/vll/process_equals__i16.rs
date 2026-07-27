use crate::vll::fn_args;
use crate::vll::get;
use crate::vll::outputs;

use crate::vll::line_part::LinePart;

pub fn as_types_i16_bool(part: LinePart) -> bool {
    // set an i16 value from a bool value
    let lhs = part.get_next().next;
    let lhs_part = part.get_next();
    let rhs = lhs_part.get_next().next;
    let rhs_part = lhs_part.get_next();
    let lhs_res: String;
    let rhs_res: String;

    if !lhs_part.is_varname() {
        println!("ERROR: ln:{} Expected varname, got `{}`", part.ln_no, lhs);
        return true;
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
            println!("ERROR: ln:{} Undeclared variable `{}`.", part.ln_no, lhs);
            return true;
        }
    }
    if vartype != "i16" {
        println!(
            "WARNING: ln:{} EQUALS: Expected an i16 type; got `{}`, which is type `{}`",
            part.ln_no, lhs, vartype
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
            println!(
                "ERROR: ln:{} Unsupported bool type `{}`; expected true or false.",
                part.ln_no, lhs
            );
            return true;
        }
    }

    outputs::mainfn_append(&format!("   ; equals__i16_bool {} {}", lhs, rhs));
    outputs::mainfn_append(&format!("   lda {}", rhs_res));
    outputs::mainfn_append(&format!("   sta {}", lhs_res));
    outputs::mainfn_append("   lda #0");
    outputs::mainfn_append(&format!("   sta {}+1", lhs_res));
    outputs::mainfn_append("");

    return false;
}

pub fn as_types_i16_i8(part: LinePart) -> bool {
    // set an i16 value from an i8 value
    let lhs = part.get_next().next;
    let lhs_part = part.get_next();
    let rhs = lhs_part.get_next().next;
    let rhs_part = lhs_part.get_next();
    let lhs_res: String;
    let rhs_res: String;

    if !lhs_part.is_varname() {
        println!("ERROR: ln:{} Expected varname, got `{}`", part.ln_no, lhs);
        return true;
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
            println!("ERROR: ln:{} Undeclared variable `{}`.", part.ln_no, lhs);
            return true;
        }
    }
    if vartype != "i16" {
        println!(
            "WARNING: ln:{} EQUALS: Expected a i16 type; got `{}`, which is type `{}`",
            part.ln_no, lhs, vartype
        )
    }

    if !fn_args::is_type_i8(&rhs_part) {
        println!(
            "ERROR: ln:{} Provided value `{}`, is not of i8 type.",
            part.ln_no, rhs_part.next
        );
        return true;
    }
    match fn_args::get_i8_value_str(&rhs_part) {
        Some(val_str) => {
            rhs_res = val_str;
        }
        None => {
            println!(
                "ERROR: ln:{} Failed to get i8 value of `{}`",
                part.ln_no, rhs_part.next
            );
            return true;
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

    return false;
}

pub fn as_types_i16_i16(part: LinePart) -> bool {
    let lhs = part.get_next().next;
    let lhs_part = part.get_next();
    let rhs = lhs_part.get_next().next;
    let rhs_part = lhs_part.get_next();
    let lhs_res: String;
    let rhs_res: String;

    if !lhs_part.is_varname() {
        println!("ERROR: ln:{} Expected varname, got `{}`", part.ln_no, lhs);
        return true;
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
            println!("ERROR: ln:{} Undeclared variable `{}`.", part.ln_no, lhs);
            return true;
        }
    }
    if vartype != "i16" {
        println!(
            "WARNING: ln:{} EQUALS: Expected a i16 type; got `{}`, which is type `{}`",
            part.ln_no, lhs, vartype
        )
    }

    if !fn_args::is_type_i16(&rhs_part) {
        println!(
            "ERROR: ln:{} EQUALS: Expected a i16 type; got `{}` instead.",
            part.ln_no, rhs
        );
        return true;
    }
    match fn_args::get_i16_value_str(&rhs_part) {
        Some(val_str) => {
            rhs_res = val_str;
        }
        None => {
            println!(
                "ERROR: ln:{} Failed to get i16 value of `{}`",
                part.ln_no, rhs_part.next
            );
            return true;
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

    return false;
}

pub fn as_types_i16_i16ptr(part: LinePart) -> bool {
    let lhs = part.get_next().next;
    let lhs_part = part.get_next();
    let rhs = lhs_part.get_next().next;
    let lhs_res: String;
    let rhs_res: String;

    if !lhs_part.is_varname() {
        println!("ERROR: ln:{} Expected varname, got `{}`", part.ln_no, lhs);
        return true;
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
            println!("ERROR: ln:{} Undeclared variable `{}`.", part.ln_no, lhs);
            return true;
        }
    }
    if vartype != "i16" {
        println!(
            "WARNING: ln:{} EQUALS: Expected a i16 type; got `{}`, which is type `{}`",
            part.ln_no, lhs, vartype
        )
    }

    let vartype_rhs: String;
    rhs_res = get::var_fullname(&rhs);
    match outputs::get_vartype(&rhs_res) {
        Some(vtype) => {
            vartype_rhs = vtype;
        }
        None => {
            println!("ERROR: ln:{} Undeclared variable `{}`.", part.ln_no, lhs);
            return true;
        }
    }
    if !(vartype_rhs == "i16:ptr" || vartype_rhs == "ptr") {
        println!(
            "WARNING: ln:{} EQUALS: Expected a i16ptr type; got `{}`, which is type `{}`",
            part.ln_no, rhs, vartype_rhs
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

    return false;
}

pub fn as_types_i16ptr_i16(part: LinePart) -> bool {
    let lhs = part.get_next().next;
    let lhs_part = part.get_next();
    let rhs = lhs_part.get_next().next;
    let rhs_part = lhs_part.get_next();
    let lhs_res: String;
    let rhs_res: String;

    if !lhs_part.is_varname() {
        println!("ERROR: ln:{} Expected varname, got `{}`", part.ln_no, lhs);
        return true;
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
            println!("ERROR: ln:{} Undeclared variable `{}`.", part.ln_no, lhs);
            return true;
        }
    }
    if !(vartype == "i16:ptr" || vartype == "ptr") {
        println!(
            "WARNING: ln:{} EQUALS: Expected a i16ptr type; got `{}`, which is type `{}`",
            part.ln_no, lhs, vartype
        )
    }

    if !fn_args::is_type_i16(&rhs_part) {
        return true;
    }
    match fn_args::get_i16_value_str(&rhs_part) {
        Some(val_str) => {
            rhs_res = val_str;
        }
        None => {
            println!(
                "ERROR: ln:{} Failed to get i16 value of `{}`",
                part.ln_no, rhs_part.next
            );
            return true;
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

    return false;
}
