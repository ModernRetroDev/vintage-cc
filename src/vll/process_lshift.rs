use crate::vll::builtins;
use crate::vll::fn_args;
use crate::vll::get;
use crate::vll::outputs;

use crate::vll::line_part::LinePart;

fn as_type_i8(part: LinePart) -> bool {
    let varname = part.get_next().next;
    let varname_part = part.get_next();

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
    let varname_res = get::var_fullname(&varname);
    match outputs::get_vartype(&varname_res) {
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

    outputs::mainfn_append(&format!("   ; lshift__i8 {varname}"));
    outputs::mainfn_append(&format!("   lda {varname_res}"));
    outputs::mainfn_append("   asl");
    outputs::mainfn_append(&format!("   sta {varname_res}"));
    outputs::mainfn_append("");

    return false;
}

fn as_type_i8_n(part: LinePart) -> bool {
    let varname = part.get_next().next;
    let varname_part = part.get_next();
    let shift_part = varname_part.get_next();
    let resolved: String;

    builtins::mark_as_used("lshift__u8_n");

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
    let varname_res = get::var_fullname(&varname);
    match outputs::get_vartype(&varname_res) {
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

    if !fn_args::is_type_i8(&shift_part) {
        return true;
    }
    match fn_args::get_i8_value_str(&shift_part) {
        Some(val_str) => {
            resolved = val_str;
        }
        None => {
            return true;
        }
    };

    outputs::mainfn_append(&format!("   ; lshift__i8_n {varname}"));
    outputs::mainfn_append(&format!("   lda {varname_res}"));
    outputs::mainfn_append(&format!("   ldx {resolved}"));
    outputs::mainfn_append(&format!("   jsr _lshift__u8_n"));
    outputs::mainfn_append(&format!("   sta {varname_res}"));
    outputs::mainfn_append("");

    return false;
}

fn as_type_i16(part: LinePart) -> bool {
    let varname = part.get_next().next;
    let varname_part = part.get_next();
    let varname_res: String;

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

    outputs::mainfn_append(&format!("   ; lshift__i16 {varname}"));
    outputs::mainfn_append(&format!("   lda {varname_res}"));
    outputs::mainfn_append("   asl");
    outputs::mainfn_append(&format!("   sta {varname_res}"));
    outputs::mainfn_append(&format!("   lda {varname_res}+1"));
    outputs::mainfn_append("   rol");
    outputs::mainfn_append(&format!("   sta {varname_res}+1"));
    outputs::mainfn_append("");

    return false;
}

fn as_type_i16_n(part: LinePart) -> bool {
    let varname = part.get_next().next;
    let varname_part = part.get_next();
    let varname_res: String;
    let shift = varname_part.get_next().next;
    let shift_part = varname_part.get_next();
    let shift_res: String;

    builtins::mark_as_used("lshift__u16_n");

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

    if !fn_args::is_type_i16(&shift_part) {
        return true;
    }
    match fn_args::get_i16_value_str(&shift_part) {
        Some(val_str) => {
            shift_res = val_str;
        }
        None => {
            return true;
        }
    };

    outputs::mainfn_append(&format!("   ; lshift__i16_n {varname} {shift}"));
    //
    outputs::mainfn_append(&format!("   lda #<{varname_res}"));
    outputs::mainfn_append("   sta ZP_PTR_1");
    outputs::mainfn_append(&format!("   lda #>{varname_res}"));
    outputs::mainfn_append("   sta ZP_PTR_1+1");

    if shift_res.starts_with("#") {
        outputs::mainfn_append(&format!("   lda #<{}", &shift_res[1..]));
        outputs::mainfn_append("   sta r0");
        outputs::mainfn_append(&format!("   lda #>{}", &shift_res[1..]));
        outputs::mainfn_append("   sta r0+1");
        //
        outputs::mainfn_append(&format!("   lda #<r0"));
        outputs::mainfn_append("   sta ZP_PTR_2");
        outputs::mainfn_append(&format!("   lda #>r0"));
        outputs::mainfn_append("   sta ZP_PTR_2+1");
    } else {
        outputs::mainfn_append(&format!("   lda #<{shift_res}"));
        outputs::mainfn_append("   sta ZP_PTR_2");
        outputs::mainfn_append(&format!("   lda #>{shift_res}"));
        outputs::mainfn_append("   sta ZP_PTR_2+1");
    }

    outputs::mainfn_append("   jsr _lshift__u16_n");
    outputs::mainfn_append("");

    return false;
}

fn as_type_i24(part: LinePart) -> bool {
    let varname = part.get_next().next;
    let varname_part = part.get_next();
    let varname_res: String;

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

    outputs::mainfn_append(&format!("   ; lshift__i24 {varname}"));
    outputs::mainfn_append(&format!("   lda {varname_res}"));
    outputs::mainfn_append("   asl");
    outputs::mainfn_append(&format!("   sta {varname_res}"));
    outputs::mainfn_append(&format!("   lda {varname_res}+1"));
    outputs::mainfn_append("   rol");
    outputs::mainfn_append(&format!("   sta {varname_res}+1"));
    outputs::mainfn_append(&format!("   lda {varname_res}+2"));
    outputs::mainfn_append("   rol");
    outputs::mainfn_append(&format!("   sta {varname_res}+2"));
    outputs::mainfn_append("");

    return false;
}

fn as_type_i24_n(part: LinePart) -> bool {
    let varname = part.get_next().next;
    let varname_part = part.get_next();
    let varname_res: String;
    let shift = varname_part.get_next().next;
    let shift_part = varname_part.get_next();
    let shift_res: String;

    builtins::mark_as_used("lshift__u24_n");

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

    if !fn_args::is_type_i24(&shift_part) {
        println!(
            "ERROR: ln:{} Expected an i24 type; got `{}` instead.",
            part.ln_no, shift
        );
        return true;
    }
    match fn_args::get_i24_value_str(&shift_part) {
        Some(val_str) => {
            shift_res = val_str;
        }
        None => {
            println!(
                "ERROR: ln:{} Failed to get i24 value of `{}`",
                part.ln_no, shift_part.next
            );
            return true;
        }
    };

    outputs::mainfn_append(&format!("   ; lshift__i24_n {varname} {shift}"));
    //
    outputs::mainfn_append(&format!("   lda #<{varname_res}"));
    outputs::mainfn_append("   sta ZP_PTR_1");
    outputs::mainfn_append(&format!("   lda #>{varname_res}"));
    outputs::mainfn_append("   sta ZP_PTR_1+1");

    if shift_res.starts_with("#") {
        let shift_val = &shift_res[1..].parse::<i64>().unwrap();
        let shift_hexstr: String = format!("{:06X}", shift_val);
        // b0 is the low byte
        let shift_hex_b0 = &shift_hexstr[4..6];
        // b1 is the med byte
        let shift_hex_b1 = &shift_hexstr[2..4];
        // b2 is the high byte
        let shift_hex_b2 = &shift_hexstr[0..2];

        outputs::mainfn_append(&format!("   lda #${shift_hex_b0}"));
        outputs::mainfn_append("   sta r0");
        outputs::mainfn_append(&format!("   lda #${shift_hex_b1}"));
        outputs::mainfn_append("   sta r0+1");
        outputs::mainfn_append(&format!("   lda #${shift_hex_b2}"));
        outputs::mainfn_append("   sta r0+2");
        //
        outputs::mainfn_append(&format!("   lda #<r0"));
        outputs::mainfn_append("   sta ZP_PTR_2");
        outputs::mainfn_append(&format!("   lda #>r0"));
        outputs::mainfn_append("   sta ZP_PTR_2+1");
    } else {
        outputs::mainfn_append(&format!("   lda #<{shift_res}"));
        outputs::mainfn_append("   sta ZP_PTR_2");
        outputs::mainfn_append(&format!("   lda #>{shift_res}"));
        outputs::mainfn_append("   sta ZP_PTR_2+1");
    }
    outputs::mainfn_append("   jsr _lshift__u24_n");
    outputs::mainfn_append("");

    return false;
}

fn as_type_u8(part: LinePart) -> bool {
    let varname = part.get_next().next;
    let varname_part = part.get_next();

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
    let varname_res = get::var_fullname(&varname);
    match outputs::get_vartype(&varname_res) {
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

    outputs::mainfn_append(&format!("   ; lshift__u8 {varname}"));
    outputs::mainfn_append(&format!("   lda {varname_res}"));
    outputs::mainfn_append("   asl");
    outputs::mainfn_append(&format!("   sta {varname_res}"));
    outputs::mainfn_append("");

    return false;
}

fn as_type_u8_n(part: LinePart) -> bool {
    let varname = part.get_next().next;
    let varname_part = part.get_next();
    let shift_part = varname_part.get_next();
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
    let varname_res = get::var_fullname(&varname);
    match outputs::get_vartype(&varname_res) {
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

    if !fn_args::is_type_u8(&shift_part) {
        return true;
    }
    match fn_args::get_u8_value_str(&shift_part) {
        Some(val_str) => {
            resolved = val_str;
        }
        None => {
            return true;
        }
    };

    outputs::mainfn_append(&format!("   ; lshift__u8_n {varname}"));
    outputs::mainfn_append(&format!("   lda {varname_res}"));
    outputs::mainfn_append(&format!("   ldx {resolved}"));
    outputs::mainfn_append(&format!("   jsr _lshift__u8_n"));
    outputs::mainfn_append(&format!("   sta {varname_res}"));
    outputs::mainfn_append("");

    return false;
}

fn as_type_u16(part: LinePart) -> bool {
    let varname = part.get_next().next;
    let varname_part = part.get_next();
    let varname_res: String;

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

    outputs::mainfn_append(&format!("   ; lshift__u16 {varname}"));
    outputs::mainfn_append(&format!("   lda {varname_res}"));
    outputs::mainfn_append("   asl");
    outputs::mainfn_append(&format!("   sta {varname_res}"));
    outputs::mainfn_append(&format!("   lda {varname_res}+1"));
    outputs::mainfn_append("   rol");
    outputs::mainfn_append(&format!("   sta {varname_res}+1"));
    outputs::mainfn_append("");

    return false;
}

fn as_type_u16_n(part: LinePart) -> bool {
    let varname = part.get_next().next;
    let varname_part = part.get_next();
    let varname_res: String;
    let shift = varname_part.get_next().next;
    let shift_part = varname_part.get_next();
    let shift_res: String;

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

    outputs::mainfn_append(&format!("   ; lshift__u16_n {varname} {shift}"));

    if shift_part.is_varname() {
        shift_res = get::var_fullname(&shift);
        // we will only ever take the low byte from whatever variable

        outputs::mainfn_append(&format!("   lda #<{varname_res}"));
        outputs::mainfn_append("   sta ZP_PTR_1");
        outputs::mainfn_append(&format!("   lda #>{varname_res}"));
        outputs::mainfn_append("   sta ZP_PTR_1+1");
        //
        outputs::mainfn_append(&format!("   lda #<{shift_res}"));
        outputs::mainfn_append("   sta ZP_PTR_2");
        outputs::mainfn_append(&format!("   lda #>{shift_res}"));
        outputs::mainfn_append("   sta ZP_PTR_2+1");
        //
        outputs::mainfn_append(&format!("   ldy #0"));
        outputs::mainfn_append(&format!("   lda (ZP_PTR_2),y"));
        outputs::mainfn_append(&format!("   tax"));
        //
        outputs::mainfn_append("   jsr _lshift__u16_n");
    } else {
        let shift_val = shift.parse::<i64>().unwrap();
        if shift_val <= 0xFF {
            outputs::mainfn_append(&format!("   lda #<{varname_res}"));
            outputs::mainfn_append("   sta ZP_PTR_1");
            outputs::mainfn_append(&format!("   lda #>{varname_res}"));
            outputs::mainfn_append("   sta ZP_PTR_1+1");
            //
            outputs::mainfn_append(&format!("   ldx #{shift}"));
            outputs::mainfn_append("   jsr _lshift__u16_n");
        } else {
            println!(
                "ERROR: ln:{} Direct shift of U8 value `{}` exceeds bounds.",
                part.ln_no, shift
            );
            return true;
        }
    }
    outputs::mainfn_append("");

    return false;
}

fn as_type_u24(part: LinePart) -> bool {
    let varname = part.get_next().next;
    let varname_part = part.get_next();
    let varname_res: String;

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

    outputs::mainfn_append(&format!("   ; lshift__u24 {varname}"));
    outputs::mainfn_append(&format!("   lda {varname_res}"));
    outputs::mainfn_append("   asl");
    outputs::mainfn_append(&format!("   sta {varname_res}"));
    outputs::mainfn_append(&format!("   lda {varname_res}+1"));
    outputs::mainfn_append("   rol");
    outputs::mainfn_append(&format!("   sta {varname_res}+1"));
    outputs::mainfn_append(&format!("   lda {varname_res}+2"));
    outputs::mainfn_append("   rol");
    outputs::mainfn_append(&format!("   sta {varname_res}+2"));
    outputs::mainfn_append("");

    return false;
}

fn as_type_u24_n(part: LinePart) -> bool {
    let varname = part.get_next().next;
    let varname_part = part.get_next();
    let varname_res: String;
    let shift = varname_part.get_next().next;
    let shift_part = varname_part.get_next();
    let shift_res: String;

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

    outputs::mainfn_append(&format!("   ; lshift__u24_n {varname} {shift}"));

    if shift_part.is_varname() {
        shift_res = get::var_fullname(&shift);
        // we will only ever take the low byte from whatever variable

        outputs::mainfn_append(&format!("   lda #<{varname_res}"));
        outputs::mainfn_append("   sta ZP_PTR_1");
        outputs::mainfn_append(&format!("   lda #>{varname_res}"));
        outputs::mainfn_append("   sta ZP_PTR_1+1");
        //
        outputs::mainfn_append(&format!("   lda #<{shift_res}"));
        outputs::mainfn_append("   sta ZP_PTR_2");
        outputs::mainfn_append(&format!("   lda #>{shift_res}"));
        outputs::mainfn_append("   sta ZP_PTR_2+1");
        //
        outputs::mainfn_append(&format!("   ldy #0"));
        outputs::mainfn_append(&format!("   lda (ZP_PTR_2),y"));
        outputs::mainfn_append(&format!("   tax"));
        //
        outputs::mainfn_append("   jsr _lshift__u24_n");
    } else {
        let shift_val = shift.parse::<i64>().unwrap();
        if shift_val <= 0xFF {
            outputs::mainfn_append(&format!("   lda #<{varname_res}"));
            outputs::mainfn_append("   sta ZP_PTR_1");
            outputs::mainfn_append(&format!("   lda #>{varname_res}"));
            outputs::mainfn_append("   sta ZP_PTR_1+1");
            //
            outputs::mainfn_append(&format!("   ldx #{shift}"));
            outputs::mainfn_append("   jsr _lshift__u24_n");
        } else {
            println!(
                "ERROR: ln:{} Direct shift of U8 value `{}` exceeds bounds.",
                part.ln_no, shift
            );
            return true;
        }
    }
    outputs::mainfn_append("");

    return false;
}

pub fn now(part: LinePart) -> bool {
    match &part.next[..] {
        "lshift__i8" => return as_type_i8(part),
        "lshift__i8_n" => return as_type_i8_n(part),
        "lshift__i16" => return as_type_i16(part),
        "lshift__i16_n" => return as_type_i16_n(part),
        "lshift__i24" => return as_type_i24(part),
        "lshift__i24_n" => return as_type_i24_n(part),
        //
        "lshift__u8" => return as_type_u8(part),
        "lshift__u8_n" => return as_type_u8_n(part),
        "lshift__u16" => return as_type_u16(part),
        "lshift__u16_n" => return as_type_u16_n(part),
        "lshift__u24" => return as_type_u24(part),
        "lshift__u24_n" => return as_type_u24_n(part),
        _ => {
            println!(
                "ERROR: ln:{} Unhandled builtin function variant `{}`.",
                part.ln_no, part.next
            );
            return true;
        }
    }
}
