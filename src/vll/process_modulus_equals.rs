use crate::vll::builtins;
use crate::vll::fn_args;
use crate::vll::get;
use crate::vll::outputs;

use crate::vll::line_part::LinePart;

fn as_type_i8(part: LinePart) -> bool {
    let varname = part.get_next().next;
    let varname_part = part.get_next();
    let sub = varname_part.get_next().next;
    let sub_part = varname_part.get_next();
    let resolved: String;

    builtins::mark_as_used(&part.next);

    if !varname_part.is_varname() {
        println!(
            "ERROR: ln:{} Expected varname, got `{}`",
            part.ln_no, varname
        );
        return true;
    }

    //------------------------------------------------------------------------//
    // Extract the variable name                                              //
    //------------------------------------------------------------------------//
    let varname_full = get::var_fullname(&varname);
    match outputs::get_vartype(&varname_full) {
        Some(vtype) => {
            if vtype != "i8" {
                println!(
                    "WARNING: ln:{} Expected an i8 type; got `{}`, which is type `{}`",
                    part.ln_no, varname, vtype
                )
            }
        }
        None => {}
    }

    if !fn_args::is_type_i8(&sub_part) {
        return true;
    }
    match fn_args::get_i8_value_str(&sub_part) {
        Some(val_str) => {
            resolved = val_str;
        }
        None => {
            return true;
        }
    };

    outputs::mainfn_append(&format!("   ; modulus_equals__i8 {} {}", varname, sub));
    outputs::mainfn_append(&format!("   lda {}", varname_full));
    outputs::mainfn_append(&format!("   ldy {}", resolved));
    outputs::mainfn_append("   jsr _modulus_equals__i8");
    outputs::mainfn_append(&format!("   sta {}", varname_full));
    outputs::mainfn_append("");

    return false;
}

fn as_type_i16(part: LinePart) -> bool {
    let varname = part.get_next().next;
    let varname_part = part.get_next();
    let varname_res: String;
    let mmod = varname_part.get_next().next;
    let mod_part = varname_part.get_next();
    let mod_res: String;

    builtins::mark_as_used(&part.next);

    if !varname_part.is_varname() {
        println!(
            "ERROR: ln:{} Expected varname, got `{}`",
            part.ln_no, varname
        );
        return true;
    }

    //------------------------------------------------------------------------//
    // Extract the variable name                                              //
    //------------------------------------------------------------------------//
    varname_res = get::var_fullname(&varname);
    match outputs::get_vartype(&varname_res) {
        Some(vtype) => {
            if vtype != "i16" {
                println!(
                    "WARNING: ln:{} Expected an i16 type; got `{}`, which is type `{}`",
                    part.ln_no, varname, vtype
                )
            }
        }
        None => {}
    }

    if !fn_args::is_type_i16(&mod_part) {
        return true;
    }
    match fn_args::get_i16_value_str(&mod_part) {
        Some(val_str) => {
            mod_res = val_str;
        }
        None => {
            return true;
        }
    };

    outputs::mainfn_append(&format!("   ; modulus_equals__i16 {varname} {mmod}"));
    //
    outputs::mainfn_append(&format!("   lda #<{varname_res}"));
    outputs::mainfn_append("   sta ZP_PTR_1");
    outputs::mainfn_append(&format!("   lda #>{varname_res}"));
    outputs::mainfn_append("   sta ZP_PTR_1+1");

    if mod_res.starts_with("#") {
        outputs::mainfn_append(&format!("   lda #<{}", &mod_res[1..]));
        outputs::mainfn_append("   sta r0");
        outputs::mainfn_append(&format!("   lda #>{}", &mod_res[1..]));
        outputs::mainfn_append("   sta r0+1");
        //
        outputs::mainfn_append(&format!("   lda #<r0"));
        outputs::mainfn_append("   sta ZP_PTR_2");
        outputs::mainfn_append(&format!("   lda #>r0"));
        outputs::mainfn_append("   sta ZP_PTR_2+1");
    } else {
        outputs::mainfn_append(&format!("   lda #<{mod_res}"));
        outputs::mainfn_append("   sta ZP_PTR_2");
        outputs::mainfn_append(&format!("   lda #>{mod_res}"));
        outputs::mainfn_append("   sta ZP_PTR_2+1");
    }

    outputs::mainfn_append("   jsr _modulus_equals__i16");
    outputs::mainfn_append("");

    return false;
}

fn as_type_i24(part: LinePart) -> bool {
    let varname = part.get_next().next;
    let varname_part = part.get_next();
    let varname_res: String;
    let sub = varname_part.get_next().next;
    let sub_part = varname_part.get_next();
    let sub_res: String;

    builtins::mark_as_used(&part.next);

    if !varname_part.is_varname() {
        println!(
            "ERROR: ln:{} Expected varname, got `{}`",
            part.ln_no, varname
        );
        return true;
    }

    //------------------------------------------------------------------------//
    // Extract the variable name                                              //
    //------------------------------------------------------------------------//
    varname_res = get::var_fullname(&varname);
    match outputs::get_vartype(&varname_res) {
        Some(vtype) => {
            if vtype != "i24" {
                println!(
                    "WARNING: ln:{} Expected an i24 type; got `{}`, which is type `{}`",
                    part.ln_no, varname, vtype
                )
            }
        }
        None => {}
    }

    if !fn_args::is_type_i24(&sub_part) {
        println!(
            "ERROR: ln:{} Expected an i24 type; got `{}` instead.",
            part.ln_no, sub
        );
        return true;
    }
    match fn_args::get_i24_value_str(&sub_part) {
        Some(val_str) => {
            sub_res = val_str;
        }
        None => {
            println!(
                "ERROR: ln:{} Failed to get i24 value of `{}`",
                part.ln_no, sub_part.next
            );
            return true;
        }
    };

    outputs::mainfn_append(&format!("   ; modulus_equals__i24 {varname} {sub}"));
    //
    outputs::mainfn_append(&format!("   lda #<{varname_res}"));
    outputs::mainfn_append("   sta ZP_PTR_1");
    outputs::mainfn_append(&format!("   lda #>{varname_res}"));
    outputs::mainfn_append("   sta ZP_PTR_1+1");

    if sub_res.starts_with("#") {
        let sub_val = &sub_res[1..].parse::<i64>().unwrap();
        let sub_hexstr: String = format!("{:06X}", sub_val);
        // b0 is the low byte
        let sub_hex_b0 = &sub_hexstr[4..6];
        // b1 is the med byte
        let sub_hex_b1 = &sub_hexstr[2..4];
        // b2 is the high byte
        let sub_hex_b2 = &sub_hexstr[0..2];

        outputs::mainfn_append(&format!("   lda #${sub_hex_b0}"));
        outputs::mainfn_append("   sta r0");
        outputs::mainfn_append(&format!("   lda #${sub_hex_b1}"));
        outputs::mainfn_append("   sta r0+1");
        outputs::mainfn_append(&format!("   lda #${sub_hex_b2}"));
        outputs::mainfn_append("   sta r0+2");
        //
        outputs::mainfn_append(&format!("   lda #<r0"));
        outputs::mainfn_append("   sta ZP_PTR_2");
        outputs::mainfn_append(&format!("   lda #>r0"));
        outputs::mainfn_append("   sta ZP_PTR_2+1");
    } else {
        outputs::mainfn_append(&format!("   lda #<{sub_res}"));
        outputs::mainfn_append("   sta ZP_PTR_2");
        outputs::mainfn_append(&format!("   lda #>{sub_res}"));
        outputs::mainfn_append("   sta ZP_PTR_2+1");
    }
    outputs::mainfn_append("   jsr _modulus_equals__i24");
    outputs::mainfn_append("");

    return false;
}

fn as_type_u8(part: LinePart) -> bool {
    let varname = part.get_next().next;
    let varname_part = part.get_next();
    let sub = varname_part.get_next().next;
    let sub_part = varname_part.get_next();
    let resolved: String;

    builtins::mark_as_used(&part.next);

    if !varname_part.is_varname() {
        println!(
            "ERROR: ln:{} Expected varname, got `{}`",
            part.ln_no, varname
        );
        return true;
    }

    //------------------------------------------------------------------------//
    // Extract the variable name                                              //
    //------------------------------------------------------------------------//
    let varname_full = get::var_fullname(&varname);
    match outputs::get_vartype(&varname_full) {
        Some(vtype) => {
            if vtype != "u8" {
                println!(
                    "WARNING: ln:{} Expected a u8 type; got `{}`, which is type `{}`",
                    part.ln_no, varname, vtype
                )
            }
        }
        None => {}
    }

    if !fn_args::is_type_u8(&sub_part) {
        return true;
    }
    match fn_args::get_u8_value_str(&sub_part) {
        Some(val_str) => {
            resolved = val_str;
        }
        None => {
            return true;
        }
    };

    outputs::mainfn_append(&format!("   ; modulus_equals__u8 {} {}", varname, sub));
    outputs::mainfn_append(&format!("   lda {}", varname_full));
    outputs::mainfn_append(&format!("   ldy {}", resolved));
    outputs::mainfn_append("   jsr _modulus_equals__u8");
    outputs::mainfn_append(&format!("   sta {}", varname_full));
    outputs::mainfn_append("");

    return false;
}

fn as_type_u16(part: LinePart) -> bool {
    let varname = part.get_next().next;
    let varname_part = part.get_next();
    let varname_res: String;
    let sub = varname_part.get_next().next;
    let mod_part = varname_part.get_next();
    let mod_res: String;

    builtins::mark_as_used(&part.next);

    if !varname_part.is_varname() {
        println!(
            "ERROR: ln:{} Expected varname, got `{}`",
            part.ln_no, varname
        );
        return true;
    }

    //------------------------------------------------------------------------//
    // Extract the variable name                                              //
    //------------------------------------------------------------------------//
    varname_res = get::var_fullname(&varname);
    match outputs::get_vartype(&varname_res) {
        Some(vtype) => {
            if vtype != "u16" {
                println!(
                    "WARNING: ln:{} Expected a u16 type; got `{}`, which is type `{}`",
                    part.ln_no, varname, vtype
                )
            }
        }
        None => {}
    }

    if !fn_args::is_type_u16(&mod_part) {
        println!(
            "ERROR: ln:{} Expected a u16 type; got `{}` instead.",
            part.ln_no, mod_part.next
        );
        return true;
    }
    match fn_args::get_u16_value_str(&mod_part) {
        Some(val_str) => {
            mod_res = val_str;
        }
        None => {
            println!(
                "ERROR: ln:{} Failed to get u16 value of `{}`",
                part.ln_no, mod_part.next
            );
            return true;
        }
    };

    outputs::mainfn_append(&format!("   ; modulus_equals__u16 {varname} {sub}"));
    //
    outputs::mainfn_append(&format!("   lda #<{varname_res}"));
    outputs::mainfn_append("   sta ZP_PTR_1");
    outputs::mainfn_append(&format!("   lda #>{varname_res}"));
    outputs::mainfn_append("   sta ZP_PTR_1+1");

    if mod_res.starts_with("#") {
        outputs::mainfn_append(&format!("   lda #<{}", &mod_res[1..]));
        outputs::mainfn_append("   sta r0");
        outputs::mainfn_append(&format!("   lda #>{}", &mod_res[1..]));
        outputs::mainfn_append("   sta r0+1");
        //
        outputs::mainfn_append(&format!("   lda #<r0"));
        outputs::mainfn_append("   sta ZP_PTR_2");
        outputs::mainfn_append(&format!("   lda #>r0"));
        outputs::mainfn_append("   sta ZP_PTR_2+1");
    } else {
        outputs::mainfn_append(&format!("   lda #<{mod_res}"));
        outputs::mainfn_append("   sta ZP_PTR_2");
        outputs::mainfn_append(&format!("   lda #>{mod_res}"));
        outputs::mainfn_append("   sta ZP_PTR_2+1");
    }

    outputs::mainfn_append("   jsr _modulus_equals__u16");
    outputs::mainfn_append("");

    return false;
}

fn as_type_u24(part: LinePart) -> bool {
    let varname = part.get_next().next;
    let varname_part = part.get_next();
    let varname_res: String;
    let sub = varname_part.get_next().next;
    let sub_part = varname_part.get_next();
    let sub_res: String;

    builtins::mark_as_used(&part.next);

    if !varname_part.is_varname() {
        println!(
            "ERROR: ln:{} Expected varname, got `{}`",
            part.ln_no, varname
        );
        return true;
    }

    //------------------------------------------------------------------------//
    // Extract the variable name                                              //
    //------------------------------------------------------------------------//
    varname_res = get::var_fullname(&varname);
    match outputs::get_vartype(&varname_res) {
        Some(vtype) => {
            if vtype != "u24" {
                println!(
                    "WARNING: ln:{} Expected a u24 type; got `{}`, which is type `{}`",
                    part.ln_no, varname, vtype
                )
            }
        }
        None => {}
    }

    if !fn_args::is_type_u24(&sub_part) {
        println!(
            "ERROR: ln:{} EQUALS: Expected a u24 type; got `{}` instead.",
            part.ln_no, sub
        );
        return true;
    }
    match fn_args::get_u24_value_str(&sub_part) {
        Some(val_str) => {
            sub_res = val_str;
        }
        None => {
            println!(
                "ERROR: ln:{} Failed to get u24 value of `{}`",
                part.ln_no, sub_part.next
            );
            return true;
        }
    };

    outputs::mainfn_append(&format!("   ; modulus_equals__u24 {varname} {sub}"));
    //
    outputs::mainfn_append(&format!("   lda #<{varname_res}"));
    outputs::mainfn_append("   sta ZP_PTR_1");
    outputs::mainfn_append(&format!("   lda #>{varname_res}"));
    outputs::mainfn_append("   sta ZP_PTR_1+1");

    if sub_res.starts_with("#") {
        let sub_val = &sub_res[1..].parse::<i64>().unwrap();
        let sub_hexstr: String = format!("{:06X}", sub_val);
        // b0 is the low byte
        let sub_hex_b0 = &sub_hexstr[4..6];
        // b1 is the med byte
        let sub_hex_b1 = &sub_hexstr[2..4];
        // b2 is the high byte
        let sub_hex_b2 = &sub_hexstr[0..2];

        outputs::mainfn_append(&format!("   lda #${sub_hex_b0}"));
        outputs::mainfn_append("   sta r0");
        outputs::mainfn_append(&format!("   lda #${sub_hex_b1}"));
        outputs::mainfn_append("   sta r0+1");
        outputs::mainfn_append(&format!("   lda #${sub_hex_b2}"));
        outputs::mainfn_append("   sta r0+2");
        //
        outputs::mainfn_append(&format!("   lda #<r0"));
        outputs::mainfn_append("   sta ZP_PTR_2");
        outputs::mainfn_append(&format!("   lda #>r0"));
        outputs::mainfn_append("   sta ZP_PTR_2+1");
    } else {
        outputs::mainfn_append(&format!("   lda #<{sub_res}"));
        outputs::mainfn_append("   sta ZP_PTR_2");
        outputs::mainfn_append(&format!("   lda #>{sub_res}"));
        outputs::mainfn_append("   sta ZP_PTR_2+1");
    }
    outputs::mainfn_append("   jsr _modulus_equals__u24");
    outputs::mainfn_append("");

    return false;
}

pub fn now(part: LinePart) -> bool {
    match &part.next[..] {
        "modulus_equals__i8" => {
            return as_type_i8(part);
        }
        "modulus_equals__i16" => {
            return as_type_i16(part);
        }
        "modulus_equals__i24" => {
            return as_type_i24(part);
        }
        //--------------------------------------------------------------------//
        "modulus_equals__u8" => {
            return as_type_u8(part);
        }
        "modulus_equals__u16" => {
            return as_type_u16(part);
        }
        "modulus_equals__u24" => {
            return as_type_u24(part);
        }
        //--------------------------------------------------------------------//
        _ => {
            println!(
                "ERROR: ln:{} Unhandled builtin function variant `{}`.",
                part.ln_no, part.next
            );
            return true;
        }
    }
}
