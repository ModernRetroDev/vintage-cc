use crate::vll::fn_args;
use crate::vll::get;
use crate::vll::outputs;

use crate::vll::line_part::LinePart;

pub fn as_types_ptr_u16(part: LinePart) -> bool {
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

    if !vartype.ends_with(":ptr") {
        println!(
            "WARNING: ln:{} EQUALS: Expected a ptr type; got `{}`, which is type `{}`",
            part.ln_no, lhs, vartype
        )
    }

    if !fn_args::is_type_u16(&rhs_part) {
        println!(
            "ERROR: ln:{} EQUALS: Expected a ptr value; got `{}` instead.",
            part.ln_no, rhs_part.next
        );
        return true;
    }
    match fn_args::get_u16_value_str(&rhs_part) {
        Some(val_str) => {
            rhs_res = val_str;
        }
        None => {
            println!(
                "ERROR: ln:{} Failed to get u16 value of `{}`",
                part.ln_no, rhs_part.next
            );
            return true;
        }
    };

    outputs::mainfn_append(&format!("   ; equals__ptr_u16 {} {}", lhs, rhs));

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

pub fn as_types_u16_ptr(part: LinePart) -> bool {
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
    if vartype != "u16" {
        println!(
            "WARNING: ln:{} EQUALS: Expected a u16 type; got `{}`, which is type `{}`",
            part.ln_no, lhs, vartype
        )
    }

    if !fn_args::is_type_ptr(&rhs_part) {
        println!(
            "ERROR: ln:{} EQUALS: Expected a ptr type; got `{}` instead.",
            part.ln_no, rhs
        );
        return true;
    }
    rhs_res = get::var_fullname(&rhs);

    outputs::mainfn_append(&format!("   ; equals__u16_ptr {} {}", lhs, rhs));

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

pub fn as_types_u16_char(part: LinePart) -> bool {
    // set a u16 value from a char value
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
    if vartype != "u16" {
        println!(
            "WARNING: ln:{} EQUALS: Expected a u16 type; got `{}`, which is type `{}`",
            part.ln_no, lhs, vartype
        )
    }

    if !fn_args::is_type_char(&rhs_part) {
        println!(
            "ERROR: ln:{} EQUALS: Expected a char type; got `{}` instead.",
            part.ln_no, rhs
        );
        return true;
    }
    match fn_args::get_char_value_str(&rhs_part) {
        Some(val_str) => {
            rhs_res = val_str;
        }
        None => {
            println!(
                "ERROR: ln:{} Failed to get u8 value of `{}`",
                part.ln_no, rhs_part.next
            );
            return true;
        }
    };

    outputs::mainfn_append(&format!("   ; equals__u16_char {} {}", lhs, rhs));

    outputs::mainfn_append(&format!("   lda {rhs_res}"));
    outputs::mainfn_append(&format!("   sta {lhs_res}"));
    outputs::mainfn_append(&format!("   lda #0"));
    outputs::mainfn_append(&format!("   sta {lhs_res}+1"));

    outputs::mainfn_append("");

    return false;
}

pub fn as_types_u16_u8(part: LinePart, bool_as_u8: bool) -> bool {
    // set a u16 value from a u8 value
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
    if vartype != "u16" {
        println!(
            "WARNING: ln:{} EQUALS: Expected a u16 type; got `{}`, which is type `{}`",
            part.ln_no, lhs, vartype
        )
    }

    if bool_as_u8 {
        rhs_res = get::var_fullname(&rhs_part.next).clone();
    } else {
        if !fn_args::is_type_u8(&rhs_part) {
            println!(
                "ERROR: ln:{} Provided value `{}`, is not of u8 type.",
                part.ln_no, rhs_part.next
            );
            return true;
        }
        match fn_args::get_u8_value_str(&rhs_part) {
            Some(val_str) => {
                rhs_res = val_str;
            }
            None => {
                println!(
                    "ERROR: ln:{} Failed to get u8 value of `{}`",
                    part.ln_no, rhs_part.next
                );
                return true;
            }
        };
    }

    if bool_as_u8 {
        outputs::mainfn_append(&format!("   ; equals__u16_bool {} {}", lhs, rhs));
    } else {
        outputs::mainfn_append(&format!("   ; equals__u16_u8 {} {}", lhs, rhs));
    }

    outputs::mainfn_append(&format!("   lda {rhs_res}"));
    outputs::mainfn_append(&format!("   sta {lhs_res}"));
    outputs::mainfn_append(&format!("   lda #0"));
    outputs::mainfn_append(&format!("   sta {lhs_res}+1"));

    outputs::mainfn_append("");

    return false;
}

pub fn as_types_u16_u16(part: LinePart) -> bool {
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
    if vartype != "u16" {
        println!(
            "WARNING: ln:{} EQUALS: Expected a u16 type; got `{}`, which is type `{}`",
            part.ln_no, lhs, vartype
        )
    }

    if !fn_args::is_type_u16(&rhs_part) {
        println!(
            "ERROR: ln:{} EQUALS: Expected a u16 type; got `{}` instead.",
            part.ln_no, rhs
        );
        return true;
    }
    match fn_args::get_u16_value_str(&rhs_part) {
        Some(val_str) => {
            rhs_res = val_str;
        }
        None => {
            println!(
                "ERROR: ln:{} Failed to get u16 value of `{}`",
                part.ln_no, rhs_part.next
            );
            return true;
        }
    };

    outputs::mainfn_append(&format!("   ; equals__u16_u16 {} {}", lhs, rhs));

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

pub fn as_types_u16_u24(part: LinePart) -> bool {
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
    if vartype != "u16" {
        println!(
            "WARNING: ln:{} EQUALS: Expected a u16 type; got `{}`, which is type `{}`",
            part.ln_no, lhs, vartype
        )
    }

    if !fn_args::is_type_u24(&rhs_part) {
        println!(
            "ERROR: ln:{} EQUALS: Expected a u24 type; got `{}` instead.",
            part.ln_no, rhs
        );
        return true;
    }
    match fn_args::get_u24_value_str(&rhs_part) {
        Some(val_str) => {
            rhs_res = val_str;
        }
        None => {
            println!(
                "ERROR: ln:{} Failed to get u24 value of `{}`",
                part.ln_no, rhs_part.next
            );
            return true;
        }
    };

    outputs::mainfn_append(&format!("   ; equals__u16_u24 {} {}", lhs, rhs));

    if rhs_res.starts_with("#") {
        let rhs_val = &rhs_res[1..].parse::<i64>().unwrap();
        let rhs_hexstr: String = format!("{:06X}", rhs_val);
        // b0 is the low byte
        let rhs_hex_b0 = &rhs_hexstr[4..6];
        // b1 is the med byte
        let rhs_hex_b1 = &rhs_hexstr[2..4];

        outputs::mainfn_append(&format!("   lda #${rhs_hex_b0}"));
        outputs::mainfn_append(&format!("   sta {lhs_res}"));
        outputs::mainfn_append(&format!("   lda #${rhs_hex_b1}"));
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

pub fn as_types_u16_u16ptr(part: LinePart) -> bool {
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
    if vartype != "u16" {
        println!(
            "WARNING: ln:{} EQUALS: Expected a u16 type; got `{}`, which is type `{}`",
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
    if !(vartype_rhs == "u16:ptr" || vartype_rhs == "ptr") {
        println!(
            "WARNING: ln:{} EQUALS: Expected a u16ptr type; got `{}`, which is type `{}`",
            part.ln_no, rhs, vartype_rhs
        )
    }

    outputs::mainfn_append(&format!("   ; equals__u16_u16ptr {} {}", lhs, rhs));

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

pub fn as_types_u16ptr_u16(part: LinePart) -> bool {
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
    if !(vartype == "u16:ptr" || vartype == "ptr") {
        println!(
            "WARNING: ln:{} EQUALS: Expected a u16ptr type; got `{}`, which is type `{}`",
            part.ln_no, lhs, vartype
        )
    }

    if !fn_args::is_type_u16(&rhs_part) {
        return true;
    }
    match fn_args::get_u16_value_str(&rhs_part) {
        Some(val_str) => {
            rhs_res = val_str;
        }
        None => {
            println!(
                "ERROR: ln:{} Failed to get u16 value of `{}`",
                part.ln_no, rhs_part.next
            );
            return true;
        }
    };

    outputs::mainfn_append(&format!("   ; equals__u16ptr_u16 {} {}", lhs, rhs));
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
