use crate::vll::builtins;
use crate::vll::fn_args;
use crate::vll::get;
use crate::vll::outputs;

use crate::vll::line_part::LinePart;


fn as_types_i8_i8(part: LinePart) -> bool {
    let varname      = part.get_next().next;
    let varname_part = part.get_next();
    let adder        = varname_part.get_next().next;
    let adder_part   = varname_part.get_next();
    let resolved: String;

    if !varname_part.is_varname() {
        println!("ERROR: ln:{} Expected varname, got `{}`",
            part.ln_no, varname);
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
                    "WARNING: ln:{} Expected a i8 type; got `{}`, which is type `{}`",
                    part.ln_no, varname, vtype)
            }
        },
        None => {},
    }

    if !fn_args::is_type_i8(&adder_part) {
        return true;
    }
    match fn_args::get_i8_value_str(&adder_part) {
        Some(val_str) => { resolved = val_str; },
        None => { return true; },
    };

    outputs::mainfn_append(&format!("   ; plus_equals__i8_i8 {} {}",
        varname, adder));
    outputs::mainfn_append(&format!("   lda {}", varname_full));
    outputs::mainfn_append(         "   clc ; clear carry");
    outputs::mainfn_append(&format!("   adc {}", resolved));
    outputs::mainfn_append(&format!("   sta {}", varname_full));
    outputs::mainfn_append("");

    return false;
}

fn as_types_i16_i8(part: LinePart) -> bool {
    let varname      = part.get_next().next;
    let varname_part = part.get_next();
    let varname_res: String;
    let adder        = varname_part.get_next().next;
    let adder_part   = varname_part.get_next();
    let adder_res: String;

    builtins::mark_as_used("plus_equals__u16_u8");

    if !varname_part.is_varname() {
        println!("ERROR: ln:{} Expected varname, got `{}`",
            part.ln_no, varname);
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
                    "WARNING: ln:{} Expected a i16 type; got `{}`, which is type `{}`",
                    part.ln_no, varname, vtype)
            }
        },
        None => {},
    }

    if !fn_args::is_type_i8(&adder_part) {
        return true;
    }
    match fn_args::get_i8_value_str(&adder_part) {
        Some(val_str) => { adder_res = val_str; },
        None => { return true; },
    };

    outputs::mainfn_append(&format!(
        "   ; plus_equals__i16_i8 {varname} {adder}"));

    outputs::mainfn_append(&format!("   lda #<{varname_res}"));
    outputs::mainfn_append(         "   sta ZP_PTR_1");
    outputs::mainfn_append(&format!("   lda #>{varname_res}"));
    outputs::mainfn_append(         "   sta ZP_PTR_1+1");

    if adder_res.starts_with("#") {
        outputs::mainfn_append(&format!("   lda {adder_res}"));
        outputs::mainfn_append(         "   jsr _plus_equals__u16_u8d");
    } else {
        outputs::mainfn_append(&format!("   lda #<{adder_res}"));
        outputs::mainfn_append(         "   sta ZP_PTR_2");
        outputs::mainfn_append(&format!("   lda #>{adder_res}"));
        outputs::mainfn_append(         "   sta ZP_PTR_2+1");
        //
        outputs::mainfn_append(         "   jsr _plus_equals__u16_u8");
    }
    outputs::mainfn_append("");

    return false;
}

fn as_types_i16_i16(part: LinePart) -> bool {
    let varname      = part.get_next().next;
    let varname_part = part.get_next();
    let varname_res: String;
    let adder        = varname_part.get_next().next;
    let adder_part   = varname_part.get_next();
    let adder_res: String;

    builtins::mark_as_used("plus_equals__u16_u16");

    if !varname_part.is_varname() {
        println!("ERROR: ln:{} Expected varname, got `{}`",
            part.ln_no, varname);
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
                    "WARNING: ln:{} Expected a i16 type; got `{}`, which is type `{}`",
                    part.ln_no, varname, vtype)
            }
        },
        None => {},
    }

    if !fn_args::is_type_i16(&adder_part) {
        return true;
    }
    match fn_args::get_i16_value_str(&adder_part) {
        Some(val_str) => { adder_res = val_str; },
        None => { return true; },
    };

    outputs::mainfn_append(&format!(
        "   ; plus_equals__i16_i16 {varname} {adder}"));

    outputs::mainfn_append(&format!("   lda #<{varname_res}"));
    outputs::mainfn_append(         "   sta ZP_PTR_1");
    outputs::mainfn_append(&format!("   lda #>{varname_res}"));
    outputs::mainfn_append(         "   sta ZP_PTR_1+1");

    if adder_res.starts_with("#") {
        outputs::mainfn_append(&format!("   lda #<{}", &adder_res[1..]));
        outputs::mainfn_append(&format!("   ldx #>{}", &adder_res[1..]));
        outputs::mainfn_append(         "   jsr _plus_equals__u16_u16d");
    } else {
        outputs::mainfn_append(&format!("   lda #<{adder_res}"));
        outputs::mainfn_append(         "   sta ZP_PTR_2");
        outputs::mainfn_append(&format!("   lda #>{adder_res}"));
        outputs::mainfn_append(         "   sta ZP_PTR_2+1");
        //
        outputs::mainfn_append(         "   jsr _plus_equals__u16_u16");
    }
    outputs::mainfn_append("");

    return false;
}


fn as_types_i24_i8(part: LinePart) -> bool {
    let varname      = part.get_next().next;
    let varname_part = part.get_next();
    let varname_res: String;
    let adder        = varname_part.get_next().next;
    let adder_part   = varname_part.get_next();
    let adder_res: String;

    builtins::mark_as_used("plus_equals__u24_u24d");

    if !varname_part.is_varname() {
        println!("ERROR: ln:{} Expected varname, got `{}`",
            part.ln_no, varname);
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
                    "WARNING: ln:{} Expected a i24 type; got `{}`, which is type `{}`",
                    part.ln_no, varname, vtype)
            }
        },
        None => {},
    }

    if !fn_args::is_type_i8(&adder_part) {
        return true;
    }
    match fn_args::get_i8_value_str(&adder_part) {
        Some(val_str) => { adder_res = val_str; },
        None => { return true; },
    };

    outputs::mainfn_append(&format!(
        "   ; plus_equals__i24_i8 {varname} {adder}"));

    outputs::mainfn_append(&format!("   lda #<{varname_res}"));
    outputs::mainfn_append(         "   sta ZP_PTR_1");
    outputs::mainfn_append(&format!("   lda #>{varname_res}"));
    outputs::mainfn_append(         "   sta ZP_PTR_1+1");
    //
    outputs::mainfn_append(&format!("   lda {adder_res}"));
    outputs::mainfn_append(         "   sta r0");
    outputs::mainfn_append(         "   lda #0");
    outputs::mainfn_append(         "   sta r0+1");
    outputs::mainfn_append(         "   sta r0+2");
    //
    outputs::mainfn_append(         "   jsr _plus_equals__u24_u24d");

    return false;
}

fn as_types_i24_i16(part: LinePart) -> bool {
    let varname      = part.get_next().next;
    let varname_part = part.get_next();
    let varname_res: String;
    let adder        = varname_part.get_next().next;
    let adder_part   = varname_part.get_next();
    let adder_res: String;

    builtins::mark_as_used("plus_equals__u24_u24d");

    if !varname_part.is_varname() {
        println!("ERROR: ln:{} Expected varname, got `{}`",
            part.ln_no, varname);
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
                    "WARNING: ln:{} Expected a i24 type; got `{}`, which is type `{}`",
                    part.ln_no, varname, vtype)
            }
        },
        None => {},
    }

    if !fn_args::is_type_i16(&adder_part) {
        return true;
    }
    match fn_args::get_i16_value_str(&adder_part) {
        Some(val_str) => { adder_res = val_str; },
        None => { return true; },
    };

    outputs::mainfn_append(&format!(
        "   ; plus_equals__i24_i16 {varname} {adder}"));

    outputs::mainfn_append(&format!("   lda #<{varname_res}"));
    outputs::mainfn_append(         "   sta ZP_PTR_1");
    outputs::mainfn_append(&format!("   lda #>{varname_res}"));
    outputs::mainfn_append(         "   sta ZP_PTR_1+1");

    if adder_res.starts_with("#") {
        outputs::mainfn_append(&format!("   lda #<{}", &adder_res[1..]));
        outputs::mainfn_append(         "   sta r0");
        outputs::mainfn_append(&format!("   ldx #>{}", &adder_res[1..]));
        outputs::mainfn_append(         "   sta r0+1");
        outputs::mainfn_append(         "   lda #0");
        outputs::mainfn_append(         "   sta r0+2");
        outputs::mainfn_append(         "   jsr _plus_equals__u24_u24d");
    } else {
        outputs::mainfn_append(&format!("   lda {adder_res}"));
        outputs::mainfn_append(         "   sta r0");
        outputs::mainfn_append(&format!("   lda {adder_res}+1"));
        outputs::mainfn_append(         "   sta r0+1");
        outputs::mainfn_append(         "   lda #0");
        outputs::mainfn_append(         "   sta r0+2");
        //
        outputs::mainfn_append(         "   jsr _plus_equals__u24_u24d");
    }
    outputs::mainfn_append("");

    return false;
}

fn as_types_i24_i24(part: LinePart) -> bool {
    let varname      = part.get_next().next;
    let varname_part = part.get_next();
    let varname_res: String;
    let adder        = varname_part.get_next().next;
    let adder_part   = varname_part.get_next();
    let adder_res: String;

    if !varname_part.is_varname() {
        println!("ERROR: ln:{} Expected varname, got `{}`",
            part.ln_no, varname);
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
                    "WARNING: ln:{} Expected a i24 type; got `{}`, which is type `{}`",
                    part.ln_no, varname, vtype)
            }
        },
        None => {},
    }

    outputs::mainfn_append(
        &format!("   ; plus_equals__i24_i24 {varname} {adder}"));

    if !fn_args::is_type_i24(&adder_part) {
        println!(
            "ERROR: ln:{} EQUALS: Expected a i24 type; got `{}` instead.",
            part.ln_no, adder);
        return true;
    }
    match fn_args::get_i24_value_str(&adder_part) {
        Some(val_str) => { adder_res = val_str; },
        None => {
            println!("ERROR: ln:{} Failed to get i24 value of `{}`",
                part.ln_no, adder_part.next);
            return true;
        },
    };

    if adder_res.starts_with("#") {
        builtins::mark_as_used("plus_equals__u24_u24d");

        let adder_val = &adder_res[1..].parse::<i64>().unwrap();
        let adder_hexstr: String = format!("{:06X}", adder_val);
        // b0 is the low byte
        let adder_hex_b0 = &adder_hexstr[4..6];
        // b1 is the med byte
        let adder_hex_b1 = &adder_hexstr[2..4];
        // b2 is the high byte
        let adder_hex_b2 = &adder_hexstr[0..2];

        outputs::mainfn_append(&format!("   lda #<{varname_res}"));
        outputs::mainfn_append(         "   sta ZP_PTR_1");
        outputs::mainfn_append(&format!("   lda #>{varname_res}"));
        outputs::mainfn_append(         "   sta ZP_PTR_1+1");
        //
        outputs::mainfn_append(&format!("   lda #${adder_hex_b0}"));
        outputs::mainfn_append(         "   sta r0");
        outputs::mainfn_append(&format!("   lda #${adder_hex_b1}"));
        outputs::mainfn_append(         "   sta r0+1");
        outputs::mainfn_append(&format!("   lda #${adder_hex_b2}"));
        outputs::mainfn_append(         "   sta r0+2");
        //
        outputs::mainfn_append(         "   jsr _plus_equals__u24_u24d");
    } else {
        builtins::mark_as_used("plus_equals__u24_u24");

        outputs::mainfn_append(&format!("   lda #<{varname_res}"));
        outputs::mainfn_append(         "   sta ZP_PTR_1");
        outputs::mainfn_append(&format!("   lda #>{varname_res}"));
        outputs::mainfn_append(         "   sta ZP_PTR_1+1");
        //
        outputs::mainfn_append(&format!("   lda #<{adder_res}"));
        outputs::mainfn_append(         "   sta ZP_PTR_2");
        outputs::mainfn_append(&format!("   lda #>{adder_res}"));
        outputs::mainfn_append(         "   sta ZP_PTR_2+1");
        //
        outputs::mainfn_append(         "   jsr _plus_equals__u24_u24");
    }
    outputs::mainfn_append("");

    return false;
}


fn as_types_u8_u8(part: LinePart) -> bool {
    let varname      = part.get_next().next;
    let varname_part = part.get_next();
    let adder        = varname_part.get_next().next;
    let adder_part   = varname_part.get_next();
    let resolved: String;

    if !varname_part.is_varname() {
        println!("ERROR: ln:{} Expected varname, got `{}`",
            part.ln_no, varname);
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
                    part.ln_no, varname, vtype)
            }
        },
        None => {},
    }

    if !fn_args::is_type_u8(&adder_part) {
        return true;
    }
    match fn_args::get_u8_value_str(&adder_part) {
        Some(val_str) => { resolved = val_str; },
        None => { return true; },
    };

    outputs::mainfn_append(&format!("   ; plus_equals__u8_u8 {} {}",
        varname, adder));
    outputs::mainfn_append(&format!("   lda {}", varname_full));
    outputs::mainfn_append(         "   clc ; clear carry");
    outputs::mainfn_append(&format!("   adc {}", resolved));
    outputs::mainfn_append(&format!("   sta {}", varname_full));
    outputs::mainfn_append("");

    return false;
}

fn as_types_ptr_u8(part: LinePart) -> bool {
    let varname      = part.get_next().next;
    let varname_part = part.get_next();
    let varname_res: String;
    let adder        = varname_part.get_next().next;
    let adder_part   = varname_part.get_next();
    let adder_res: String;

    builtins::mark_as_used("plus_equals__u16_u8");

    if !varname_part.is_varname() {
        println!("ERROR: ln:{} Expected varname, got `{}`",
            part.ln_no, varname);
        return true;
    }

    //------------------------------------------------------------------------//
    // Extract the variable name                                              //
    //------------------------------------------------------------------------//
    varname_res = get::var_fullname(&varname);
    match outputs::get_vartype(&varname_res) {
        Some(vtype) => {
            if ! (vtype == "ptr" || vtype.ends_with(":ptr")) {
                println!(
                    "WARNING: ln:{} Expected a ptr type; got `{}`, which is type `{}`",
                    part.ln_no, varname, vtype)
            }
        },
        None => {},
    }

    outputs::mainfn_append(&format!(
        "   ; plus_equals__ptr_u8 {varname} {adder}"));

    if adder_part.is_varname() {
        adder_res = get::var_fullname(&adder);

        match outputs::get_vartype(&adder_res) {
            Some(vtype) => {
                if vtype != "u8" {
                    println!(
                        "WARNING: ln:{} Expected a u8 type; got `{}`, which is type `{}`",
                        part.ln_no, adder, vtype)
                }
            },
            None => {},
        }

        outputs::mainfn_append(&format!("   lda #<{varname_res}"));
        outputs::mainfn_append(         "   sta ZP_PTR_1");
        outputs::mainfn_append(&format!("   lda #>{varname_res}"));
        outputs::mainfn_append(         "   sta ZP_PTR_1+1");
        //
        outputs::mainfn_append(&format!("   lda #<{adder_res}"));
        outputs::mainfn_append(         "   sta ZP_PTR_2");
        outputs::mainfn_append(&format!("   lda #>{adder_res}"));
        outputs::mainfn_append(         "   sta ZP_PTR_2+1");
        //
        outputs::mainfn_append(         "   jsr _plus_equals__u16_u8");

    } else {
        let adder_val = adder.parse::<i64>().unwrap();
        if adder_val <= 0xFF {

            outputs::mainfn_append(&format!("   lda #<{varname_res}"));
            outputs::mainfn_append(         "   sta ZP_PTR_1");
            outputs::mainfn_append(&format!("   lda #>{varname_res}"));
            outputs::mainfn_append(         "   sta ZP_PTR_1+1");
            //
            outputs::mainfn_append(&format!("   lda #{adder}"));
            outputs::mainfn_append(         "   jsr _plus_equals__u16_u8d");

        } else {
            println!("ERROR: ln:{} Direct add of U8 value `{}` exceeds bounds.",
                part.ln_no, adder);
            return true;
        }
    }
    outputs::mainfn_append("");

    return false;
}

fn as_types_u16_u8(part: LinePart) -> bool {
    let varname      = part.get_next().next;
    let varname_part = part.get_next();
    let varname_res: String;
    let adder        = varname_part.get_next().next;
    let adder_part   = varname_part.get_next();
    let adder_res: String;

    builtins::mark_as_used(&part.next);

    if !varname_part.is_varname() {
        println!("ERROR: ln:{} Expected varname, got `{}`",
            part.ln_no, varname);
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
                    part.ln_no, varname, vtype)
            }
        },
        None => {},
    }

    outputs::mainfn_append(&format!(
        "   ; plus_equals__u16_u8 {varname} {adder}"));

    if adder_part.is_varname() {
        adder_res = get::var_fullname(&adder);

        match outputs::get_vartype(&adder_res) {
            Some(vtype) => {
                if vtype != "u8" {
                    println!(
                        "WARNING: ln:{} Expected a u8 type; got `{}`, which is type `{}`",
                        part.ln_no, adder, vtype)
                }
            },
            None => {},
        }

        outputs::mainfn_append(&format!("   lda #<{varname_res}"));
        outputs::mainfn_append(         "   sta ZP_PTR_1");
        outputs::mainfn_append(&format!("   lda #>{varname_res}"));
        outputs::mainfn_append(         "   sta ZP_PTR_1+1");
        //
        outputs::mainfn_append(&format!("   lda #<{adder_res}"));
        outputs::mainfn_append(         "   sta ZP_PTR_2");
        outputs::mainfn_append(&format!("   lda #>{adder_res}"));
        outputs::mainfn_append(         "   sta ZP_PTR_2+1");
        //
        outputs::mainfn_append(         "   jsr _plus_equals__u16_u8");

    } else {
        let adder_val = adder.parse::<i64>().unwrap();
        if adder_val <= 0xFF {

            outputs::mainfn_append(&format!("   lda #<{varname_res}"));
            outputs::mainfn_append(         "   sta ZP_PTR_1");
            outputs::mainfn_append(&format!("   lda #>{varname_res}"));
            outputs::mainfn_append(         "   sta ZP_PTR_1+1");
            //
            outputs::mainfn_append(&format!("   lda #{adder}"));
            outputs::mainfn_append(         "   jsr _plus_equals__u16_u8d");

        } else {
            println!("ERROR: ln:{} Direct add of U8 value `{}` exceeds bounds.",
                part.ln_no, adder);
            return true;
        }
    }
    outputs::mainfn_append("");

    return false;
}

fn as_types_u16_u16(part: LinePart) -> bool {
    let varname      = part.get_next().next;
    let varname_part = part.get_next();
    let varname_res: String;
    let adder        = varname_part.get_next().next;
    let adder_part   = varname_part.get_next();
    let adder_res: String;

    builtins::mark_as_used(&part.next);

    if !varname_part.is_varname() {
        println!("ERROR: ln:{} Expected varname, got `{}`",
            part.ln_no, varname);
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
                    part.ln_no, varname, vtype)
            }
        },
        None => {},
    }

    outputs::mainfn_append(&format!(
        "   ; plus_equals__u16_u16 {varname} {adder}"));

    if adder_part.is_varname() {
        adder_res = get::var_fullname(&adder);

        match outputs::get_vartype(&adder_res) {
            Some(vtype) => {
                if vtype != "u16" {
                    println!(
                        "WARNING: ln:{} Expected a u16 type; got `{}`, which is type `{}`",
                        part.ln_no, adder, vtype)
                }
            },
            None => {},
        }

        outputs::mainfn_append(&format!("   lda #<{varname_res}"));
        outputs::mainfn_append(         "   sta ZP_PTR_1");
        outputs::mainfn_append(&format!("   lda #>{varname_res}"));
        outputs::mainfn_append(         "   sta ZP_PTR_1+1");
        //
        outputs::mainfn_append(&format!("   lda #<{adder_res}"));
        outputs::mainfn_append(         "   sta ZP_PTR_2");
        outputs::mainfn_append(&format!("   lda #>{adder_res}"));
        outputs::mainfn_append(         "   sta ZP_PTR_2+1");
        //
        outputs::mainfn_append(         "   jsr _plus_equals__u16_u16");

    } else {
        let adder_val = adder.parse::<i64>().unwrap();
        if adder_val <= 0xFF {

            outputs::mainfn_append(&format!("   lda #<{varname_res}"));
            outputs::mainfn_append(         "   sta ZP_PTR_1");
            outputs::mainfn_append(&format!("   lda #>{varname_res}"));
            outputs::mainfn_append(         "   sta ZP_PTR_1+1");
            //
            outputs::mainfn_append(&format!("   lda #{adder}"));
            outputs::mainfn_append(         "   jsr _plus_equals__u16_u8d");

        } else if adder_val <= 0xFFFF {

            outputs::mainfn_append(&format!("   lda #<{varname_res}"));
            outputs::mainfn_append(         "   sta ZP_PTR_1");
            outputs::mainfn_append(&format!("   lda #>{varname_res}"));
            outputs::mainfn_append(         "   sta ZP_PTR_1+1");
            //
            outputs::mainfn_append(&format!("   lda #<{adder}"));
            outputs::mainfn_append(&format!("   ldx #>{adder}"));
            outputs::mainfn_append(         "   jsr _plus_equals__u16_u16d");

        } else {
            println!("ERROR: ln:{} Direct add of U8 value `{}` exceeds bounds.",
                part.ln_no, adder);
            return true;
        }
    }
    outputs::mainfn_append("");

    return false;
}

fn as_types_u16ptr_u16(part: LinePart) -> bool {
    let varname      = part.get_next().next;
    let varname_part = part.get_next();
    let varname_res: String;
    let adder        = varname_part.get_next().next;
    let adder_part   = varname_part.get_next();
    let adder_res: String;

    builtins::mark_as_used(&part.next);

    if !varname_part.is_varname() {
        println!("ERROR: ln:{} Expected varname, got `{}`",
            part.ln_no, varname);
        return true;
    }

    //------------------------------------------------------------------------//
    // Extract the variable name                                              //
    //------------------------------------------------------------------------//
    varname_res = get::var_fullname(&varname);
    match outputs::get_vartype(&varname_res) {
        Some(vtype) => {
            if vtype != "u16:ptr" {
                println!(
                    "WARNING: ln:{} Expected a u16ptr type; got `{}`, which is type `{}`",
                    part.ln_no, varname, vtype)
            }
        },
        None => {},
    }

    outputs::mainfn_append(&format!(
        "   ; plus_equals__u16ptr_u16 {varname} {adder}"));

    if adder_part.is_varname() {
        adder_res = get::var_fullname(&adder);

        match outputs::get_vartype(&adder_res) {
            Some(vtype) => {
                if vtype != "u16" {
                    println!(
                        "WARNING: ln:{} Expected a u16 type; got `{}`, which is type `{}`",
                        part.ln_no, adder, vtype)
                }
            },
            None => {},
        }

        outputs::mainfn_append(&format!("   lda #<{varname_res}"));
        outputs::mainfn_append(         "   sta ZP_PTR_1");
        outputs::mainfn_append(&format!("   lda #>{varname_res}"));
        outputs::mainfn_append(         "   sta ZP_PTR_1+1");
        //
        outputs::mainfn_append(&format!("   lda #<{adder_res}"));
        outputs::mainfn_append(         "   sta ZP_PTR_2");
        outputs::mainfn_append(&format!("   lda #>{adder_res}"));
        outputs::mainfn_append(         "   sta ZP_PTR_2+1");
        //
        outputs::mainfn_append(         "   jsr _plus_equals__u16ptr_u16");

    } else {
        let adder_val = adder.parse::<i64>().unwrap();
        if adder_val <= 0xFF {

            outputs::mainfn_append(&format!("   lda #<{varname_res}"));
            outputs::mainfn_append(         "   sta ZP_PTR_1");
            outputs::mainfn_append(&format!("   lda #>{varname_res}"));
            outputs::mainfn_append(         "   sta ZP_PTR_1+1");
            //
            outputs::mainfn_append(&format!("   lda #{adder}"));
            outputs::mainfn_append(&format!("   ldx #0"));
            outputs::mainfn_append(         "   jsr _plus_equals__u16ptr_u16d");

        } else if adder_val <= 0xFFFF {

            outputs::mainfn_append(&format!("   lda #<{varname_res}"));
            outputs::mainfn_append(         "   sta ZP_PTR_1");
            outputs::mainfn_append(&format!("   lda #>{varname_res}"));
            outputs::mainfn_append(         "   sta ZP_PTR_1+1");
            //
            outputs::mainfn_append(&format!("   lda #<{adder}"));
            outputs::mainfn_append(&format!("   ldx #>{adder}"));
            outputs::mainfn_append(         "   jsr _plus_equals__u16ptr_u16d");

        } else {
            println!("ERROR: ln:{} Direct add of U8 value `{}` exceeds bounds.",
                part.ln_no, adder);
            return true;
        }
    }
    outputs::mainfn_append("");

    return false;
}

fn as_types_u24_u8(part: LinePart) -> bool {
    let varname      = part.get_next().next;
    let varname_part = part.get_next();
    let varname_res: String;
    let adder        = varname_part.get_next().next;
    let adder_part   = varname_part.get_next();
    let adder_res: String;

    builtins::mark_as_used("plus_equals__u24_u24d");

    if !varname_part.is_varname() {
        println!("ERROR: ln:{} Expected varname, got `{}`",
            part.ln_no, varname);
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
                    part.ln_no, varname, vtype)
            }
        },
        None => {},
    }

    outputs::mainfn_append(&format!(
        "   ; plus_equals__u24_u8 {varname} {adder}"));

    if !fn_args::is_type_u8(&adder_part) {
        return true;
    }
    match fn_args::get_u8_value_str(&adder_part) {
        Some(val_str) => { adder_res = val_str; },
        None => { return true; },
    };

    outputs::mainfn_append(&format!("   lda #<{varname_res}"));
    outputs::mainfn_append(         "   sta ZP_PTR_1");
    outputs::mainfn_append(&format!("   lda #>{varname_res}"));
    outputs::mainfn_append(         "   sta ZP_PTR_1+1");
    //
    outputs::mainfn_append(&format!("   lda {adder_res}"));
    outputs::mainfn_append(         "   sta r0");
    outputs::mainfn_append(         "   lda #0");
    outputs::mainfn_append(         "   sta r0+1");
    outputs::mainfn_append(         "   lda #0");
    outputs::mainfn_append(         "   sta r0+2");
    //
    outputs::mainfn_append(         "   jsr _plus_equals__u24_u24d");
    outputs::mainfn_append("");

    return false;
}

fn as_types_u24_u16(part: LinePart) -> bool {
    let varname      = part.get_next().next;
    let varname_part = part.get_next();
    let varname_res: String;
    let adder        = varname_part.get_next().next;
    let adder_part   = varname_part.get_next();
    let adder_res: String;

    builtins::mark_as_used("plus_equals__u24_u24d");

    if !varname_part.is_varname() {
        println!("ERROR: ln:{} Expected varname, got `{}`",
            part.ln_no, varname);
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
                    part.ln_no, varname, vtype)
            }
        },
        None => {},
    }

    outputs::mainfn_append(&format!(
        "   ; plus_equals__u24_u16 {varname} {adder}"));

    if !fn_args::is_type_u16(&adder_part) {
        return true;
    }
    match fn_args::get_u16_value_str(&adder_part) {
        Some(val_str) => { adder_res = val_str; },
        None => { return true; },
    };

    if adder_part.is_varname() {
        outputs::mainfn_append(&format!("   lda #<{varname_res}"));
        outputs::mainfn_append(         "   sta ZP_PTR_1");
        outputs::mainfn_append(&format!("   lda #>{varname_res}"));
        outputs::mainfn_append(         "   sta ZP_PTR_1+1");
        //
        outputs::mainfn_append(&format!("   lda {adder_res}"));
        outputs::mainfn_append(         "   sta r0");
        outputs::mainfn_append(&format!("   lda {adder_res}+1"));
        outputs::mainfn_append(         "   sta r0+1");
        outputs::mainfn_append(         "   lda #0");
        outputs::mainfn_append(         "   sta r0+2");
        //
        outputs::mainfn_append(         "   jsr _plus_equals__u24_u24d");
    } else {
        let adder_val = &adder_res[1..].parse::<i64>().unwrap();
        let adder_hexstr: String = format!("{:04X}", adder_val);
        // b0 is the low byte
        let adder_hex_b0 = &adder_hexstr[2..4];
        // b1 is the high byte
        let adder_hex_b1 = &adder_hexstr[0..2];

        outputs::mainfn_append(&format!("   lda #<{varname_res}"));
        outputs::mainfn_append(         "   sta ZP_PTR_1");
        outputs::mainfn_append(&format!("   lda #>{varname_res}"));
        outputs::mainfn_append(         "   sta ZP_PTR_1+1");
        //
        outputs::mainfn_append(&format!("   lda #${adder_hex_b0}"));
        outputs::mainfn_append(         "   sta r0");
        outputs::mainfn_append(&format!("   lda #${adder_hex_b1}"));
        outputs::mainfn_append(         "   sta r0+1");
        outputs::mainfn_append(         "   lda #0");
        outputs::mainfn_append(         "   sta r0+2");
        //
        outputs::mainfn_append(         "   jsr _plus_equals__u24_u24d");
    }
    outputs::mainfn_append("");

    return false;
}

fn as_types_u24_u24(part: LinePart) -> bool {
    let varname      = part.get_next().next;
    let varname_part = part.get_next();
    let varname_res: String;
    let adder        = varname_part.get_next().next;
    let adder_part   = varname_part.get_next();
    let adder_res: String;

    if !varname_part.is_varname() {
        println!("ERROR: ln:{} Expected varname, got `{}`",
            part.ln_no, varname);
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
                    part.ln_no, varname, vtype)
            }
        },
        None => {},
    }

    outputs::mainfn_append(
        &format!("   ; plus_equals__u24_u24 {varname} {adder}"));


    if !fn_args::is_type_u24(&adder_part) {
        println!(
            "ERROR: ln:{} EQUALS: Expected a u24 type; got `{}` instead.",
            part.ln_no, adder);
        return true;
    }
    match fn_args::get_u24_value_str(&adder_part) {
        Some(val_str) => { adder_res = val_str; },
        None => {
            println!("ERROR: ln:{} Failed to get u24 value of `{}`",
                part.ln_no, adder_part.next);
            return true;
        },
    };

    if adder_res.starts_with("#") {
        builtins::mark_as_used("plus_equals__u24_u24d");

        let adder_val = &adder_res[1..].parse::<i64>().unwrap();
        let adder_hexstr: String = format!("{:06X}", adder_val);
        // b0 is the low byte
        let adder_hex_b0 = &adder_hexstr[4..6];
        // b1 is the med byte
        let adder_hex_b1 = &adder_hexstr[2..4];
        // b2 is the high byte
        let adder_hex_b2 = &adder_hexstr[0..2];

        outputs::mainfn_append(&format!("   lda #<{varname_res}"));
        outputs::mainfn_append(         "   sta ZP_PTR_1");
        outputs::mainfn_append(&format!("   lda #>{varname_res}"));
        outputs::mainfn_append(         "   sta ZP_PTR_1+1");
        //
        outputs::mainfn_append(&format!("   lda #${adder_hex_b0}"));
        outputs::mainfn_append(         "   sta r0");
        outputs::mainfn_append(&format!("   lda #${adder_hex_b1}"));
        outputs::mainfn_append(         "   sta r0+1");
        outputs::mainfn_append(&format!("   lda #${adder_hex_b2}"));
        outputs::mainfn_append(         "   sta r0+2");
        //
        outputs::mainfn_append(         "   jsr _plus_equals__u24_u24d");
    } else {
        builtins::mark_as_used("plus_equals__u24_u24");

        outputs::mainfn_append(&format!("   lda #<{varname_res}"));
        outputs::mainfn_append(         "   sta ZP_PTR_1");
        outputs::mainfn_append(&format!("   lda #>{varname_res}"));
        outputs::mainfn_append(         "   sta ZP_PTR_1+1");
        //
        outputs::mainfn_append(&format!("   lda #<{adder_res}"));
        outputs::mainfn_append(         "   sta ZP_PTR_2");
        outputs::mainfn_append(&format!("   lda #>{adder_res}"));
        outputs::mainfn_append(         "   sta ZP_PTR_2+1");
        //
        outputs::mainfn_append(         "   jsr _plus_equals__u24_u24");
    }
    outputs::mainfn_append("");

    return false;
}

pub fn now(part: LinePart) -> bool {

    match &part.next[..] {
        "plus_equals__i8_i8" => {
            return as_types_i8_i8(part);
        },
        //--------------------------------------------------------------------//
        "plus_equals__i16_i8" => {
            return as_types_i16_i8(part);
        },
        "plus_equals__i16_i16" => {
            return as_types_i16_i16(part);
        },
        //--------------------------------------------------------------------//
        "plus_equals__i24_i8" => {
            return as_types_i24_i8(part);
        },
        "plus_equals__i24_i16" => {
            return as_types_i24_i16(part);
        },
        "plus_equals__i24_i24" => {
            return as_types_i24_i24(part);
        },
        //--------------------------------------------------------------------//
        "plus_equals__u8_u8" => {
            return as_types_u8_u8(part);
        },
        "plus_equals__ptr_u8" => {
            return as_types_ptr_u8(part);
        },
        //--------------------------------------------------------------------//
        "plus_equals__u16_u8" => {
            return as_types_u16_u8(part);
        },
        "plus_equals__u16_u16" => {
            return as_types_u16_u16(part);
        },
        "plus_equals__u16ptr_u16" => {
            return as_types_u16ptr_u16(part);
        },
        //--------------------------------------------------------------------//
        "plus_equals__u24_u8" => {
            return as_types_u24_u8(part);
        },
        "plus_equals__u24_u16" => {
            return as_types_u24_u16(part);
        },
        "plus_equals__u24_u24" => {
            return as_types_u24_u24(part);
        },
        //--------------------------------------------------------------------//
        _ => {
            println!(
                "ERROR: ln:{} Unhandled builtin function variant `{}`.",
                part.ln_no, part.next);
            return true;
        },
    }
}
