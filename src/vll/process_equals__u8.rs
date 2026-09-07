use crate::vll::fn_args;
use crate::vll::get;
use crate::vll::outputs;

use crate::vll::line_part::LinePart;

pub fn as_types_bool_bool(part: LinePart) -> bool {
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
    if !(vartype == "bool" || vartype == "u8") {
        println!(
            "WARNING: ln:{} EQUALS: Expected a bool type; got `{}`, which is type `{}`",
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

    outputs::mainfn_append(&format!("   ; equals__bool_bool {} {}", lhs, rhs));
    outputs::mainfn_append(&format!("   lda {}", rhs_res));
    outputs::mainfn_append(&format!("   sta {}", lhs_res));
    outputs::mainfn_append("");

    return false;
}

pub fn as_types_char_char(part: LinePart) -> bool {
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
    if !(vartype == "u8" || vartype == "char") {
        println!(
            "WARNING: ln:{} EQUALS: Expected a char type; got `{}`, which is type `{}`",
            part.ln_no, lhs, vartype
        );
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

    outputs::mainfn_append(&format!("   ; equals__char_char {} {}", lhs, rhs));
    outputs::mainfn_append(&format!("   lda {}", rhs_res));
    outputs::mainfn_append(&format!("   sta {}", lhs_res));
    outputs::mainfn_append("");

    return false;
}

pub fn as_types_char_u8(part: LinePart) -> bool {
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
    if !(vartype == "u8" || vartype == "char") {
        println!(
            "WARNING: ln:{} EQUALS: Expected a char type; got `{}`, which is type `{}`",
            part.ln_no, lhs, vartype
        );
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

    outputs::mainfn_append(&format!("   ; equals__char_u8 {} {}", lhs, rhs));
    outputs::mainfn_append(&format!("   lda {}", rhs_res));
    outputs::mainfn_append(&format!("   sta {}", lhs_res));
    outputs::mainfn_append("");

    return false;
}

pub fn as_types_u8_char(part: LinePart) -> bool {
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
    if !(vartype == "u8" || vartype == "char") {
        println!(
            "WARNING: ln:{} EQUALS: Expected a u8 type; got `{}`, which is type `{}`",
            part.ln_no, lhs, vartype
        );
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

    outputs::mainfn_append(&format!("   ; equals__u8_char {} {}", lhs, rhs));
    outputs::mainfn_append(&format!("   lda {}", rhs_res));
    outputs::mainfn_append(&format!("   sta {}", lhs_res));
    outputs::mainfn_append("");

    return false;
}

pub fn as_types_u8_u8(part: LinePart) -> bool {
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
    if !(vartype == "u8" || vartype == "char") {
        println!(
            "WARNING: ln:{} EQUALS: Expected a u8 type; got `{}`, which is type `{}`",
            part.ln_no, lhs, vartype
        );
    }

    if !fn_args::is_type_u8(&rhs_part) {
        println!(
            "ERROR: ln:{} EQUALS: Expected a u8 type; got `{}` instead.",
            part.ln_no, rhs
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

    outputs::mainfn_append(&format!("   ; equals__u8_u8 {} {}", lhs, rhs));
    outputs::mainfn_append(&format!("   lda {}", rhs_res));
    outputs::mainfn_append(&format!("   sta {}", lhs_res));
    outputs::mainfn_append("");

    return false;
}

pub fn as_types_u8_u8ptr(part: LinePart) -> bool {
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
    if !(vartype == "u8" || vartype == "char") {
        println!(
            "WARNING: ln:{} EQUALS: Expected a u8 type; got `{}`, which is type `{}`",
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
    if !(vartype_rhs == "u8:ptr" || vartype_rhs == "char:ptr" || vartype_rhs == "ptr") {
        println!(
            "WARNING: ln:{} EQUALS: Expected a u8ptr type; got `{}`, which is type `{}`",
            part.ln_no, rhs, vartype_rhs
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

    return false;
}

pub fn as_types_u8_sb(part: LinePart) -> bool {
    let lhs = part.get_next().next;
    let lhs_part = part.get_next();
    let rhs = lhs_part.get_next().next;
    let rhs_part = lhs_part.get_next();
    let sb_no = rhs_part.get_next().next;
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
    if !(vartype == "u8" || vartype == "char") {
        println!(
            "WARNING: ln:{} EQUALS: Expected a u8 type; got `{}`, which is type `{}`",
            part.ln_no, lhs, vartype
        );
    }

    rhs_res = get::var_fullname(&rhs);
    let ld_ln = match &sb_no[..] {
        "0" => format!("   lda {rhs_res}"),
        "1" => format!("   lda {rhs_res}+1"),
        "2" => format!("   lda {rhs_res}+2"),
        "3" => format!("   lda {rhs_res}+3"),
        _ => {
            println!("ERROR: ln:{} Unhandled subbyte_no `{}`.", part.ln_no, sb_no);
            return true;
        }
    };

    outputs::mainfn_append(&format!("   ; equals__u8_sb {} {} {}", lhs, rhs, sb_no));
    outputs::mainfn_append(&ld_ln);
    outputs::mainfn_append(&format!("   sta {lhs_res}"));
    outputs::mainfn_append("");

    return false;
}

pub fn as_types_u8_sbptr(part: LinePart) -> bool {
    let lhs = part.get_next().next;
    let lhs_part = part.get_next();
    let rhs = lhs_part.get_next().next;
    let rhs_part = lhs_part.get_next();
    let sb_no = rhs_part.get_next().next;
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
    if !(vartype == "u8" || vartype == "char") {
        println!(
            "WARNING: ln:{} EQUALS: Expected a u8 type; got `{}`, which is type `{}`",
            part.ln_no, lhs, vartype
        )
    }

    rhs_res = get::var_fullname(&rhs);
    let ld_ln = match &sb_no[..] {
        "0" => format!("   ldy #0"),
        "1" => format!("   ldy #1"),
        "2" => format!("   ldy #2"),
        "3" => format!("   ldy #3"),
        _ => {
            println!("ERROR: ln:{} Unhandled subbyte_no `{}`.", part.ln_no, sb_no);
            return true;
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

    return false;
}

pub fn as_types_u8_u16(part: LinePart) -> bool {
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
    if vartype != "u8" {
        println!(
            "WARNING: ln:{} EQUALS: Expected a u8 type; got `{}`, which is type `{}`",
            part.ln_no, lhs, vartype
        );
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

    outputs::mainfn_append(&format!("   ; equals__u8_u16 {} {}", lhs, rhs));

    if rhs_res.starts_with("#") {
        outputs::mainfn_append(&format!("   lda #<{}", &rhs_res[1..]));
        outputs::mainfn_append(&format!("   sta {lhs_res}"));
    } else {
        outputs::mainfn_append(&format!("   lda {rhs_res}"));
        outputs::mainfn_append(&format!("   sta {lhs_res}"));
    }

    outputs::mainfn_append("");

    return false;
}

pub fn as_types_u8ptr_u8(part: LinePart) -> bool {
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
    if !(vartype == "u8:ptr" || vartype == "char:ptr" || vartype == "ptr") {
        println!(
            "WARNING: ln:{} EQUALS: Expected a u8ptr type; got `{}`, which is type `{}`",
            part.ln_no, lhs, vartype
        )
    }

    if !fn_args::is_type_u8(&rhs_part) {
        println!(
            "ERROR: ln:{} EQUALS: Expected a u8 type; got `{}` instead.",
            part.ln_no, rhs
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

    outputs::mainfn_append(&format!("   ; equals__u8ptr_u8 {} {}", lhs, rhs));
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

pub fn as_types_u8ptr_u16(part: LinePart) -> bool {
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
    if vartype != "u8:ptr" {
        println!(
            "WARNING: ln:{} EQUALS: Expected a u8ptr type; got `{}`, which is type `{}`",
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

    outputs::mainfn_append(&format!("   ; equals__u8ptr_u16 {} {}", lhs, rhs));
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

pub fn as_types_u8ptr_u24(part: LinePart) -> bool {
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
    if vartype != "u8:ptr" {
        println!(
            "WARNING: ln:{} EQUALS: Expected a u8ptr type; got `{}`, which is type `{}`",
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

    outputs::mainfn_append(&format!("   ; equals__u8ptr_u24 {} {}", lhs, rhs));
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
