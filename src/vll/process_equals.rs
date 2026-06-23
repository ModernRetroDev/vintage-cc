use crate::vll::fn_args;
use crate::vll::get;
use crate::vll::outputs;

use crate::vll::line_part::LinePart;


fn as_types_bool_bool(part: LinePart) -> bool {
    let lhs      = part.get_next().next;
    let lhs_part = part.get_next();
    let rhs      = lhs_part.get_next().next;
    let rhs_part = lhs_part.get_next();
    let lhs_res:  String;
    let rhs_res:  String;

    if !lhs_part.is_varname() {
        println!("ERROR: ln:{} Expected varname, got `{}`",
            part.ln_no, lhs);
        return true;
    }
    lhs_res = get::var_fullname(&lhs);

    //------------------------------------------------------------------------//
    // Extract the variable name                                              //
    //------------------------------------------------------------------------//
    let vartype: String;
    match outputs::get_vartype(&lhs_res) {
        Some(vtype) => { vartype = vtype; },
        None => {
            println!("ERROR: ln:{} Undeclared variable `{}`.",
                part.ln_no, lhs);
            return true;
        },
    }
    if vartype != "bool" {
        println!(
            "WARNING: ln:{} EQUALS: Expected a bool type; got `{}`, which is type `{}`",
            part.ln_no, lhs, vartype)
    }

    if rhs_part.is_varname() {
        rhs_res = get::var_fullname(&rhs);
    } else {
        if rhs == "false" {
            rhs_res = format!("#0");
        } else if rhs == "true" {
            rhs_res = format!("#1");
        } else {
            println!("ERROR: ln:{} Unsupported bool type `{}`; expected true or false.",
                part.ln_no, lhs);
            return true;
        }
    }

    outputs::mainfn_append(&format!("   ; equals__bool_bool {} {}",
        lhs, rhs));
    outputs::mainfn_append(&format!("   lda {}", rhs_res));
    outputs::mainfn_append(&format!("   sta {}", lhs_res));
    outputs::mainfn_append("");

    return false;
}

fn as_types_char_char(part: LinePart) -> bool {
    let lhs      = part.get_next().next;
    let lhs_part = part.get_next();
    let rhs      = lhs_part.get_next().next;
    let rhs_part = lhs_part.get_next();
    let lhs_res:  String;
    let rhs_res:  String;

    if !lhs_part.is_varname() {
        println!("ERROR: ln:{} Expected varname, got `{}`",
            part.ln_no, lhs);
        return true;
    }
    lhs_res = get::var_fullname(&lhs);

    //------------------------------------------------------------------------//
    // Extract the variable name                                              //
    //------------------------------------------------------------------------//
    let vartype: String;
    match outputs::get_vartype(&lhs_res) {
        Some(vtype) => { vartype = vtype; },
        None => {
            println!("ERROR: ln:{} Undeclared variable `{}`.",
                part.ln_no, lhs);
            return true;
        },
    }
    if ! (vartype == "u8" || vartype == "char") {
        println!(
            "WARNING: ln:{} EQUALS: Expected a char type; got `{}`, which is type `{}`",
            part.ln_no, lhs, vartype);
    }

    if !fn_args::is_type_char(&rhs_part) {
        println!(
            "ERROR: ln:{} EQUALS: Expected a char type; got `{}` instead.",
            part.ln_no, rhs);
        return true;
    }
    match fn_args::get_char_value_str(&rhs_part) {
        Some(val_str) => { rhs_res = val_str; },
        None => {
            println!("ERROR: ln:{} Failed to get u8 value of `{}`",
                part.ln_no, rhs_part.next);
            return true;
        },
    };

    outputs::mainfn_append(&format!("   ; equals__char_char {} {}",
        lhs, rhs));
    outputs::mainfn_append(&format!("   lda {}", rhs_res));
    outputs::mainfn_append(&format!("   sta {}", lhs_res));
    outputs::mainfn_append("");

    return false;
}

fn as_types_u8_char(part: LinePart) -> bool {
    let lhs      = part.get_next().next;
    let lhs_part = part.get_next();
    let rhs      = lhs_part.get_next().next;
    let rhs_part = lhs_part.get_next();
    let lhs_res:  String;
    let rhs_res:  String;

    if !lhs_part.is_varname() {
        println!("ERROR: ln:{} Expected varname, got `{}`",
            part.ln_no, lhs);
        return true;
    }
    lhs_res = get::var_fullname(&lhs);

    //------------------------------------------------------------------------//
    // Extract the variable name                                              //
    //------------------------------------------------------------------------//
    let vartype: String;
    match outputs::get_vartype(&lhs_res) {
        Some(vtype) => { vartype = vtype; },
        None => {
            println!("ERROR: ln:{} Undeclared variable `{}`.",
                part.ln_no, lhs);
            return true;
        },
    }
    if ! (vartype == "u8" || vartype == "char") {
        println!(
            "WARNING: ln:{} EQUALS: Expected a u8 type; got `{}`, which is type `{}`",
            part.ln_no, lhs, vartype);
    }

    if !fn_args::is_type_char(&rhs_part) {
        println!(
            "ERROR: ln:{} EQUALS: Expected a char type; got `{}` instead.",
            part.ln_no, rhs);
        return true;
    }
    match fn_args::get_char_value_str(&rhs_part) {
        Some(val_str) => { rhs_res = val_str; },
        None => {
            println!("ERROR: ln:{} Failed to get u8 value of `{}`",
                part.ln_no, rhs_part.next);
            return true;
        },
    };

    outputs::mainfn_append(&format!("   ; equals__u8_char {} {}",
        lhs, rhs));
    outputs::mainfn_append(&format!("   lda {}", rhs_res));
    outputs::mainfn_append(&format!("   sta {}", lhs_res));
    outputs::mainfn_append("");

    return false;
}

fn as_types_i8_i8(part: LinePart) -> bool {
    let lhs      = part.get_next().next;
    let lhs_part = part.get_next();
    let rhs      = lhs_part.get_next().next;
    let rhs_part = lhs_part.get_next();
    let lhs_res:  String;
    let rhs_res:  String;

    if !lhs_part.is_varname() {
        println!("ERROR: ln:{} Expected varname, got `{}`",
            part.ln_no, lhs);
        return true;
    }
    lhs_res = get::var_fullname(&lhs);

    //------------------------------------------------------------------------//
    // Extract the variable name                                              //
    //------------------------------------------------------------------------//
    let vartype: String;
    match outputs::get_vartype(&lhs_res) {
        Some(vtype) => { vartype = vtype; },
        None => {
            println!("ERROR: ln:{} Undeclared variable `{}`.",
                part.ln_no, lhs);
            return true;
        },
    }
    if vartype != "i8" {
        println!(
            "WARNING: ln:{} EQUALS: Expected an i8 type; got `{}`, which is type `{}`",
            part.ln_no, lhs, vartype);
    }

    if !fn_args::is_type_i8(&rhs_part) {
        println!(
            "ERROR: ln:{} EQUALS: Expected an i8 type; got `{}` instead.",
            part.ln_no, rhs);
        return true;
    }
    match fn_args::get_i8_value_str(&rhs_part) {
        Some(val_str) => { rhs_res = val_str; },
        None => {
            println!("ERROR: ln:{} Failed to get i8 value of `{}`",
                part.ln_no, rhs_part.next);
            return true;
        },
    };

    outputs::mainfn_append(&format!("   ; equals__i8_i8 {} {}",
        lhs, rhs));
    outputs::mainfn_append(&format!("   lda {}", rhs_res));
    outputs::mainfn_append(&format!("   sta {}", lhs_res));
    outputs::mainfn_append("");

    return false;
}

fn as_types_i8_i8ptr(part: LinePart) -> bool {
    let lhs      = part.get_next().next;
    let lhs_part = part.get_next();
    let rhs      = lhs_part.get_next().next;
    let lhs_res:  String;
    let rhs_res:  String;

    if !lhs_part.is_varname() {
        println!("ERROR: ln:{} Expected varname, got `{}`",
            part.ln_no, lhs);
        return true;
    }
    lhs_res = get::var_fullname(&lhs);

    //------------------------------------------------------------------------//
    // Extract the variable name                                              //
    //------------------------------------------------------------------------//
    let vartype: String;
    match outputs::get_vartype(&lhs_res) {
        Some(vtype) => { vartype = vtype; },
        None => {
            println!("ERROR: ln:{} Undeclared variable `{}`.",
                part.ln_no, lhs);
            return true;
        },
    }
    if vartype != "i8" {
        println!(
            "WARNING: ln:{} EQUALS: Expected an i8 type; got `{}`, which is type `{}`",
            part.ln_no, lhs, vartype)
    }

    let vartype_rhs: String;
    rhs_res = get::var_fullname(&rhs);
    match outputs::get_vartype(&rhs_res) {
        Some(vtype) => { vartype_rhs = vtype; },
        None => {
            println!("ERROR: ln:{} Undeclared variable `{}`.",
                part.ln_no, lhs);
            return true;
        },
    }
    if ! (vartype_rhs == "i8:ptr" || vartype_rhs == "ptr") {
        println!(
            "WARNING: ln:{} EQUALS: Expected an i8ptr type; got `{}`, which is type `{}`",
            part.ln_no, rhs, vartype_rhs)
    }

    outputs::mainfn_append(&format!("   ; equals__i8_i8ptr {} {}",
        lhs, rhs));
    outputs::mainfn_append(&format!("   lda {rhs_res}"));
    outputs::mainfn_append(&format!("   sta ZP_PTR_1"));
    outputs::mainfn_append(&format!("   lda {rhs_res}+1"));
    outputs::mainfn_append(&format!("   sta ZP_PTR_1+1"));
    outputs::mainfn_append(&format!("   ldy #0"));
    outputs::mainfn_append(&format!("   lda (ZP_PTR_1),y"));
    outputs::mainfn_append(&format!("   sta {}", lhs_res));
    outputs::mainfn_append("");

    return false;
}

fn as_types_i8ptr_i8(part: LinePart) -> bool {
    let lhs      = part.get_next().next;
    let lhs_part = part.get_next();
    let rhs      = lhs_part.get_next().next;
    let rhs_part = lhs_part.get_next();
    let lhs_res:  String;
    let rhs_res:  String;

    if !lhs_part.is_varname() {
        println!("ERROR: ln:{} Expected varname, got `{}`",
            part.ln_no, lhs);
        return true;
    }
    lhs_res = get::var_fullname(&lhs);

    //------------------------------------------------------------------------//
    // Extract the variable name                                              //
    //------------------------------------------------------------------------//
    let vartype: String;
    match outputs::get_vartype(&lhs_res) {
        Some(vtype) => { vartype = vtype; },
        None => {
            println!("ERROR: ln:{} Undeclared variable `{}`.",
                part.ln_no, lhs);
            return true;
        },
    }
    if ! (vartype == "i8:ptr" || vartype == "ptr") {
        println!(
            "WARNING: ln:{} EQUALS: Expected an i8ptr type; got `{}`, which is type `{}`",
            part.ln_no, lhs, vartype)
    }

    if !fn_args::is_type_i8(&rhs_part) {
        println!(
            "ERROR: ln:{} EQUALS: Expected an i8 type; got `{}` instead.",
            part.ln_no, rhs);
        return true;
    }
    match fn_args::get_i8_value_str(&rhs_part) {
        Some(val_str) => { rhs_res = val_str; },
        None => {
            println!("ERROR: ln:{} Failed to get i8 value of `{}`",
                part.ln_no, rhs_part.next);
            return true;
        },
    };

    outputs::mainfn_append(&format!("   ; equals__i8ptr_i8 {} {}",
        lhs, rhs));
    outputs::mainfn_append(&format!("   lda {lhs_res}"));
    outputs::mainfn_append(&format!("   sta ZP_PTR_1"));
    outputs::mainfn_append(&format!("   lda {lhs_res}+1"));
    outputs::mainfn_append(&format!("   sta ZP_PTR_1+1"));
    outputs::mainfn_append(&format!("   ldy #0"));
    outputs::mainfn_append(&format!("   lda {}", rhs_res));
    outputs::mainfn_append(&format!("   sta (ZP_PTR_1),y"));
    outputs::mainfn_append("");

    return false;
}

fn as_types_i8ptr_i16(_part: LinePart) -> bool {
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

fn as_types_i8ptr_i24(_part: LinePart) -> bool {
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

fn as_types_i16_ptr(_part: LinePart) -> bool {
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
    // if vartype != "u16" {
    //     println!(
    //         "WARNING: ln:{} EQUALS: Expected a u16 type; got `{}`, which is type `{}`",
    //         part.ln_no, lhs, vartype)
    // }

    // if !fn_args::is_type_ptr(&rhs_part) {
    //     println!(
    //         "ERROR: ln:{} EQUALS: Expected a ptr type; got `{}` instead.",
    //         part.ln_no, rhs);
    //     return true;
    // }
    // rhs_res = get::var_fullname(&rhs);

    // outputs::mainfn_append(&format!("   ; equals__u16_ptr {} {}",
    //     lhs, rhs));

    // if rhs_res.starts_with("#") {
    //     outputs::mainfn_append(&format!("   lda #<{}", &rhs_res[1..]));
    //     outputs::mainfn_append(&format!("   sta {lhs_res}"));
    //     outputs::mainfn_append(&format!("   lda #>{}", &rhs_res[1..]));
    //     outputs::mainfn_append(&format!("   sta {lhs_res}+1"));
    // } else {
    //     outputs::mainfn_append(&format!("   lda {rhs_res}"));
    //     outputs::mainfn_append(&format!("   sta {lhs_res}"));
    //     outputs::mainfn_append(&format!("   lda {rhs_res}+1"));
    //     outputs::mainfn_append(&format!("   sta {lhs_res}+1"));
    // }

    // outputs::mainfn_append("");

    // return false;
}

fn as_types_i16_i8(part: LinePart, bool_as_i8: bool) -> bool {
    // set a i16 value from a i8 value
    let lhs      = part.get_next().next;
    let lhs_part = part.get_next();
    let rhs      = lhs_part.get_next().next;
    let rhs_part = lhs_part.get_next();
    let lhs_res:  String;
    let rhs_res:  String;

    if !lhs_part.is_varname() {
        println!("ERROR: ln:{} Expected varname, got `{}`",
            part.ln_no, lhs);
        return true;
    }
    lhs_res = get::var_fullname(&lhs);

    // //------------------------------------------------------------------------//
    // Extract the variable name                                              //
    //------------------------------------------------------------------------//
    let vartype: String;
    match outputs::get_vartype(&lhs_res) {
        Some(vtype) => { vartype = vtype; },
        None => {
            println!("ERROR: ln:{} Undeclared variable `{}`.",
                part.ln_no, lhs);
            return true;
        },
    }
    if vartype != "i16" {
        println!(
            "WARNING: ln:{} EQUALS: Expected a i16 type; got `{}`, which is type `{}`",
            part.ln_no, lhs, vartype)
    }

    if bool_as_i8 {
        rhs_res = get::var_fullname(&rhs_part.next).clone();
    } else {
        if !fn_args::is_type_i8(&rhs_part) {
            println!("ERROR: ln:{} Provided value `{}`, is not of i8 type.",
                part.ln_no, rhs_part.next);
            return true;
        }
        match fn_args::get_i8_value_str(&rhs_part) {
            Some(val_str) => { rhs_res = val_str; },
            None => {
                println!("ERROR: ln:{} Failed to get i8 value of `{}`",
                    part.ln_no, rhs_part.next);
                return true;
            },
        };
    }

    if bool_as_i8 {
        outputs::mainfn_append(&format!("   ; equals__i16_bool {} {}",
            lhs, rhs));
    } else {
        outputs::mainfn_append(&format!("   ; equals__i16_i8 {} {}",
            lhs, rhs));
    }

    outputs::mainfn_append(&format!("   lda {rhs_res}"));
    outputs::mainfn_append(&format!("   tax"));
    outputs::mainfn_append(&format!("   and #$80 ; and it against 0b10000000"));
    outputs::mainfn_append(&format!("   cmp #$80"));
    outputs::mainfn_append(&format!("   bne :+"));
    outputs::mainfn_append(&format!("   ; else: negative value"));
    outputs::mainfn_append(&format!("   lda #$FF"));
    outputs::mainfn_append(&format!("   sta {lhs_res}+1"));
    outputs::mainfn_append(&format!("   txa"));
    // outputs::mainfn_append(&format!("   and #$7F ; and it against 0b01111111"));
    // outputs::mainfn_append(&format!("   eor #$FF"));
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

fn as_types_i16_i16(part: LinePart) -> bool {
    let lhs      = part.get_next().next;
    let lhs_part = part.get_next();
    let rhs      = lhs_part.get_next().next;
    let rhs_part = lhs_part.get_next();
    let lhs_res:  String;
    let rhs_res:  String;

    if !lhs_part.is_varname() {
        println!("ERROR: ln:{} Expected varname, got `{}`",
            part.ln_no, lhs);
        return true;
    }
    lhs_res = get::var_fullname(&lhs);

    //------------------------------------------------------------------------//
    // Extract the variable name                                              //
    //------------------------------------------------------------------------//
    let vartype: String;
    match outputs::get_vartype(&lhs_res) {
        Some(vtype) => { vartype = vtype; },
        None => {
            println!("ERROR: ln:{} Undeclared variable `{}`.",
                part.ln_no, lhs);
            return true;
        },
    }
    if vartype != "i16" {
        println!(
            "WARNING: ln:{} EQUALS: Expected a i16 type; got `{}`, which is type `{}`",
            part.ln_no, lhs, vartype)
    }

    if !fn_args::is_type_i16(&rhs_part) {
        println!(
            "ERROR: ln:{} EQUALS: Expected a i16 type; got `{}` instead.",
            part.ln_no, rhs);
        return true;
    }
    match fn_args::get_i16_value_str(&rhs_part) {
        Some(val_str) => { rhs_res = val_str; },
        None => {
            println!("ERROR: ln:{} Failed to get i16 value of `{}`",
                part.ln_no, rhs_part.next);
            return true;
        },
    };

    outputs::mainfn_append(&format!("   ; equals__i16_i16 {} {}",
        lhs, rhs));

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

fn as_types_i16_i16ptr(part: LinePart) -> bool {
    let lhs      = part.get_next().next;
    let lhs_part = part.get_next();
    let rhs      = lhs_part.get_next().next;
    let lhs_res:  String;
    let rhs_res:  String;

    if !lhs_part.is_varname() {
        println!("ERROR: ln:{} Expected varname, got `{}`",
            part.ln_no, lhs);
        return true;
    }
    lhs_res = get::var_fullname(&lhs);

    //------------------------------------------------------------------------//
    // Extract the variable name                                              //
    //------------------------------------------------------------------------//
    let vartype: String;
    match outputs::get_vartype(&lhs_res) {
        Some(vtype) => { vartype = vtype; },
        None => {
            println!("ERROR: ln:{} Undeclared variable `{}`.",
                part.ln_no, lhs);
            return true;
        },
    }
    if vartype != "i16" {
        println!(
            "WARNING: ln:{} EQUALS: Expected a i16 type; got `{}`, which is type `{}`",
            part.ln_no, lhs, vartype)
    }

    let vartype_rhs: String;
    rhs_res = get::var_fullname(&rhs);
    match outputs::get_vartype(&rhs_res) {
        Some(vtype) => { vartype_rhs = vtype; },
        None => {
            println!("ERROR: ln:{} Undeclared variable `{}`.",
                part.ln_no, lhs);
            return true;
        },
    }
    if ! (vartype_rhs == "i16:ptr" || vartype_rhs == "ptr") {
        println!(
            "WARNING: ln:{} EQUALS: Expected a i16ptr type; got `{}`, which is type `{}`",
            part.ln_no, rhs, vartype_rhs)
    }

    outputs::mainfn_append(&format!("   ; equals__i16_i16ptr {} {}",
        lhs, rhs));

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

fn as_types_i16ptr_i16(part: LinePart) -> bool {
    let lhs      = part.get_next().next;
    let lhs_part = part.get_next();
    let rhs      = lhs_part.get_next().next;
    let rhs_part = lhs_part.get_next();
    let lhs_res:  String;
    let rhs_res:  String;

    if !lhs_part.is_varname() {
        println!("ERROR: ln:{} Expected varname, got `{}`",
            part.ln_no, lhs);
        return true;
    }
    lhs_res = get::var_fullname(&lhs);

    //------------------------------------------------------------------------//
    // Extract the variable name                                              //
    //------------------------------------------------------------------------//
    let vartype: String;
    match outputs::get_vartype(&lhs_res) {
        Some(vtype) => { vartype = vtype; },
        None => {
            println!("ERROR: ln:{} Undeclared variable `{}`.",
                part.ln_no, lhs);
            return true;
        },
    }
    if ! (vartype == "i16:ptr" || vartype == "ptr") {
        println!(
            "WARNING: ln:{} EQUALS: Expected a i16ptr type; got `{}`, which is type `{}`",
            part.ln_no, lhs, vartype)
    }

    if !fn_args::is_type_i16(&rhs_part) {
        return true;
    }
    match fn_args::get_i16_value_str(&rhs_part) {
        Some(val_str) => { rhs_res = val_str; },
        None => {
            println!("ERROR: ln:{} Failed to get i16 value of `{}`",
                part.ln_no, rhs_part.next);
            return true;
        },
    };

    outputs::mainfn_append(&format!("   ; equals__i16ptr_i16 {} {}",
        lhs, rhs));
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

fn as_types_i24_i8(_part: LinePart, _bool_as_i8: bool) -> bool {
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
    // if vartype != "u24" {
    //     println!(
    //         "WARNING: ln:{} EQUALS: Expected a u24 type; got `{}`, which is type `{}`",
    //         part.ln_no, lhs, vartype)
    // }

    // if bool_as_u8 {
    //     rhs_res = get::var_fullname(&rhs_part.next).clone();
    // } else {
    //     if !fn_args::is_type_u8(&rhs_part) {
    //         println!(
    //             "ERROR: ln:{} EQUALS: Expected a u8 type; got `{}` instead.",
    //             part.ln_no, rhs);
    //         return true;
    //     }
    //     match fn_args::get_u8_value_str(&rhs_part) {
    //         Some(val_str) => { rhs_res = val_str; },
    //         None => {
    //             println!("ERROR: ln:{} Failed to get u8 value of `{}`",
    //                 part.ln_no, rhs_part.next);
    //             return true;
    //         },
    //     };
    // }

    // if bool_as_u8 {
    //     outputs::mainfn_append(&format!("   ; equals__u24_bool {} {}",
    //         lhs, rhs));
    // } else {
    //     outputs::mainfn_append(&format!("   ; equals__u24_u8 {} {}",
    //         lhs, rhs));
    // }

    // if rhs_res.starts_with("#") {
    //     let rhs_val = &rhs_res[1..].parse::<i64>().unwrap();
    //     let rhs_hexstr: String = format!("{:02X}", rhs_val);
    //     //
    //     outputs::mainfn_append(&format!("   lda #${rhs_hexstr}"));
    //     outputs::mainfn_append(&format!("   sta {lhs_res}"));
    //     outputs::mainfn_append(         "   lda #0");
    //     outputs::mainfn_append(&format!("   sta {lhs_res}+1"));
    //     outputs::mainfn_append(&format!("   sta {lhs_res}+2"));
    // } else {
    //     outputs::mainfn_append(&format!("   lda {rhs_res}"));
    //     outputs::mainfn_append(&format!("   sta {lhs_res}"));
    //     outputs::mainfn_append(         "   lda #0");
    //     outputs::mainfn_append(&format!("   sta {lhs_res}+1"));
    //     outputs::mainfn_append(&format!("   sta {lhs_res}+2"));
    // }
    // outputs::mainfn_append("");

    // return false;
}

fn as_types_i24_i16(_part: LinePart) -> bool {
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
    // if vartype != "u24" {
    //     println!(
    //         "WARNING: ln:{} EQUALS: Expected a u24 type; got `{}`, which is type `{}`",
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

    // outputs::mainfn_append(
    //     &format!("   ; equals__u24_u16 {} {}", lhs, rhs));

    // if rhs_res.starts_with("#") {
    //     let rhs_val = &rhs_res[1..].parse::<i64>().unwrap();
    //     let rhs_hexstr: String = format!("{:04X}", rhs_val);
    //     // b0 is the low byte
    //     let rhs_hex_b0 = &rhs_hexstr[2..4];
    //     // b1 is the high byte
    //     let rhs_hex_b1 = &rhs_hexstr[0..2];

    //     outputs::mainfn_append(&format!("   lda #${rhs_hex_b0}"));
    //     outputs::mainfn_append(&format!("   sta {lhs_res}"));
    //     outputs::mainfn_append(&format!("   lda #${rhs_hex_b1}"));
    //     outputs::mainfn_append(&format!("   sta {lhs_res}+1"));
    //     outputs::mainfn_append(         "   lda #0");
    //     outputs::mainfn_append(&format!("   sta {lhs_res}+2"));
    // } else {
    //     outputs::mainfn_append(&format!("   lda {rhs_res}"));
    //     outputs::mainfn_append(&format!("   sta {lhs_res}"));
    //     outputs::mainfn_append(&format!("   lda {rhs_res}+1"));
    //     outputs::mainfn_append(&format!("   sta {lhs_res}+1"));
    //     outputs::mainfn_append(         "   lda #0");
    //     outputs::mainfn_append(&format!("   sta {lhs_res}+2"));
    // }
    // outputs::mainfn_append("");

    // return false;
}

fn as_types_i24_i24(part: LinePart) -> bool {
    let lhs      = part.get_next().next;
    let lhs_part = part.get_next();
    let rhs      = lhs_part.get_next().next;
    let rhs_part = lhs_part.get_next();
    let lhs_res:  String;
    let rhs_res:  String;

    if !lhs_part.is_varname() {
        println!("ERROR: ln:{} Expected varname, got `{}`",
            part.ln_no, lhs);
        return true;
    }
    lhs_res = get::var_fullname(&lhs);

    //------------------------------------------------------------------------//
    // Extract the variable name                                              //
    //------------------------------------------------------------------------//
    let vartype: String;
    match outputs::get_vartype(&lhs_res) {
        Some(vtype) => { vartype = vtype; },
        None => {
            println!("ERROR: ln:{} Undeclared variable `{}`.",
                part.ln_no, lhs);
            return true;
        },
    }
    if vartype != "i24" {
        println!(
            "WARNING: ln:{} EQUALS: Expected a i24 type; got `{}`, which is type `{}`",
            part.ln_no, lhs, vartype)
    }

    if !fn_args::is_type_i24(&rhs_part) {
        println!(
            "ERROR: ln:{} EQUALS: Expected a i24 type; got `{}` instead.",
            part.ln_no, rhs);
        return true;
    }
    match fn_args::get_i24_value_str(&rhs_part) {
        Some(val_str) => { rhs_res = val_str; },
        None => {
            println!("ERROR: ln:{} Failed to get i24 value of `{}`",
                part.ln_no, rhs_part.next);
            return true;
        },
    };

    outputs::mainfn_append(&format!("   ; equals__i24_i24 {} {}",
        lhs, rhs));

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

    return false;
}

fn as_types_i24_i8ptr(_part: LinePart) -> bool {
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

fn as_types_i24_i16ptr(_part: LinePart) -> bool {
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

fn as_types_i24_i24ptr(_part: LinePart) -> bool {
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

fn as_types_i24ptr_i24(_part: LinePart) -> bool {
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





fn as_types_u8_u8(part: LinePart) -> bool {
    let lhs      = part.get_next().next;
    let lhs_part = part.get_next();
    let rhs      = lhs_part.get_next().next;
    let rhs_part = lhs_part.get_next();
    let lhs_res:  String;
    let rhs_res:  String;

    if !lhs_part.is_varname() {
        println!("ERROR: ln:{} Expected varname, got `{}`",
            part.ln_no, lhs);
        return true;
    }
    lhs_res = get::var_fullname(&lhs);

    //------------------------------------------------------------------------//
    // Extract the variable name                                              //
    //------------------------------------------------------------------------//
    let vartype: String;
    match outputs::get_vartype(&lhs_res) {
        Some(vtype) => { vartype = vtype; },
        None => {
            println!("ERROR: ln:{} Undeclared variable `{}`.",
                part.ln_no, lhs);
            return true;
        },
    }
    if ! (vartype == "u8" || vartype == "char") {
        println!(
            "WARNING: ln:{} EQUALS: Expected a u8 type; got `{}`, which is type `{}`",
            part.ln_no, lhs, vartype);
    }

    if !fn_args::is_type_u8(&rhs_part) {
        println!(
            "ERROR: ln:{} EQUALS: Expected a u8 type; got `{}` instead.",
            part.ln_no, rhs);
        return true;
    }
    match fn_args::get_u8_value_str(&rhs_part) {
        Some(val_str) => { rhs_res = val_str; },
        None => {
            println!("ERROR: ln:{} Failed to get u8 value of `{}`",
                part.ln_no, rhs_part.next);
            return true;
        },
    };

    outputs::mainfn_append(&format!("   ; equals__u8_u8 {} {}",
        lhs, rhs));
    outputs::mainfn_append(&format!("   lda {}", rhs_res));
    outputs::mainfn_append(&format!("   sta {}", lhs_res));
    outputs::mainfn_append("");

    return false;
}

fn as_types_u8_u8ptr(part: LinePart) -> bool {
    let lhs      = part.get_next().next;
    let lhs_part = part.get_next();
    let rhs      = lhs_part.get_next().next;
    let lhs_res:  String;
    let rhs_res:  String;

    if !lhs_part.is_varname() {
        println!("ERROR: ln:{} Expected varname, got `{}`",
            part.ln_no, lhs);
        return true;
    }
    lhs_res = get::var_fullname(&lhs);

    //------------------------------------------------------------------------//
    // Extract the variable name                                              //
    //------------------------------------------------------------------------//
    let vartype: String;
    match outputs::get_vartype(&lhs_res) {
        Some(vtype) => { vartype = vtype; },
        None => {
            println!("ERROR: ln:{} Undeclared variable `{}`.",
                part.ln_no, lhs);
            return true;
        },
    }
    if ! (vartype == "u8" || vartype == "char") {
        println!(
            "WARNING: ln:{} EQUALS: Expected a u8 type; got `{}`, which is type `{}`",
            part.ln_no, lhs, vartype)
    }

    let vartype_rhs: String;
    rhs_res = get::var_fullname(&rhs);
    match outputs::get_vartype(&rhs_res) {
        Some(vtype) => { vartype_rhs = vtype; },
        None => {
            println!("ERROR: ln:{} Undeclared variable `{}`.",
                part.ln_no, lhs);
            return true;
        },
    }
    if ! (vartype_rhs == "u8:ptr" || vartype_rhs == "char:ptr" || vartype_rhs == "ptr") {
        println!(
            "WARNING: ln:{} EQUALS: Expected a u8ptr type; got `{}`, which is type `{}`",
            part.ln_no, rhs, vartype_rhs)
    }

    outputs::mainfn_append(&format!("   ; equals__u8_u8ptr {} {}",
        lhs, rhs));
    outputs::mainfn_append(&format!("   lda {rhs_res}"));
    outputs::mainfn_append(&format!("   sta ZP_PTR_1"));
    outputs::mainfn_append(&format!("   lda {rhs_res}+1"));
    outputs::mainfn_append(&format!("   sta ZP_PTR_1+1"));
    outputs::mainfn_append(&format!("   ldy #0"));
    outputs::mainfn_append(&format!("   lda (ZP_PTR_1),y"));
    outputs::mainfn_append(&format!("   sta {}", lhs_res));
    outputs::mainfn_append("");

    return false;
}

fn as_types_u8ptr_u8(part: LinePart) -> bool {
    let lhs      = part.get_next().next;
    let lhs_part = part.get_next();
    let rhs      = lhs_part.get_next().next;
    let rhs_part = lhs_part.get_next();
    let lhs_res:  String;
    let rhs_res:  String;

    if !lhs_part.is_varname() {
        println!("ERROR: ln:{} Expected varname, got `{}`",
            part.ln_no, lhs);
        return true;
    }
    lhs_res = get::var_fullname(&lhs);

    //------------------------------------------------------------------------//
    // Extract the variable name                                              //
    //------------------------------------------------------------------------//
    let vartype: String;
    match outputs::get_vartype(&lhs_res) {
        Some(vtype) => { vartype = vtype; },
        None => {
            println!("ERROR: ln:{} Undeclared variable `{}`.",
                part.ln_no, lhs);
            return true;
        },
    }
    if ! (vartype == "u8:ptr" || vartype == "char:ptr" || vartype == "ptr") {
        println!(
            "WARNING: ln:{} EQUALS: Expected a u8ptr type; got `{}`, which is type `{}`",
            part.ln_no, lhs, vartype)
    }

    if !fn_args::is_type_u8(&rhs_part) {
        println!(
            "ERROR: ln:{} EQUALS: Expected a u8 type; got `{}` instead.",
            part.ln_no, rhs);
        return true;
    }
    match fn_args::get_u8_value_str(&rhs_part) {
        Some(val_str) => { rhs_res = val_str; },
        None => {
            println!("ERROR: ln:{} Failed to get u8 value of `{}`",
                part.ln_no, rhs_part.next);
            return true;
        },
    };

    outputs::mainfn_append(&format!("   ; equals__u8ptr_u8 {} {}",
        lhs, rhs));
    outputs::mainfn_append(&format!("   lda {lhs_res}"));
    outputs::mainfn_append(&format!("   sta ZP_PTR_1"));
    outputs::mainfn_append(&format!("   lda {lhs_res}+1"));
    outputs::mainfn_append(&format!("   sta ZP_PTR_1+1"));
    outputs::mainfn_append(&format!("   ldy #0"));
    outputs::mainfn_append(&format!("   lda {}", rhs_res));
    outputs::mainfn_append(&format!("   sta (ZP_PTR_1),y"));
    outputs::mainfn_append("");

    return false;
}

fn as_types_u8ptr_u16(part: LinePart) -> bool {
    let lhs      = part.get_next().next;
    let lhs_part = part.get_next();
    let rhs      = lhs_part.get_next().next;
    let rhs_part = lhs_part.get_next();
    let lhs_res:  String;
    let rhs_res:  String;

    if !lhs_part.is_varname() {
        println!("ERROR: ln:{} Expected varname, got `{}`",
            part.ln_no, lhs);
        return true;
    }
    lhs_res = get::var_fullname(&lhs);

    //------------------------------------------------------------------------//
    // Extract the variable name                                              //
    //------------------------------------------------------------------------//
    let vartype: String;
    match outputs::get_vartype(&lhs_res) {
        Some(vtype) => { vartype = vtype; },
        None => {
            println!("ERROR: ln:{} Undeclared variable `{}`.",
                part.ln_no, lhs);
            return true;
        },
    }
    if vartype != "u8:ptr" {
        println!(
            "WARNING: ln:{} EQUALS: Expected a u8ptr type; got `{}`, which is type `{}`",
            part.ln_no, lhs, vartype)
    }

    if !fn_args::is_type_u16(&rhs_part) {
        println!(
            "ERROR: ln:{} EQUALS: Expected a u16 type; got `{}` instead.",
            part.ln_no, rhs);
        return true;
    }
    match fn_args::get_u16_value_str(&rhs_part) {
        Some(val_str) => { rhs_res = val_str; },
        None => {
            println!("ERROR: ln:{} Failed to get u16 value of `{}`",
                part.ln_no, rhs_part.next);
            return true;
        },
    };

    outputs::mainfn_append(&format!("   ; equals__u8ptr_u16 {} {}",
        lhs, rhs));
    outputs::mainfn_append(&format!("   lda {lhs_res}"));
    outputs::mainfn_append(&format!("   sta ZP_PTR_1"));
    outputs::mainfn_append(&format!("   lda {lhs_res}+1"));
    outputs::mainfn_append(&format!("   sta ZP_PTR_1+1"));
    outputs::mainfn_append(&format!("   ldy #0"));
    outputs::mainfn_append(&format!("   lda {}", rhs_res));
    outputs::mainfn_append(&format!("   sta (ZP_PTR_1),y"));
    outputs::mainfn_append("");

    return false;
}

fn as_types_u8ptr_u24(part: LinePart) -> bool {
    let lhs      = part.get_next().next;
    let lhs_part = part.get_next();
    let rhs      = lhs_part.get_next().next;
    let rhs_part = lhs_part.get_next();
    let lhs_res:  String;
    let rhs_res:  String;

    if !lhs_part.is_varname() {
        println!("ERROR: ln:{} Expected varname, got `{}`",
            part.ln_no, lhs);
        return true;
    }
    lhs_res = get::var_fullname(&lhs);

    //------------------------------------------------------------------------//
    // Extract the variable name                                              //
    //------------------------------------------------------------------------//
    let vartype: String;
    match outputs::get_vartype(&lhs_res) {
        Some(vtype) => { vartype = vtype; },
        None => {
            println!("ERROR: ln:{} Undeclared variable `{}`.",
                part.ln_no, lhs);
            return true;
        },
    }
    if vartype != "u8:ptr" {
        println!(
            "WARNING: ln:{} EQUALS: Expected a u8ptr type; got `{}`, which is type `{}`",
            part.ln_no, lhs, vartype)
    }

    if !fn_args::is_type_u24(&rhs_part) {
        println!(
            "ERROR: ln:{} EQUALS: Expected a u24 type; got `{}` instead.",
            part.ln_no, rhs);
        return true;
    }
    match fn_args::get_u24_value_str(&rhs_part) {
        Some(val_str) => { rhs_res = val_str; },
        None => {
            println!("ERROR: ln:{} Failed to get u24 value of `{}`",
                part.ln_no, rhs_part.next);
            return true;
        },
    };

    outputs::mainfn_append(&format!("   ; equals__u8ptr_u24 {} {}",
        lhs, rhs));
    outputs::mainfn_append(&format!("   lda {lhs_res}"));
    outputs::mainfn_append(&format!("   sta ZP_PTR_1"));
    outputs::mainfn_append(&format!("   lda {lhs_res}+1"));
    outputs::mainfn_append(&format!("   sta ZP_PTR_1+1"));
    outputs::mainfn_append(&format!("   ldy #0"));
    outputs::mainfn_append(&format!("   lda {}", rhs_res));
    outputs::mainfn_append(&format!("   sta (ZP_PTR_1),y"));
    outputs::mainfn_append("");

    return false;
}

fn as_types_ptr_u16(part: LinePart) -> bool {
    let lhs      = part.get_next().next;
    let lhs_part = part.get_next();
    let rhs      = lhs_part.get_next().next;
    let rhs_part = lhs_part.get_next();
    let lhs_res:  String;
    let rhs_res:  String;

    if !lhs_part.is_varname() {
        println!("ERROR: ln:{} Expected varname, got `{}`",
            part.ln_no, lhs);
        return true;
    }
    lhs_res = get::var_fullname(&lhs);

    //------------------------------------------------------------------------//
    // Extract the variable name                                              //
    //------------------------------------------------------------------------//
    let vartype: String;
    match outputs::get_vartype(&lhs_res) {
        Some(vtype) => { vartype = vtype; },
        None => {
            println!("ERROR: ln:{} Undeclared variable `{}`.",
                part.ln_no, lhs);
            return true;
        },
    }

    if !vartype.ends_with(":ptr") {
        println!(
            "WARNING: ln:{} EQUALS: Expected a ptr type; got `{}`, which is type `{}`",
            part.ln_no, lhs, vartype)
    }

    if !fn_args::is_type_u16(&rhs_part) {
        println!(
            "ERROR: ln:{} EQUALS: Expected a ptr value; got `{}` instead.",
            part.ln_no, rhs_part.next);
        return true;
    }
    match fn_args::get_u16_value_str(&rhs_part) {
        Some(val_str) => { rhs_res = val_str; },
        None => {
            println!("ERROR: ln:{} Failed to get u16 value of `{}`",
                part.ln_no, rhs_part.next);
            return true;
        },
    };

    outputs::mainfn_append(&format!("   ; equals__ptr_u16 {} {}",
        lhs, rhs));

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

fn as_types_u16_ptr(part: LinePart) -> bool {
    let lhs      = part.get_next().next;
    let lhs_part = part.get_next();
    let rhs      = lhs_part.get_next().next;
    let rhs_part = lhs_part.get_next();
    let lhs_res:  String;
    let rhs_res:  String;

    if !lhs_part.is_varname() {
        println!("ERROR: ln:{} Expected varname, got `{}`",
            part.ln_no, lhs);
        return true;
    }
    lhs_res = get::var_fullname(&lhs);

    //------------------------------------------------------------------------//
    // Extract the variable name                                              //
    //------------------------------------------------------------------------//
    let vartype: String;
    match outputs::get_vartype(&lhs_res) {
        Some(vtype) => { vartype = vtype; },
        None => {
            println!("ERROR: ln:{} Undeclared variable `{}`.",
                part.ln_no, lhs);
            return true;
        },
    }
    if vartype != "u16" {
        println!(
            "WARNING: ln:{} EQUALS: Expected a u16 type; got `{}`, which is type `{}`",
            part.ln_no, lhs, vartype)
    }

    if !fn_args::is_type_ptr(&rhs_part) {
        println!(
            "ERROR: ln:{} EQUALS: Expected a ptr type; got `{}` instead.",
            part.ln_no, rhs);
        return true;
    }
    rhs_res = get::var_fullname(&rhs);

    outputs::mainfn_append(&format!("   ; equals__u16_ptr {} {}",
        lhs, rhs));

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

fn as_types_u16_char(part: LinePart) -> bool {
    // set a u16 value from a char value
    let lhs      = part.get_next().next;
    let lhs_part = part.get_next();
    let rhs      = lhs_part.get_next().next;
    let rhs_part = lhs_part.get_next();
    let lhs_res:  String;
    let rhs_res:  String;

    if !lhs_part.is_varname() {
        println!("ERROR: ln:{} Expected varname, got `{}`",
            part.ln_no, lhs);
        return true;
    }
    lhs_res = get::var_fullname(&lhs);

    //------------------------------------------------------------------------//
    // Extract the variable name                                              //
    //------------------------------------------------------------------------//
    let vartype: String;
    match outputs::get_vartype(&lhs_res) {
        Some(vtype) => { vartype = vtype; },
        None => {
            println!("ERROR: ln:{} Undeclared variable `{}`.",
                part.ln_no, lhs);
            return true;
        },
    }
    if vartype != "u16" {
        println!(
            "WARNING: ln:{} EQUALS: Expected a u16 type; got `{}`, which is type `{}`",
            part.ln_no, lhs, vartype)
    }

    if !fn_args::is_type_char(&rhs_part) {
        println!(
            "ERROR: ln:{} EQUALS: Expected a char type; got `{}` instead.",
            part.ln_no, rhs);
        return true;
    }
    match fn_args::get_char_value_str(&rhs_part) {
        Some(val_str) => { rhs_res = val_str; },
        None => {
            println!("ERROR: ln:{} Failed to get u8 value of `{}`",
                part.ln_no, rhs_part.next);
            return true;
        },
    };

    outputs::mainfn_append(&format!("   ; equals__u16_char {} {}",
        lhs, rhs));

    outputs::mainfn_append(&format!("   lda {rhs_res}"));
    outputs::mainfn_append(&format!("   sta {lhs_res}"));
    outputs::mainfn_append(&format!("   lda #0"));
    outputs::mainfn_append(&format!("   sta {lhs_res}+1"));

    outputs::mainfn_append("");

    return false;
}

fn as_types_u16_u8(part: LinePart, bool_as_u8: bool) -> bool {
    // set a u16 value from a u8 value
    let lhs      = part.get_next().next;
    let lhs_part = part.get_next();
    let rhs      = lhs_part.get_next().next;
    let rhs_part = lhs_part.get_next();
    let lhs_res:  String;
    let rhs_res:  String;

    if !lhs_part.is_varname() {
        println!("ERROR: ln:{} Expected varname, got `{}`",
            part.ln_no, lhs);
        return true;
    }
    lhs_res = get::var_fullname(&lhs);

    //------------------------------------------------------------------------//
    // Extract the variable name                                              //
    //------------------------------------------------------------------------//
    let vartype: String;
    match outputs::get_vartype(&lhs_res) {
        Some(vtype) => { vartype = vtype; },
        None => {
            println!("ERROR: ln:{} Undeclared variable `{}`.",
                part.ln_no, lhs);
            return true;
        },
    }
    if vartype != "u16" {
        println!(
            "WARNING: ln:{} EQUALS: Expected a u16 type; got `{}`, which is type `{}`",
            part.ln_no, lhs, vartype)
    }

    if bool_as_u8 {
        rhs_res = get::var_fullname(&rhs_part.next).clone();
    } else {
        if !fn_args::is_type_u8(&rhs_part) {
            println!("ERROR: ln:{} Provided value `{}`, is not of u8 type.",
                part.ln_no, rhs_part.next);
            return true;
        }
        match fn_args::get_u8_value_str(&rhs_part) {
            Some(val_str) => { rhs_res = val_str; },
            None => {
                println!("ERROR: ln:{} Failed to get u8 value of `{}`",
                    part.ln_no, rhs_part.next);
                return true;
            },
        };
    }

    if bool_as_u8 {
        outputs::mainfn_append(&format!("   ; equals__u16_bool {} {}",
            lhs, rhs));
    } else {
        outputs::mainfn_append(&format!("   ; equals__u16_u8 {} {}",
            lhs, rhs));
    }

    outputs::mainfn_append(&format!("   lda {rhs_res}"));
    outputs::mainfn_append(&format!("   sta {lhs_res}"));
    outputs::mainfn_append(&format!("   lda #0"));
    outputs::mainfn_append(&format!("   sta {lhs_res}+1"));

    outputs::mainfn_append("");

    return false;
}

fn as_types_u16_u16(part: LinePart) -> bool {
    let lhs      = part.get_next().next;
    let lhs_part = part.get_next();
    let rhs      = lhs_part.get_next().next;
    let rhs_part = lhs_part.get_next();
    let lhs_res:  String;
    let rhs_res:  String;

    if !lhs_part.is_varname() {
        println!("ERROR: ln:{} Expected varname, got `{}`",
            part.ln_no, lhs);
        return true;
    }
    lhs_res = get::var_fullname(&lhs);

    //------------------------------------------------------------------------//
    // Extract the variable name                                              //
    //------------------------------------------------------------------------//
    let vartype: String;
    match outputs::get_vartype(&lhs_res) {
        Some(vtype) => { vartype = vtype; },
        None => {
            println!("ERROR: ln:{} Undeclared variable `{}`.",
                part.ln_no, lhs);
            return true;
        },
    }
    if vartype != "u16" {
        println!(
            "WARNING: ln:{} EQUALS: Expected a u16 type; got `{}`, which is type `{}`",
            part.ln_no, lhs, vartype)
    }

    if !fn_args::is_type_u16(&rhs_part) {
        println!(
            "ERROR: ln:{} EQUALS: Expected a u16 type; got `{}` instead.",
            part.ln_no, rhs);
        return true;
    }
    match fn_args::get_u16_value_str(&rhs_part) {
        Some(val_str) => { rhs_res = val_str; },
        None => {
            println!("ERROR: ln:{} Failed to get u16 value of `{}`",
                part.ln_no, rhs_part.next);
            return true;
        },
    };

    outputs::mainfn_append(&format!("   ; equals__u16_u16 {} {}",
        lhs, rhs));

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

fn as_types_u16_u16ptr(part: LinePart) -> bool {
    let lhs      = part.get_next().next;
    let lhs_part = part.get_next();
    let rhs      = lhs_part.get_next().next;
    let lhs_res:  String;
    let rhs_res:  String;

    if !lhs_part.is_varname() {
        println!("ERROR: ln:{} Expected varname, got `{}`",
            part.ln_no, lhs);
        return true;
    }
    lhs_res = get::var_fullname(&lhs);

    //------------------------------------------------------------------------//
    // Extract the variable name                                              //
    //------------------------------------------------------------------------//
    let vartype: String;
    match outputs::get_vartype(&lhs_res) {
        Some(vtype) => { vartype = vtype; },
        None => {
            println!("ERROR: ln:{} Undeclared variable `{}`.",
                part.ln_no, lhs);
            return true;
        },
    }
    if vartype != "u16" {
        println!(
            "WARNING: ln:{} EQUALS: Expected a u16 type; got `{}`, which is type `{}`",
            part.ln_no, lhs, vartype)
    }

    let vartype_rhs: String;
    rhs_res = get::var_fullname(&rhs);
    match outputs::get_vartype(&rhs_res) {
        Some(vtype) => { vartype_rhs = vtype; },
        None => {
            println!("ERROR: ln:{} Undeclared variable `{}`.",
                part.ln_no, lhs);
            return true;
        },
    }
    if ! (vartype_rhs == "u16:ptr" || vartype_rhs == "ptr") {
        println!(
            "WARNING: ln:{} EQUALS: Expected a u16ptr type; got `{}`, which is type `{}`",
            part.ln_no, rhs, vartype_rhs)
    }

    outputs::mainfn_append(&format!("   ; equals__u16_u16ptr {} {}",
        lhs, rhs));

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

fn as_types_u16ptr_u16(part: LinePart) -> bool {
    let lhs      = part.get_next().next;
    let lhs_part = part.get_next();
    let rhs      = lhs_part.get_next().next;
    let rhs_part = lhs_part.get_next();
    let lhs_res:  String;
    let rhs_res:  String;

    if !lhs_part.is_varname() {
        println!("ERROR: ln:{} Expected varname, got `{}`",
            part.ln_no, lhs);
        return true;
    }
    lhs_res = get::var_fullname(&lhs);

    //------------------------------------------------------------------------//
    // Extract the variable name                                              //
    //------------------------------------------------------------------------//
    let vartype: String;
    match outputs::get_vartype(&lhs_res) {
        Some(vtype) => { vartype = vtype; },
        None => {
            println!("ERROR: ln:{} Undeclared variable `{}`.",
                part.ln_no, lhs);
            return true;
        },
    }
    if ! (vartype == "u16:ptr" || vartype == "ptr") {
        println!(
            "WARNING: ln:{} EQUALS: Expected a u16ptr type; got `{}`, which is type `{}`",
            part.ln_no, lhs, vartype)
    }

    if !fn_args::is_type_u16(&rhs_part) {
        return true;
    }
    match fn_args::get_u16_value_str(&rhs_part) {
        Some(val_str) => { rhs_res = val_str; },
        None => {
            println!("ERROR: ln:{} Failed to get u16 value of `{}`",
                part.ln_no, rhs_part.next);
            return true;
        },
    };

    outputs::mainfn_append(&format!("   ; equals__u16ptr_u16 {} {}",
        lhs, rhs));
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

fn as_types_u24_char(part: LinePart) -> bool {
    let lhs      = part.get_next().next;
    let lhs_part = part.get_next();
    let rhs      = lhs_part.get_next().next;
    let rhs_part = lhs_part.get_next();
    let lhs_res:  String;
    let rhs_res:  String;

    if !lhs_part.is_varname() {
        println!("ERROR: ln:{} Expected varname, got `{}`",
            part.ln_no, lhs);
        return true;
    }
    lhs_res = get::var_fullname(&lhs);

    //------------------------------------------------------------------------//
    // Extract the variable name                                              //
    //------------------------------------------------------------------------//
    let vartype: String;
    match outputs::get_vartype(&lhs_res) {
        Some(vtype) => { vartype = vtype; },
        None => {
            println!("ERROR: ln:{} Undeclared variable `{}`.",
                part.ln_no, lhs);
            return true;
        },
    }
    if vartype != "u24" {
        println!(
            "WARNING: ln:{} EQUALS: Expected a u24 type; got `{}`, which is type `{}`",
            part.ln_no, lhs, vartype)
    }

    if !fn_args::is_type_char(&rhs_part) {
        println!(
            "ERROR: ln:{} EQUALS: Expected a char type; got `{}` instead.",
            part.ln_no, rhs);
        return true;
    }
    match fn_args::get_char_value_str(&rhs_part) {
        Some(val_str) => { rhs_res = val_str; },
        None => {
            println!("ERROR: ln:{} Failed to get u8 value of `{}`",
                part.ln_no, rhs_part.next);
            return true;
        },
    };

    outputs::mainfn_append(&format!("   ; equals__u24_char {} {}",
        lhs, rhs));

    if rhs_res.starts_with("#") {
        let rhs_val = &rhs_res[1..].parse::<i64>().unwrap();
        let rhs_hexstr: String = format!("{:02X}", rhs_val);
        //
        outputs::mainfn_append(&format!("   lda #${rhs_hexstr}"));
        outputs::mainfn_append(&format!("   sta {lhs_res}"));
        outputs::mainfn_append(         "   lda #0");
        outputs::mainfn_append(&format!("   sta {lhs_res}+1"));
        outputs::mainfn_append(&format!("   sta {lhs_res}+2"));
    } else {
        outputs::mainfn_append(&format!("   lda {rhs_res}"));
        outputs::mainfn_append(&format!("   sta {lhs_res}"));
        outputs::mainfn_append(         "   lda #0");
        outputs::mainfn_append(&format!("   sta {lhs_res}+1"));
        outputs::mainfn_append(&format!("   sta {lhs_res}+2"));
    }
    outputs::mainfn_append("");

    return false;
}

fn as_types_u24_u8(part: LinePart, bool_as_u8: bool) -> bool {
    let lhs      = part.get_next().next;
    let lhs_part = part.get_next();
    let rhs      = lhs_part.get_next().next;
    let rhs_part = lhs_part.get_next();
    let lhs_res:  String;
    let rhs_res:  String;

    if !lhs_part.is_varname() {
        println!("ERROR: ln:{} Expected varname, got `{}`",
            part.ln_no, lhs);
        return true;
    }
    lhs_res = get::var_fullname(&lhs);

    //------------------------------------------------------------------------//
    // Extract the variable name                                              //
    //------------------------------------------------------------------------//
    let vartype: String;
    match outputs::get_vartype(&lhs_res) {
        Some(vtype) => { vartype = vtype; },
        None => {
            println!("ERROR: ln:{} Undeclared variable `{}`.",
                part.ln_no, lhs);
            return true;
        },
    }
    if vartype != "u24" {
        println!(
            "WARNING: ln:{} EQUALS: Expected a u24 type; got `{}`, which is type `{}`",
            part.ln_no, lhs, vartype)
    }

    if bool_as_u8 {
        rhs_res = get::var_fullname(&rhs_part.next).clone();
    } else {
        if !fn_args::is_type_u8(&rhs_part) {
            println!(
                "ERROR: ln:{} EQUALS: Expected a u8 type; got `{}` instead.",
                part.ln_no, rhs);
            return true;
        }
        match fn_args::get_u8_value_str(&rhs_part) {
            Some(val_str) => { rhs_res = val_str; },
            None => {
                println!("ERROR: ln:{} Failed to get u8 value of `{}`",
                    part.ln_no, rhs_part.next);
                return true;
            },
        };
    }

    if bool_as_u8 {
        outputs::mainfn_append(&format!("   ; equals__u24_bool {} {}",
            lhs, rhs));
    } else {
        outputs::mainfn_append(&format!("   ; equals__u24_u8 {} {}",
            lhs, rhs));
    }

    if rhs_res.starts_with("#") {
        let rhs_val = &rhs_res[1..].parse::<i64>().unwrap();
        let rhs_hexstr: String = format!("{:02X}", rhs_val);
        //
        outputs::mainfn_append(&format!("   lda #${rhs_hexstr}"));
        outputs::mainfn_append(&format!("   sta {lhs_res}"));
        outputs::mainfn_append(         "   lda #0");
        outputs::mainfn_append(&format!("   sta {lhs_res}+1"));
        outputs::mainfn_append(&format!("   sta {lhs_res}+2"));
    } else {
        outputs::mainfn_append(&format!("   lda {rhs_res}"));
        outputs::mainfn_append(&format!("   sta {lhs_res}"));
        outputs::mainfn_append(         "   lda #0");
        outputs::mainfn_append(&format!("   sta {lhs_res}+1"));
        outputs::mainfn_append(&format!("   sta {lhs_res}+2"));
    }
    outputs::mainfn_append("");

    return false;
}

fn as_types_u24_u16(part: LinePart) -> bool {
    let lhs      = part.get_next().next;
    let lhs_part = part.get_next();
    let rhs      = lhs_part.get_next().next;
    let rhs_part = lhs_part.get_next();
    let lhs_res:  String;
    let rhs_res:  String;

    if !lhs_part.is_varname() {
        println!("ERROR: ln:{} Expected varname, got `{}`",
            part.ln_no, lhs);
        return true;
    }
    lhs_res = get::var_fullname(&lhs);

    //------------------------------------------------------------------------//
    // Extract the variable name                                              //
    //------------------------------------------------------------------------//
    let vartype: String;
    match outputs::get_vartype(&lhs_res) {
        Some(vtype) => { vartype = vtype; },
        None => {
            println!("ERROR: ln:{} Undeclared variable `{}`.",
                part.ln_no, lhs);
            return true;
        },
    }
    if vartype != "u24" {
        println!(
            "WARNING: ln:{} EQUALS: Expected a u24 type; got `{}`, which is type `{}`",
            part.ln_no, lhs, vartype)
    }

    if !fn_args::is_type_u16(&rhs_part) {
        println!(
            "ERROR: ln:{} EQUALS: Expected a u16 type; got `{}` instead.",
            part.ln_no, rhs);
        return true;
    }
    match fn_args::get_u16_value_str(&rhs_part) {
        Some(val_str) => { rhs_res = val_str; },
        None => {
            println!("ERROR: ln:{} Failed to get u16 value of `{}`",
                part.ln_no, rhs_part.next);
            return true;
        },
    };

    outputs::mainfn_append(
        &format!("   ; equals__u24_u16 {} {}", lhs, rhs));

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
        outputs::mainfn_append(         "   lda #0");
        outputs::mainfn_append(&format!("   sta {lhs_res}+2"));
    } else {
        outputs::mainfn_append(&format!("   lda {rhs_res}"));
        outputs::mainfn_append(&format!("   sta {lhs_res}"));
        outputs::mainfn_append(&format!("   lda {rhs_res}+1"));
        outputs::mainfn_append(&format!("   sta {lhs_res}+1"));
        outputs::mainfn_append(         "   lda #0");
        outputs::mainfn_append(&format!("   sta {lhs_res}+2"));
    }
    outputs::mainfn_append("");

    return false;
}

fn as_types_u24_u24(part: LinePart) -> bool {
    let lhs      = part.get_next().next;
    let lhs_part = part.get_next();
    let rhs      = lhs_part.get_next().next;
    let rhs_part = lhs_part.get_next();
    let lhs_res:  String;
    let rhs_res:  String;

    if !lhs_part.is_varname() {
        println!("ERROR: ln:{} Expected varname, got `{}`",
            part.ln_no, lhs);
        return true;
    }
    lhs_res = get::var_fullname(&lhs);

    //------------------------------------------------------------------------//
    // Extract the variable name                                              //
    //------------------------------------------------------------------------//
    let vartype: String;
    match outputs::get_vartype(&lhs_res) {
        Some(vtype) => { vartype = vtype; },
        None => {
            println!("ERROR: ln:{} Undeclared variable `{}`.",
                part.ln_no, lhs);
            return true;
        },
    }
    if vartype != "u24" {
        println!(
            "WARNING: ln:{} EQUALS: Expected a u24 type; got `{}`, which is type `{}`",
            part.ln_no, lhs, vartype)
    }

    if !fn_args::is_type_u24(&rhs_part) {
        println!(
            "ERROR: ln:{} EQUALS: Expected a u24 type; got `{}` instead.",
            part.ln_no, rhs);
        return true;
    }
    match fn_args::get_u24_value_str(&rhs_part) {
        Some(val_str) => { rhs_res = val_str; },
        None => {
            println!("ERROR: ln:{} Failed to get u24 value of `{}`",
                part.ln_no, rhs_part.next);
            return true;
        },
    };

    outputs::mainfn_append(&format!("   ; equals__u24_u24 {} {}",
        lhs, rhs));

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

    return false;
}

fn as_types_u24_u8ptr(part: LinePart) -> bool {
    let lhs      = part.get_next().next;
    let lhs_part = part.get_next();
    let rhs      = lhs_part.get_next().next;
    let lhs_res:  String;
    let rhs_res:  String;

    if !lhs_part.is_varname() {
        println!("ERROR: ln:{} Expected varname, got `{}`",
            part.ln_no, lhs);
        return true;
    }
    lhs_res = get::var_fullname(&lhs);

    //------------------------------------------------------------------------//
    // Extract the variable name                                              //
    //------------------------------------------------------------------------//
    let vartype: String;
    match outputs::get_vartype(&lhs_res) {
        Some(vtype) => { vartype = vtype; },
        None => {
            println!("ERROR: ln:{} Undeclared variable `{}`.",
                part.ln_no, lhs);
            return true;
        },
    }
    if vartype != "u24" {
        println!(
            "WARNING: ln:{} EQUALS: Expected a u24 type; got `{}`, which is type `{}`",
            part.ln_no, lhs, vartype)
    }

    let vartype_rhs: String;
    rhs_res = get::var_fullname(&rhs);
    match outputs::get_vartype(&rhs_res) {
        Some(vtype) => { vartype_rhs = vtype; },
        None => {
            println!("ERROR: ln:{} Undeclared variable `{}`.",
                part.ln_no, rhs);
            return true;
        },
    }
    if vartype_rhs != "u8:ptr" {
        println!(
            "WARNING: ln:{} EQUALS: Expected a u8ptr type; got `{}`, which is type `{}`",
            part.ln_no, rhs, vartype_rhs)
    }

    outputs::mainfn_append(
        &format!("   ; equals__u24_u8ptr {} {}", lhs, rhs));

    outputs::mainfn_append(&format!("   lda {rhs_res}"));
    outputs::mainfn_append(&format!("   sta ZP_PTR_1"));
    outputs::mainfn_append(&format!("   lda {rhs_res}+1"));
    outputs::mainfn_append(&format!("   sta ZP_PTR_1+1"));
    outputs::mainfn_append(&format!("   ldy #0"));
    //
    outputs::mainfn_append(&format!("   lda (ZP_PTR_1),y"));
    outputs::mainfn_append(&format!("   sta {lhs_res}"));
    outputs::mainfn_append(         "   lda #0");
    outputs::mainfn_append(&format!("   sta {lhs_res}+1"));
    outputs::mainfn_append(&format!("   sta {lhs_res}+2"));
    outputs::mainfn_append("");

    return false;
}

fn as_types_u24_u16ptr(part: LinePart) -> bool {
    let lhs      = part.get_next().next;
    let lhs_part = part.get_next();
    let rhs      = lhs_part.get_next().next;
    let lhs_res:  String;
    let rhs_res:  String;

    if !lhs_part.is_varname() {
        println!("ERROR: ln:{} Expected varname, got `{}`",
            part.ln_no, lhs);
        return true;
    }
    lhs_res = get::var_fullname(&lhs);

    //------------------------------------------------------------------------//
    // Extract the variable name                                              //
    //------------------------------------------------------------------------//
    let vartype: String;
    match outputs::get_vartype(&lhs_res) {
        Some(vtype) => { vartype = vtype; },
        None => {
            println!("ERROR: ln:{} Undeclared variable `{}`.",
                part.ln_no, lhs);
            return true;
        },
    }
    if vartype != "u24" {
        println!(
            "WARNING: ln:{} EQUALS: Expected a u24 type; got `{}`, which is type `{}`",
            part.ln_no, lhs, vartype)
    }

    let vartype_rhs: String;
    rhs_res = get::var_fullname(&rhs);
    match outputs::get_vartype(&rhs_res) {
        Some(vtype) => { vartype_rhs = vtype; },
        None => {
            println!("ERROR: ln:{} Undeclared variable `{}`.",
                part.ln_no, rhs);
            return true;
        },
    }
    if vartype_rhs != "u16:ptr" {
        println!(
            "WARNING: ln:{} EQUALS: Expected a u16ptr type; got `{}`, which is type `{}`",
            part.ln_no, rhs, vartype_rhs)
    }

    outputs::mainfn_append(&format!("   ; equals__u24_u16ptr {} {}",
        lhs, rhs));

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
    outputs::mainfn_append(         "   lda #0");
    outputs::mainfn_append(&format!("   sta {lhs_res}+2"));
    outputs::mainfn_append("");

    return false;
}

fn as_types_u24_u24ptr(part: LinePart) -> bool {
    let lhs      = part.get_next().next;
    let lhs_part = part.get_next();
    let rhs      = lhs_part.get_next().next;
    let lhs_res:  String;
    let rhs_res:  String;

    if !lhs_part.is_varname() {
        println!("ERROR: ln:{} Expected varname, got `{}`",
            part.ln_no, lhs);
        return true;
    }
    lhs_res = get::var_fullname(&lhs);

    //------------------------------------------------------------------------//
    // Extract the variable name                                              //
    //------------------------------------------------------------------------//
    let vartype: String;
    match outputs::get_vartype(&lhs_res) {
        Some(vtype) => { vartype = vtype; },
        None => {
            println!("ERROR: ln:{} Undeclared variable `{}`.",
                part.ln_no, lhs);
            return true;
        },
    }
    if vartype != "u24" {
        println!(
            "WARNING: ln:{} EQUALS: Expected a u24 type; got `{}`, which is type `{}`",
            part.ln_no, lhs, vartype)
    }

    let vartype_rhs: String;
    rhs_res = get::var_fullname(&rhs);
    match outputs::get_vartype(&rhs_res) {
        Some(vtype) => { vartype_rhs = vtype; },
        None => {
            println!("ERROR: ln:{} Undeclared variable `{}`.",
                part.ln_no, lhs);
            return true;
        },
    }
    if ! (vartype_rhs == "u24:ptr" || vartype_rhs == "ptr") {
        println!(
            "WARNING: ln:{} EQUALS: Expected a u24ptr type; got `{}`, which is type `{}`",
            part.ln_no, rhs, vartype_rhs)
    }

    outputs::mainfn_append(&format!("   ; equals__u24_u24ptr {} {}",
        lhs, rhs));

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

    return false;
}

fn as_types_u24ptr_u24(part: LinePart) -> bool {
    let lhs      = part.get_next().next;
    let lhs_part = part.get_next();
    let rhs      = lhs_part.get_next().next;
    let rhs_part = lhs_part.get_next();
    let lhs_res:  String;
    let rhs_res:  String;

    if !lhs_part.is_varname() {
        println!("ERROR: ln:{} Expected varname, got `{}`",
            part.ln_no, lhs);
        return true;
    }
    lhs_res = get::var_fullname(&lhs);

    //------------------------------------------------------------------------//
    // Extract the variable name                                              //
    //------------------------------------------------------------------------//
    let vartype: String;
    match outputs::get_vartype(&lhs_res) {
        Some(vtype) => { vartype = vtype; },
        None => {
            println!("ERROR: ln:{} Undeclared variable `{}`.",
                part.ln_no, lhs);
            return true;
        },
    }
    if ! (vartype == "u24:ptr" || vartype == "ptr") {
        println!(
            "WARNING: ln:{} EQUALS: Expected a u24ptr type; got `{}`, which is type `{}`",
            part.ln_no, lhs, vartype)
    }

    if !fn_args::is_type_u24(&rhs_part) {
        return true;
    }
    match fn_args::get_u24_value_str(&rhs_part) {
        Some(val_str) => { rhs_res = val_str; },
        None => {
            println!("ERROR: ln:{} Failed to get u24 value of `{}`",
                part.ln_no, rhs_part.next);
            return true;
        },
    };

    outputs::mainfn_append(&format!("   ; equals__u24ptr_u24 {} {}",
        lhs, rhs));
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

    return false;
}

fn as_types_file_file(part: LinePart) -> bool {
    let lhs      = part.get_next().next;
    let lhs_part = part.get_next();
    let rhs      = lhs_part.get_next().next;
    let lhs_res:  String;
    let rhs_res:  String;

    if !lhs_part.is_varname() {
        println!("ERROR: ln:{} Expected varname, got `{}`",
            part.ln_no, lhs);
        return true;
    }
    lhs_res = get::var_fullname(&lhs);

    //------------------------------------------------------------------------//
    // Extract the variable name                                              //
    //------------------------------------------------------------------------//
    let vartype: String;
    match outputs::get_vartype(&lhs_res) {
        Some(vtype) => { vartype = vtype; },
        None => {
            println!("ERROR: ln:{} Undeclared variable `{}`.",
                part.ln_no, lhs);
            return true;
        },
    }
    if vartype != "file" && vartype != "file:ptr" {
        println!(
            "WARNING: ln:{} EQUALS: LHS Expected a file type; got `{}`, which is type `{}`",
            part.ln_no, lhs, vartype)
    }

    rhs_res = get::var_fullname(&rhs);

    let vartype_rhs: String;
    match outputs::get_vartype(&rhs_res) {
        Some(vtype) => { vartype_rhs = vtype; },
        None => {
            println!("ERROR: ln:{} Undeclared variable `{}`.",
                part.ln_no, rhs);
            return true;
        },
    }
    if vartype_rhs != "file" && vartype_rhs != "file:ptr" {
        println!(
            "WARNING: ln:{} EQUALS: RHS Expected a file type; got `{}`, which is type `{}`",
            part.ln_no, rhs, vartype_rhs)
    }

    outputs::mainfn_append(&format!("   ; equals__file_file {} {}",
        lhs, rhs));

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

fn as_types_ptr_arr8(part: LinePart) -> bool {
    let lhs      = part.get_next().next;
    let lhs_part = part.get_next();
    let rhs      = lhs_part.get_next().next;
    let lhs_res:  String;
    let rhs_res:  String;

    if !lhs_part.is_varname() {
        println!("ERROR: ln:{} Expected varname, got `{}`",
            part.ln_no, lhs);
        return true;
    }
    lhs_res = get::var_fullname(&lhs);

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
    // if vartype != "file" && vartype != "file:ptr" {
    //     println!(
    //         "WARNING: ln:{} EQUALS: LHS Expected a file type; got `{}`, which is type `{}`",
    //         part.ln_no, lhs, vartype)
    // }

    rhs_res = get::arr8_fullname(&rhs);

    let vartype_rhs: String;
    match outputs::get_vartype(&rhs_res) {
        Some(vtype) => { vartype_rhs = vtype; },
        None => {
            println!("ERROR: ln:{} Undeclared variable `{}`.",
                part.ln_no, rhs);
            return true;
        },
    }
    _ = vartype_rhs;
    // if vartype_rhs != "file" && vartype_rhs != "file:ptr" {
    //     println!(
    //         "WARNING: ln:{} EQUALS: RHS Expected a file type; got `{}`, which is type `{}`",
    //         part.ln_no, rhs, vartype_rhs)
    // }

    outputs::mainfn_append(&format!("   ; equals__ptr_arr8 {} {}",
        lhs, rhs));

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

fn as_types_ptr_arr16(part: LinePart) -> bool {
    let lhs      = part.get_next().next;
    let lhs_part = part.get_next();
    let rhs      = lhs_part.get_next().next;
    let lhs_res:  String;
    let rhs_res:  String;

    if !lhs_part.is_varname() {
        println!("ERROR: ln:{} Expected varname, got `{}`",
            part.ln_no, lhs);
        return true;
    }
    lhs_res = get::var_fullname(&lhs);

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
    // if vartype != "file" && vartype != "file:ptr" {
    //     println!(
    //         "WARNING: ln:{} EQUALS: LHS Expected a file type; got `{}`, which is type `{}`",
    //         part.ln_no, lhs, vartype)
    // }

    rhs_res = get::arr16_fullname(&rhs);

    let vartype_rhs: String;
    match outputs::get_vartype(&rhs_res) {
        Some(vtype) => { vartype_rhs = vtype; },
        None => {
            println!("ERROR: ln:{} Undeclared variable `{}`.",
                part.ln_no, rhs);
            return true;
        },
    }
    _ = vartype_rhs;
    // if vartype_rhs != "file" && vartype_rhs != "file:ptr" {
    //     println!(
    //         "WARNING: ln:{} EQUALS: RHS Expected a file type; got `{}`, which is type `{}`",
    //         part.ln_no, rhs, vartype_rhs)
    // }

    outputs::mainfn_append(&format!("   ; equals__ptr_arr16 {} {}",
        lhs, rhs));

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

fn as_types_str_str(part: LinePart) -> bool {
    let lhs      = part.get_next().next;
    let lhs_part = part.get_next();
    let rhs      = lhs_part.get_next().next;
    let lhs_res:  String;
    let rhs_res:  String;

    if !lhs_part.is_varname() {
        println!("ERROR: ln:{} Expected varname, got `{}`",
            part.ln_no, lhs);
        return true;
    }
    lhs_res = get::var_fullname(&lhs);

    //------------------------------------------------------------------------//
    // Extract the variable name                                              //
    //------------------------------------------------------------------------//
    let vartype: String;
    match outputs::get_vartype(&lhs_res) {
        Some(vtype) => { vartype = vtype; },
        None => {
            println!("ERROR: ln:{} Undeclared variable `{}`.",
                part.ln_no, lhs);
            return true;
        },
    }
    if vartype != "str:ptr" {
        println!(
            "WARNING: ln:{} EQUALS: LHS Expected a str type; got `{}`, which is type `{}`",
            part.ln_no, lhs, vartype)
    }

    rhs_res = get::var_fullname(&rhs);

    let vartype_rhs: String;
    match outputs::get_vartype(&rhs_res) {
        Some(vtype) => { vartype_rhs = vtype; },
        None => {
            println!("ERROR: ln:{} Undeclared variable `{}`.",
                part.ln_no, rhs);
            return true;
        },
    }
    if ! (vartype_rhs == "str:ptr" || vartype_rhs == "str8" || vartype_rhs == "str16") {
        println!(
            "WARNING: ln:{} EQUALS: RHS Expected a str type; got `{}`, which is type `{}`",
            part.ln_no, rhs, vartype_rhs)
    }

    outputs::mainfn_append(&format!("   ; equals__str_str {} {}",
        lhs, rhs));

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

pub fn now(part: LinePart) -> bool {

    if part.next == "equals__bool_bool" {
        return as_types_bool_bool(part);

    } else if part.next == "equals__char_char" {
        return as_types_char_char(part);

    } else if part.next == "equals__file_file" {
        return as_types_file_file(part);

    } else if part.next == "equals__ptr_arr8" {
        return as_types_ptr_arr8(part);

    } else if part.next == "equals__ptr_arr16" {
        return as_types_ptr_arr16(part);

    } else if part.next == "equals__str_str" {
        return as_types_str_str(part);

    } else if part.next == "equals__ptr_u16" {
        return as_types_ptr_u16(part);

    } else if part.next == "equals__i8_i8" {
        return as_types_i8_i8(part);

    } else if part.next == "equals__i8_i8ptr" {
        return as_types_i8_i8ptr(part);

    } else if part.next == "equals__i8ptr_i8" {
        return as_types_i8ptr_i8(part);

    } else if part.next == "equals__i8ptr_i16" {
        return as_types_i8ptr_i16(part);

    } else if part.next == "equals__i8ptr_i24" {
        return as_types_i8ptr_i24(part);

    } else if part.next == "equals__i16_i8" {
        return as_types_i16_i8(part, false);

    } else if part.next == "equals__i16_bool" {
        return as_types_i16_i8(part, true);

    } else if part.next == "equals__i16_ptr" {
        return as_types_i16_ptr(part);

    } else if part.next == "equals__i16_i16" {
        return as_types_i16_i16(part);

    } else if part.next == "equals__i16_i16ptr" {
        return as_types_i16_i16ptr(part);

    } else if part.next == "equals__i16ptr_i16" {
        return as_types_i16ptr_i16(part);

    } else if part.next == "equals__i24_i8" {
        return as_types_i24_i8(part, false);

    } else if part.next == "equals__i24_i16" {
        return as_types_i24_i16(part);

    } else if part.next == "equals__i24_i24" {
        return as_types_i24_i24(part);

    } else if part.next == "equals__i24_i8ptr" {
        return as_types_i24_i8ptr(part);

    } else if part.next == "equals__i24_i16ptr" {
        return as_types_i24_i16ptr(part);

    } else if part.next == "equals__i24_i24ptr" {
        return as_types_i24_i24ptr(part);

    } else if part.next == "equals__i24ptr_i24" {
        return as_types_i24ptr_i24(part);

    } else if part.next == "equals__i24_bool" {
        return as_types_i24_i8(part, true);

    } else if part.next == "equals__u8_char" {
        return as_types_u8_char(part);

    } else if part.next == "equals__u8_u8" {
        return as_types_u8_u8(part);

    } else if part.next == "equals__u8_u8ptr" {
        return as_types_u8_u8ptr(part);

    } else if part.next == "equals__u8ptr_u8" {
        return as_types_u8ptr_u8(part);

    } else if part.next == "equals__u8ptr_u16" {
        return as_types_u8ptr_u16(part);

    } else if part.next == "equals__u8ptr_u24" {
        return as_types_u8ptr_u24(part);

    } else if part.next == "equals__u16_char" {
        return as_types_u16_char(part);

    } else if part.next == "equals__u16_u8" {
        return as_types_u16_u8(part, false);

    } else if part.next == "equals__u16_bool" {
        return as_types_u16_u8(part, true);

    } else if part.next == "equals__u16_ptr" {
        return as_types_u16_ptr(part);

    } else if part.next == "equals__u16_u16" {
        return as_types_u16_u16(part);

    } else if part.next == "equals__u16_u16ptr" {
        return as_types_u16_u16ptr(part);

    } else if part.next == "equals__u16ptr_u16" {
        return as_types_u16ptr_u16(part);

    } else if part.next == "equals__u24_char" {
        return as_types_u24_char(part);

    } else if part.next == "equals__u24_u8" {
        return as_types_u24_u8(part, false);

    } else if part.next == "equals__u24_u16" {
        return as_types_u24_u16(part);

    } else if part.next == "equals__u24_u24" {
        return as_types_u24_u24(part);

    } else if part.next == "equals__u24_u8ptr" {
        return as_types_u24_u8ptr(part);

    } else if part.next == "equals__u24_u16ptr" {
        return as_types_u24_u16ptr(part);

    } else if part.next == "equals__u24_u24ptr" {
        return as_types_u24_u24ptr(part);

    } else if part.next == "equals__u24ptr_u24" {
        return as_types_u24ptr_u24(part);

    } else if part.next == "equals__u24_bool" {
        return as_types_u24_u8(part, true);

    } else {
        println!(
            "ERROR: ln:{} Unhandled builtin function variant `{}`.",
            part.ln_no, part.next);
        return true;
    }
}
