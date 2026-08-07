use crate::vll::builtins;
use crate::vll::fn_args;
use crate::vll::get;
use crate::vll::outputs;

use crate::vll::line_part::LinePart;

fn as_type_bool(part: LinePart) -> bool {
    let value = part.get_next().next;
    let value_part = part.get_next();
    let resolved: String;

    builtins::mark_as_used(&part.next);

    if value_part.is_varname() {
        resolved = get::var_fullname(&value);
    } else {
        resolved = format!("#{}", value);
    }

    outputs::mainfn_append(&format!("   ; print__bool {}", value));
    outputs::mainfn_append(&format!("   lda {}", resolved));
    outputs::mainfn_append("   jsr _print__bool");
    outputs::mainfn_append("");

    return false;
}

fn as_type_char(part: LinePart) -> bool {
    let value = part.get_next().next;
    let value_part = part.get_next();
    let resolved: String;

    builtins::mark_as_used(&part.next);

    if value_part.is_varname() {
        resolved = get::var_fullname(&value);
    } else {
        let achar = part.get_next_char();
        match achar {
            Some(achar) => {
                resolved = format!("#${:02X}", achar);
            }
            None => {
                println!("ERROR: malformed char on LN {}", part.ln_no);
                return true;
            }
        }
    }

    outputs::mainfn_append(&format!("   ; print__char {}", value));
    outputs::mainfn_append(&format!("   lda {}", resolved));
    outputs::mainfn_append("   jsr _print__char");
    outputs::mainfn_append("");

    return false;
}

fn as_type_endl(part: LinePart) -> bool {
    builtins::mark_as_used(&part.next);

    outputs::mainfn_append("   ; print__endl");
    outputs::mainfn_append("   jsr _print__endl");
    outputs::mainfn_append("");

    return false;
}

fn as_type_str(part: LinePart) -> bool {
    let value = part.get_next().next;
    let value_part = part.get_next();
    let value_str: String;
    let resolved: String;

    builtins::mark_as_used(&part.next);

    if value_part.is_varname() {
        // we are referencing a variable... resolve name
        value_str = part.get_next().next;
        resolved = get::var_fullname(&value);
    } else {
        println!(
            "ERROR: ln:{} `print__str` should only be used on variables",
            part.ln_no
        );
        return true;
    }

    outputs::mainfn_append(&format!("   ; print__str {}", value_str));
    outputs::mainfn_append(&format!("   lda #<{}", resolved));
    outputs::mainfn_append("   sta ZP_PTR_1");
    outputs::mainfn_append(&format!("   lda #>{}", resolved));
    outputs::mainfn_append("   sta ZP_PTR_1+1");
    outputs::mainfn_append("   jsr _print__str");
    outputs::mainfn_append("");

    return false;
}

fn as_type_str8(part: LinePart) -> bool {
    let value = part.get_next().next;
    let value_part = part.get_next();
    let value_str: String;
    let resolved: String;
    let mut str_bytes: Vec<u8> = Vec::new();

    builtins::mark_as_used(&part.next);

    if value_part.is_varname() {
        // we are referencing a variable... resolve name
        value_str = part.get_next().next;
        resolved = get::var_fullname(&value);
    } else {
        // else; we need to make and store this str8 data
        match part.get_next_str() {
            Some(next_part) => {
                value_str = next_part.next;
            }
            None => {
                println!("ERROR: malformed string on LN {}", part.ln_no);
                return true;
            }
        }

        let stop = value_str.len() - 1;
        let str_data = &value_str[1..stop];
        for byte in str_data.bytes() {
            str_bytes.push(byte);
        }

        // Check if it is possible to de-duplicate a string literal.
        match outputs::get_str8_literal_varname(&str_bytes) {
            Some(res) => resolved = res,
            None => {
                resolved = get::unique_str8_varname();

                outputs::set_var_index(&resolved);
                outputs::varnames_append(&resolved);
                outputs::vartypes_append("str8");

                outputs::varvalues_append(str_bytes);
            }
        };
    }

    outputs::mainfn_append(&format!("   ; print__str8 {}", value_str));
    outputs::mainfn_append(&format!("   lda #<{}", resolved));
    outputs::mainfn_append("   sta ZP_PTR_1");
    outputs::mainfn_append(&format!("   lda #>{}", resolved));
    outputs::mainfn_append("   sta ZP_PTR_1+1");
    outputs::mainfn_append("   jsr _print__str8");
    outputs::mainfn_append("");

    return false;
}

fn as_type_str16(part: LinePart) -> bool {
    let value = part.get_next().next;
    let value_part = part.get_next();
    let value_str: String;
    let resolved: String;
    let mut str_bytes: Vec<u8> = Vec::new();

    builtins::mark_as_used(&part.next);

    if value_part.is_varname() {
        // we are referencing a variable... resolve name
        value_str = part.get_next().next;
        resolved = get::var_fullname(&value);
    } else {
        // else; we need to make and store this str8 data
        match part.get_next_str() {
            Some(next_part) => {
                value_str = next_part.next;
            }
            None => {
                println!("ERROR: malformed string on LN {}", part.ln_no);
                return true;
            }
        }
        resolved = get::unique_str8_varname();

        outputs::set_var_index(&resolved);
        outputs::varnames_append(&resolved);
        outputs::vartypes_append("str8");

        let stop = value_str.len() - 1;
        let str_data = &value_str[1..stop];
        for byte in str_data.bytes() {
            str_bytes.push(byte);
        }

        outputs::varvalues_append(str_bytes);
    }

    outputs::mainfn_append(&format!("   ; print__str16 {}", value_str));
    outputs::mainfn_append(&format!("   lda #<{}", resolved));
    outputs::mainfn_append("   sta ZP_PTR_1");
    outputs::mainfn_append(&format!("   lda #>{}", resolved));
    outputs::mainfn_append("   sta ZP_PTR_1+1");
    outputs::mainfn_append("   jsr _print__str16");
    outputs::mainfn_append("");

    return false;
}

fn as_type_i8(part: LinePart) -> bool {
    let value = part.get_next().next;
    let value_part = part.get_next();
    let resolved: String;

    builtins::mark_as_used(&part.next);

    if !fn_args::is_type_i8(&value_part) {
        println!(
            "ERROR: ln:{} Expected a i8 type; got `{}`",
            part.ln_no, value_part.next
        );
        return true;
    }
    match fn_args::get_i8_value_str(&value_part) {
        Some(val_str) => {
            resolved = val_str;
        }
        None => {
            println!(
                "ERROR: ln:{} Failed to get i8 value of `{}`",
                part.ln_no, value_part.next
            );
            return true;
        }
    };

    outputs::mainfn_append(&format!("   ; print__i8 {}", value));
    outputs::mainfn_append(&format!("   lda {}", resolved));
    outputs::mainfn_append("   jsr _print__i8");
    outputs::mainfn_append("");

    return false;
}

fn as_type_i8_b(part: LinePart) -> bool {
    let value = part.get_next().next;
    let value_part = part.get_next();
    let resolved: String;

    builtins::mark_as_used("print__u8_b");

    if !fn_args::is_type_i8(&value_part) {
        println!(
            "ERROR: ln:{} Expected a i8 type; got `{}`",
            part.ln_no, value_part.next
        );
        return true;
    }
    match fn_args::get_i8_value_str(&value_part) {
        Some(val_str) => {
            resolved = val_str;
        }
        None => {
            println!(
                "ERROR: ln:{} Failed to get i8 value of `{}`",
                part.ln_no, value_part.next
            );
            return true;
        }
    };

    outputs::mainfn_append(&format!("   ; print__i8_b {}", value));
    outputs::mainfn_append(&format!("   lda {}", resolved));
    outputs::mainfn_append("   jsr _print__u8_b");
    outputs::mainfn_append("");

    return false;
}

fn as_type_i8ptr(part: LinePart) -> bool {
    let value = part.get_next().next;
    let value_part = part.get_next();
    let resolved: String;

    builtins::mark_as_used("print__i8");

    if !fn_args::is_type_i8ptr(&value_part) {
        println!(
            "ERROR: ln:{} Expected a i8ptr type; got `{}`",
            part.ln_no, value_part.next
        );
        return true;
    }
    match fn_args::get_i8ptr_str(&value_part) {
        Some(val_str) => {
            resolved = val_str;
        }
        None => {
            println!(
                "ERROR: ln:{} Failed to get i8 value of `{}`",
                part.ln_no, value_part.next
            );
            return true;
        }
    };

    outputs::mainfn_append(&format!("   ; print__i8ptr {}", value));
    outputs::mainfn_append(&format!("   lda {resolved}"));
    outputs::mainfn_append(&format!("   sta ZP_PTR_1"));
    outputs::mainfn_append(&format!("   lda {resolved}+1"));
    outputs::mainfn_append(&format!("   sta ZP_PTR_1+1"));
    outputs::mainfn_append(&format!("   ldy #0"));
    outputs::mainfn_append(&format!("   lda (ZP_PTR_1),y"));
    outputs::mainfn_append("   jsr _print__i8");
    outputs::mainfn_append("");

    return false;
}

fn as_type_i8ptr_b(part: LinePart) -> bool {
    let value = part.get_next().next;
    let value_part = part.get_next();
    let resolved: String;

    builtins::mark_as_used("print__u8_b");

    if !fn_args::is_type_i8ptr(&value_part) {
        println!(
            "ERROR: ln:{} Expected a i8ptr type; got `{}`",
            part.ln_no, value_part.next
        );
        return true;
    }
    match fn_args::get_i8ptr_str(&value_part) {
        Some(val_str) => {
            resolved = val_str;
        }
        None => {
            println!(
                "ERROR: ln:{} Failed to get i8 value of `{}`",
                part.ln_no, value_part.next
            );
            return true;
        }
    };

    outputs::mainfn_append(&format!("   ; print__i8ptr_b {}", value));
    outputs::mainfn_append(&format!("   lda {resolved}"));
    outputs::mainfn_append(&format!("   sta ZP_PTR_1"));
    outputs::mainfn_append(&format!("   lda {resolved}+1"));
    outputs::mainfn_append(&format!("   sta ZP_PTR_1+1"));
    outputs::mainfn_append(&format!("   ldy #0"));
    outputs::mainfn_append(&format!("   lda (ZP_PTR_1),y"));
    outputs::mainfn_append("   jsr _print__u8_b");
    outputs::mainfn_append("");

    return false;
}

fn as_type_i16(part: LinePart) -> bool {
    let value = part.get_next().next;
    let value_part = part.get_next();
    let resolved: String;

    builtins::mark_as_used(&part.next);

    if !fn_args::is_type_i16(&value_part) {
        println!(
            "ERROR: ln:{} Expected a i16 type; got `{}`",
            part.ln_no, value_part.next
        );
        return true;
    }
    if !value_part.is_varname() {
        println!("ERROR/TODO: Non variable i16 print on LN {}", part.ln_no);
        return true;
    }
    match fn_args::get_i16_value_str(&value_part) {
        Some(val_str) => {
            resolved = val_str;
        }
        None => {
            println!(
                "ERROR: ln:{} Failed to get i8 value of `{}`",
                part.ln_no, value_part.next
            );
            return true;
        }
    };

    outputs::mainfn_append(&format!("   ; print__i16 {}", value));
    outputs::mainfn_append(&format!("   ldx {resolved}"));
    outputs::mainfn_append(&format!("   ldy {resolved}+1"));
    outputs::mainfn_append("   jsr _print__i16");
    outputs::mainfn_append("");

    return false;
}

fn as_type_i16_b(part: LinePart) -> bool {
    let value = part.get_next().next;
    let value_part = part.get_next();
    let resolved: String;

    builtins::mark_as_used("print__u16_b");

    if value_part.is_varname() {
        resolved = get::var_fullname(&value);
    } else {
        println!("ERROR/TODO: Non variable i16 print on LN {}", part.ln_no);
        return true;
    }

    outputs::mainfn_append(&format!("   ; print__i16_b {}", value));
    outputs::mainfn_append(&format!("   ldx {resolved}"));
    outputs::mainfn_append(&format!("   ldy {resolved}+1"));
    outputs::mainfn_append("   jsr _print__u16_b");
    outputs::mainfn_append("");

    return false;
}

fn as_type_i16ptr(part: LinePart) -> bool {
    let value = part.get_next().next;
    let value_part = part.get_next();
    let resolved: String;

    builtins::mark_as_used("print__i16");

    if !fn_args::is_type_i16ptr(&value_part) {
        println!(
            "ERROR: ln:{} Expected a i16ptr type; got `{}`",
            part.ln_no, value_part.next
        );
        return true;
    }
    match fn_args::get_i16ptr_str(&value_part) {
        Some(val_str) => {
            resolved = val_str;
        }
        None => {
            println!(
                "ERROR: ln:{} Failed to get i16ptr value of `{}`",
                part.ln_no, value_part.next
            );
            return true;
        }
    };

    outputs::mainfn_append(&format!("   ; print__i16ptr {}", value));
    outputs::mainfn_append(&format!("   lda {resolved}"));
    outputs::mainfn_append(&format!("   sta ZP_PTR_1"));
    outputs::mainfn_append(&format!("   lda {resolved}+1"));
    outputs::mainfn_append(&format!("   sta ZP_PTR_1+1"));
    outputs::mainfn_append(&format!("   ldy #0"));
    outputs::mainfn_append(&format!("   lda (ZP_PTR_1),y"));
    outputs::mainfn_append(&format!("   tax"));
    outputs::mainfn_append(&format!("   iny"));
    outputs::mainfn_append(&format!("   lda (ZP_PTR_1),y"));
    outputs::mainfn_append(&format!("   tay"));
    outputs::mainfn_append("   jsr _print__i16");
    outputs::mainfn_append("");

    return false;
}

fn as_type_i16ptr_b(part: LinePart) -> bool {
    let value = part.get_next().next;
    let value_part = part.get_next();
    let resolved: String;

    builtins::mark_as_used("print__u16_b");

    if !fn_args::is_type_i16ptr(&value_part) {
        println!(
            "ERROR: ln:{} Expected a i16ptr type; got `{}`",
            part.ln_no, value_part.next
        );
        return true;
    }
    match fn_args::get_i16ptr_str(&value_part) {
        Some(val_str) => {
            resolved = val_str;
        }
        None => {
            println!(
                "ERROR: ln:{} Failed to get i16ptr value of `{}`",
                part.ln_no, value_part.next
            );
            return true;
        }
    };

    outputs::mainfn_append(&format!("   ; print__i16ptr_b {}", value));
    outputs::mainfn_append(&format!("   lda {resolved}"));
    outputs::mainfn_append(&format!("   sta ZP_PTR_1"));
    outputs::mainfn_append(&format!("   lda {resolved}+1"));
    outputs::mainfn_append(&format!("   sta ZP_PTR_1+1"));
    outputs::mainfn_append(&format!("   ldy #0"));
    outputs::mainfn_append(&format!("   lda (ZP_PTR_1),y"));
    outputs::mainfn_append(&format!("   tax"));
    outputs::mainfn_append(&format!("   iny"));
    outputs::mainfn_append(&format!("   lda (ZP_PTR_1),y"));
    outputs::mainfn_append(&format!("   tay"));
    outputs::mainfn_append("   jsr _print__u16_b");
    outputs::mainfn_append("");

    return false;
}

fn as_type_i24(part: LinePart) -> bool {
    let value = part.get_next().next;
    let value_part = part.get_next();
    let resolved: String;

    builtins::mark_as_used(&part.next);

    if !fn_args::is_type_i24(&value_part) {
        println!(
            "ERROR: ln:{} Expected a i24 type; got `{}`",
            part.ln_no, value_part.next
        );
        return true;
    }
    if !value_part.is_varname() {
        println!("ERROR/TODO: Non variable i24 print on LN {}", part.ln_no);
        return true;
    }
    match fn_args::get_i24_value_str(&value_part) {
        Some(val_str) => {
            resolved = val_str;
        }
        None => {
            println!(
                "ERROR: ln:{} Failed to get i8 value of `{}`",
                part.ln_no, value_part.next
            );
            return true;
        }
    };

    outputs::mainfn_append(&format!("   ; print__i24 {}", value));
    outputs::mainfn_append(&format!("   ldx {resolved}"));
    outputs::mainfn_append(&format!("   ldy {resolved}+1"));
    outputs::mainfn_append(&format!("   lda {resolved}+2"));
    outputs::mainfn_append("   jsr _print__i24");
    outputs::mainfn_append("");

    return false;
}

fn as_type_i24_b(part: LinePart) -> bool {
    let value = part.get_next().next;
    let value_part = part.get_next();
    let resolved: String;

    builtins::mark_as_used("print__u24_b");

    if !fn_args::is_type_i24(&value_part) {
        println!(
            "ERROR: ln:{} Expected a i24 type; got `{}`",
            part.ln_no, value_part.next
        );
        return true;
    }
    if !value_part.is_varname() {
        println!("ERROR/TODO: Non variable i24 print on LN {}", part.ln_no);
        return true;
    }
    match fn_args::get_i24_value_str(&value_part) {
        Some(val_str) => {
            resolved = val_str;
        }
        None => {
            println!(
                "ERROR: ln:{} Failed to get i8 value of `{}`",
                part.ln_no, value_part.next
            );
            return true;
        }
    };

    outputs::mainfn_append(&format!("   ; print__i24_b {}", value));
    outputs::mainfn_append(&format!("   ldx {resolved}"));
    outputs::mainfn_append(&format!("   ldy {resolved}+1"));
    outputs::mainfn_append(&format!("   lda {resolved}+2"));
    outputs::mainfn_append("   jsr _print__u24_b");
    outputs::mainfn_append("");

    return false;
}

fn as_type_i24ptr(part: LinePart) -> bool {
    let value = part.get_next().next;
    let value_part = part.get_next();
    let resolved: String;

    builtins::mark_as_used("print__i24");

    if !fn_args::is_type_i24ptr(&value_part) {
        println!(
            "ERROR: ln:{} Expected a i24ptr type; got `{}`",
            part.ln_no, value_part.next
        );
        return true;
    }
    match fn_args::get_i24ptr_str(&value_part) {
        Some(val_str) => {
            resolved = val_str;
        }
        None => {
            println!(
                "ERROR: ln:{} Failed to get i24ptr value of `{}`",
                part.ln_no, value_part.next
            );
            return true;
        }
    };

    outputs::mainfn_append(&format!("   ; print__i24ptr {}", value));
    outputs::mainfn_append(&format!("   lda {resolved}"));
    outputs::mainfn_append(&format!("   sta ZP_PTR_1"));
    outputs::mainfn_append(&format!("   lda {resolved}+1"));
    outputs::mainfn_append(&format!("   sta ZP_PTR_1+1"));
    outputs::mainfn_append(&format!("   ldy #0"));
    outputs::mainfn_append(&format!("   lda (ZP_PTR_1),y"));
    outputs::mainfn_append(&format!("   sta r0"));
    outputs::mainfn_append(&format!("   iny"));
    outputs::mainfn_append(&format!("   lda (ZP_PTR_1),y"));
    outputs::mainfn_append(&format!("   sta r0+1"));
    outputs::mainfn_append(&format!("   iny"));
    outputs::mainfn_append(&format!("   lda (ZP_PTR_1),y"));
    outputs::mainfn_append(&format!("   sta r0+2"));
    //
    outputs::mainfn_append(&format!("   ldx r0"));
    outputs::mainfn_append(&format!("   ldy r0+1"));
    outputs::mainfn_append(&format!("   lda r0+2"));
    //
    outputs::mainfn_append("   jsr _print__i24");
    outputs::mainfn_append("");

    return false;
}

fn as_type_i24ptr_b(part: LinePart) -> bool {
    let value = part.get_next().next;
    let value_part = part.get_next();
    let resolved: String;

    builtins::mark_as_used("print__u24_b");

    if !fn_args::is_type_i24ptr(&value_part) {
        println!(
            "ERROR: ln:{} Expected a i24ptr type; got `{}`",
            part.ln_no, value_part.next
        );
        return true;
    }
    match fn_args::get_i24ptr_str(&value_part) {
        Some(val_str) => {
            resolved = val_str;
        }
        None => {
            println!(
                "ERROR: ln:{} Failed to get i24ptr value of `{}`",
                part.ln_no, value_part.next
            );
            return true;
        }
    };

    outputs::mainfn_append(&format!("   ; print__i24ptr_b {}", value));
    outputs::mainfn_append(&format!("   lda {resolved}"));
    outputs::mainfn_append(&format!("   sta ZP_PTR_1"));
    outputs::mainfn_append(&format!("   lda {resolved}+1"));
    outputs::mainfn_append(&format!("   sta ZP_PTR_1+1"));
    outputs::mainfn_append(&format!("   ldy #0"));
    outputs::mainfn_append(&format!("   lda (ZP_PTR_1),y"));
    outputs::mainfn_append(&format!("   sta r0"));
    outputs::mainfn_append(&format!("   iny"));
    outputs::mainfn_append(&format!("   lda (ZP_PTR_1),y"));
    outputs::mainfn_append(&format!("   sta r0+1"));
    outputs::mainfn_append(&format!("   iny"));
    outputs::mainfn_append(&format!("   lda (ZP_PTR_1),y"));
    outputs::mainfn_append(&format!("   sta r0+2"));
    //
    outputs::mainfn_append(&format!("   ldx r0"));
    outputs::mainfn_append(&format!("   ldy r0+1"));
    outputs::mainfn_append(&format!("   lda r0+2"));
    //
    outputs::mainfn_append("   jsr _print__u24_b");
    outputs::mainfn_append("");

    return false;
}

fn as_type_u8(part: LinePart) -> bool {
    let value = part.get_next().next;
    let value_part = part.get_next();
    let resolved: String;

    builtins::mark_as_used(&part.next);

    if !fn_args::is_type_u8(&value_part) {
        println!(
            "ERROR: ln:{} Expected a u8 type; got `{}`",
            part.ln_no, value_part.next
        );
        return true;
    }
    match fn_args::get_u8_value_str(&value_part) {
        Some(val_str) => {
            resolved = val_str;
        }
        None => {
            println!(
                "ERROR: ln:{} Failed to get u8 value of `{}`",
                part.ln_no, value_part.next
            );
            return true;
        }
    };

    outputs::mainfn_append(&format!("   ; print__u8 {}", value));
    outputs::mainfn_append(&format!("   lda {}", resolved));
    outputs::mainfn_append("   jsr _print__u8");
    outputs::mainfn_append("");

    return false;
}

fn as_type_u8ptr(part: LinePart) -> bool {
    let value = part.get_next().next;
    let value_part = part.get_next();
    let resolved: String;

    builtins::mark_as_used("print__u8");

    if !fn_args::is_type_u8ptr(&value_part) {
        println!(
            "ERROR: ln:{} Expected a u8ptr type; got `{}`",
            part.ln_no, value_part.next
        );
        return true;
    }
    match fn_args::get_u8ptr_str(&value_part) {
        Some(val_str) => {
            resolved = val_str;
        }
        None => {
            println!(
                "ERROR: ln:{} Failed to get u8 value of `{}`",
                part.ln_no, value_part.next
            );
            return true;
        }
    };

    outputs::mainfn_append(&format!("   ; print__u8ptr {}", value));
    outputs::mainfn_append(&format!("   lda {resolved}"));
    outputs::mainfn_append(&format!("   sta ZP_PTR_1"));
    outputs::mainfn_append(&format!("   lda {resolved}+1"));
    outputs::mainfn_append(&format!("   sta ZP_PTR_1+1"));
    outputs::mainfn_append(&format!("   ldy #0"));
    outputs::mainfn_append(&format!("   lda (ZP_PTR_1),y"));
    outputs::mainfn_append("   jsr _print__u8");
    outputs::mainfn_append("");

    return false;
}

fn as_type_u8_b(part: LinePart) -> bool {
    let value = part.get_next().next;
    let value_part = part.get_next();
    let resolved: String;

    builtins::mark_as_used(&part.next);

    if !fn_args::is_type_u8(&value_part) {
        println!(
            "ERROR: ln:{} Expected a u8 type; got `{}`",
            part.ln_no, value_part.next
        );
        return true;
    }
    match fn_args::get_u8_value_str(&value_part) {
        Some(val_str) => {
            resolved = val_str;
        }
        None => {
            println!(
                "ERROR: ln:{} Failed to get u8 value of `{}`",
                part.ln_no, value_part.next
            );
            return true;
        }
    };

    outputs::mainfn_append(&format!("   ; print__u8_b {}", value));
    outputs::mainfn_append(&format!("   lda {}", resolved));
    outputs::mainfn_append("   jsr _print__u8_b");
    outputs::mainfn_append("");

    return false;
}

fn as_type_u8ptr_b(part: LinePart) -> bool {
    let value = part.get_next().next;
    let value_part = part.get_next();
    let resolved: String;

    builtins::mark_as_used("print__u8_b");

    if !fn_args::is_type_u8ptr(&value_part) {
        println!(
            "ERROR: ln:{} Expected a u8ptr type; got `{}`",
            part.ln_no, value_part.next
        );
        return true;
    }
    match fn_args::get_u8ptr_str(&value_part) {
        Some(val_str) => {
            resolved = val_str;
        }
        None => {
            println!(
                "ERROR: ln:{} Failed to get u8 value of `{}`",
                part.ln_no, value_part.next
            );
            return true;
        }
    };

    outputs::mainfn_append(&format!("   ; print__u8ptr_b {}", value));
    outputs::mainfn_append(&format!("   lda {resolved}"));
    outputs::mainfn_append(&format!("   sta ZP_PTR_1"));
    outputs::mainfn_append(&format!("   lda {resolved}+1"));
    outputs::mainfn_append(&format!("   sta ZP_PTR_1+1"));
    outputs::mainfn_append(&format!("   ldy #0"));
    outputs::mainfn_append(&format!("   lda (ZP_PTR_1),y"));
    outputs::mainfn_append("   jsr _print__u8_b");
    outputs::mainfn_append("");

    return false;
}

fn as_type_u8_x(part: LinePart) -> bool {
    let value = part.get_next().next;
    let value_part = part.get_next();
    let resolved: String;

    builtins::mark_as_used(&part.next);

    if !fn_args::is_type_u8(&value_part) {
        println!(
            "ERROR: ln:{} Expected a u8 type; got `{}`",
            part.ln_no, value_part.next
        );
        return true;
    }
    match fn_args::get_u8_value_str(&value_part) {
        Some(val_str) => {
            resolved = val_str;
        }
        None => {
            println!(
                "ERROR: ln:{} Failed to get u8 value of `{}`",
                part.ln_no, value_part.next
            );
            return true;
        }
    };

    outputs::mainfn_append(&format!("   ; print__u8_x {}", value));
    outputs::mainfn_append(&format!("   lda {}", resolved));
    outputs::mainfn_append("   jsr _print__u8_x");
    outputs::mainfn_append("");

    return false;
}

fn as_type_u8ptr_x(part: LinePart) -> bool {
    let value = part.get_next().next;
    let value_part = part.get_next();
    let resolved: String;

    builtins::mark_as_used("print__u8_x");

    if !fn_args::is_type_u8ptr(&value_part) {
        println!(
            "ERROR: ln:{} Expected a u8ptr type; got `{}`",
            part.ln_no, value_part.next
        );
        return true;
    }
    match fn_args::get_u8ptr_str(&value_part) {
        Some(val_str) => {
            resolved = val_str;
        }
        None => {
            println!(
                "ERROR: ln:{} Failed to get u8 value of `{}`",
                part.ln_no, value_part.next
            );
            return true;
        }
    };

    outputs::mainfn_append(&format!("   ; print__u8ptr_x {}", value));
    outputs::mainfn_append(&format!("   lda {resolved}"));
    outputs::mainfn_append(&format!("   sta ZP_PTR_1"));
    outputs::mainfn_append(&format!("   lda {resolved}+1"));
    outputs::mainfn_append(&format!("   sta ZP_PTR_1+1"));
    outputs::mainfn_append(&format!("   ldy #0"));
    outputs::mainfn_append(&format!("   lda (ZP_PTR_1),y"));
    outputs::mainfn_append("   jsr _print__u8_x");
    outputs::mainfn_append("");

    return false;
}

fn as_type_u8_xx(part: LinePart) -> bool {
    let value = part.get_next().next;
    let value_part = part.get_next();
    let resolved: String;

    builtins::mark_as_used(&part.next);

    if !fn_args::is_type_u8(&value_part) {
        println!(
            "ERROR: ln:{} Expected a u8 type; got `{}`",
            part.ln_no, value_part.next
        );
        return true;
    }
    match fn_args::get_u8_value_str(&value_part) {
        Some(val_str) => {
            resolved = val_str;
        }
        None => {
            println!(
                "ERROR: ln:{} Failed to get u8 value of `{}`",
                part.ln_no, value_part.next
            );
            return true;
        }
    };

    outputs::mainfn_append(&format!("   ; print__u8_X {}", value));
    outputs::mainfn_append(&format!("   lda {}", resolved));
    outputs::mainfn_append("   jsr _print__u8_xx");
    outputs::mainfn_append("");

    return false;
}

fn as_type_u8ptr_xx(part: LinePart) -> bool {
    let value = part.get_next().next;
    let value_part = part.get_next();
    let resolved: String;

    builtins::mark_as_used("print__u8_xx");

    if !fn_args::is_type_u8ptr(&value_part) {
        println!(
            "ERROR: ln:{} Expected a u8ptr type; got `{}`",
            part.ln_no, value_part.next
        );
        return true;
    }
    match fn_args::get_u8ptr_str(&value_part) {
        Some(val_str) => {
            resolved = val_str;
        }
        None => {
            println!(
                "ERROR: ln:{} Failed to get u8 value of `{}`",
                part.ln_no, value_part.next
            );
            return true;
        }
    };

    outputs::mainfn_append(&format!("   ; print__u8ptr_xx {}", value));
    outputs::mainfn_append(&format!("   lda {resolved}"));
    outputs::mainfn_append(&format!("   sta ZP_PTR_1"));
    outputs::mainfn_append(&format!("   lda {resolved}+1"));
    outputs::mainfn_append(&format!("   sta ZP_PTR_1+1"));
    outputs::mainfn_append(&format!("   ldy #0"));
    outputs::mainfn_append(&format!("   lda (ZP_PTR_1),y"));
    outputs::mainfn_append("   jsr _print__u8_xx");
    outputs::mainfn_append("");

    return false;
}

fn as_type_u16(part: LinePart) -> bool {
    let value = part.get_next().next;
    let value_part = part.get_next();
    let resolved: String;

    builtins::mark_as_used(&part.next);

    if value_part.is_varname() {
        resolved = get::var_fullname(&value);
    } else {
        println!("ERROR/TODO: Non variable U16 print on LN {}", part.ln_no);
        return true;
    }

    outputs::mainfn_append(&format!("   ; print__u16 {}", value));
    outputs::mainfn_append(&format!("   ldx {resolved}"));
    outputs::mainfn_append(&format!("   ldy {resolved}+1"));
    outputs::mainfn_append("   jsr _print__u16");
    outputs::mainfn_append("");

    return false;
}

fn as_type_u16ptr(part: LinePart) -> bool {
    let value = part.get_next().next;
    let value_part = part.get_next();
    let resolved: String;

    builtins::mark_as_used("print__u16");

    if !fn_args::is_type_u16ptr(&value_part) {
        println!(
            "ERROR: ln:{} Expected a u16ptr type; got `{}`",
            part.ln_no, value_part.next
        );
        return true;
    }
    match fn_args::get_u16ptr_str(&value_part) {
        Some(val_str) => {
            resolved = val_str;
        }
        None => {
            println!(
                "ERROR: ln:{} Failed to get u16ptr value of `{}`",
                part.ln_no, value_part.next
            );
            return true;
        }
    };

    outputs::mainfn_append(&format!("   ; print__u16ptr {}", value));
    outputs::mainfn_append(&format!("   lda {resolved}"));
    outputs::mainfn_append(&format!("   sta ZP_PTR_1"));
    outputs::mainfn_append(&format!("   lda {resolved}+1"));
    outputs::mainfn_append(&format!("   sta ZP_PTR_1+1"));
    outputs::mainfn_append(&format!("   ldy #0"));
    outputs::mainfn_append(&format!("   lda (ZP_PTR_1),y"));
    outputs::mainfn_append(&format!("   tax"));
    outputs::mainfn_append(&format!("   iny"));
    outputs::mainfn_append(&format!("   lda (ZP_PTR_1),y"));
    outputs::mainfn_append(&format!("   tay"));
    outputs::mainfn_append("   jsr _print__u16");
    outputs::mainfn_append("");

    return false;
}

fn as_type_u16_b(part: LinePart) -> bool {
    let value = part.get_next().next;
    let value_part = part.get_next();
    let resolved: String;

    builtins::mark_as_used(&part.next);

    if value_part.is_varname() {
        resolved = get::var_fullname(&value);
    } else {
        println!("ERROR/TODO: Non variable U16 print on LN {}", part.ln_no);
        return true;
    }

    outputs::mainfn_append(&format!("   ; print__u16_b {}", value));
    outputs::mainfn_append(&format!("   ldx {resolved}"));
    outputs::mainfn_append(&format!("   ldy {resolved}+1"));
    outputs::mainfn_append("   jsr _print__u16_b");
    outputs::mainfn_append("");

    return false;
}

fn as_type_u16ptr_b(part: LinePart) -> bool {
    let value = part.get_next().next;
    let value_part = part.get_next();
    let resolved: String;

    builtins::mark_as_used("print__u16_b");

    if !fn_args::is_type_u16ptr(&value_part) {
        println!(
            "ERROR: ln:{} Expected a u16ptr type; got `{}`",
            part.ln_no, value_part.next
        );
        return true;
    }
    match fn_args::get_u16ptr_str(&value_part) {
        Some(val_str) => {
            resolved = val_str;
        }
        None => {
            println!(
                "ERROR: ln:{} Failed to get u16ptr value of `{}`",
                part.ln_no, value_part.next
            );
            return true;
        }
    };

    outputs::mainfn_append(&format!("   ; print__u16ptr_b {}", value));
    outputs::mainfn_append(&format!("   lda {resolved}"));
    outputs::mainfn_append(&format!("   sta ZP_PTR_1"));
    outputs::mainfn_append(&format!("   lda {resolved}+1"));
    outputs::mainfn_append(&format!("   sta ZP_PTR_1+1"));
    outputs::mainfn_append(&format!("   ldy #0"));
    outputs::mainfn_append(&format!("   lda (ZP_PTR_1),y"));
    outputs::mainfn_append(&format!("   tax"));
    outputs::mainfn_append(&format!("   iny"));
    outputs::mainfn_append(&format!("   lda (ZP_PTR_1),y"));
    outputs::mainfn_append(&format!("   tay"));
    outputs::mainfn_append("   jsr _print__u16_b");
    outputs::mainfn_append("");

    return false;
}

fn as_type_u16_x(part: LinePart) -> bool {
    let value = part.get_next().next;
    let value_part = part.get_next();
    let resolved: String;

    builtins::mark_as_used(&part.next);

    if value_part.is_varname() {
        resolved = get::var_fullname(&value);
    } else {
        println!("ERROR/TODO: Non variable U16 print on LN {}", part.ln_no);
        return true;
    }

    outputs::mainfn_append(&format!("   ; print__u16_x {}", value));
    outputs::mainfn_append(&format!("   ldx {resolved}"));
    outputs::mainfn_append(&format!("   ldy {resolved}+1"));
    outputs::mainfn_append("   jsr _print__u16_x");
    outputs::mainfn_append("");

    return false;
}

fn as_type_u16ptr_x(part: LinePart) -> bool {
    let value = part.get_next().next;
    let value_part = part.get_next();
    let resolved: String;

    builtins::mark_as_used("print__u16_x");

    if !fn_args::is_type_u16ptr(&value_part) {
        println!(
            "ERROR: ln:{} Expected a u16ptr type; got `{}`",
            part.ln_no, value_part.next
        );
        return true;
    }
    match fn_args::get_u16ptr_str(&value_part) {
        Some(val_str) => {
            resolved = val_str;
        }
        None => {
            println!(
                "ERROR: ln:{} Failed to get u16ptr value of `{}`",
                part.ln_no, value_part.next
            );
            return true;
        }
    };

    outputs::mainfn_append(&format!("   ; print__u16ptr_x {}", value));
    outputs::mainfn_append(&format!("   lda {resolved}"));
    outputs::mainfn_append(&format!("   sta ZP_PTR_1"));
    outputs::mainfn_append(&format!("   lda {resolved}+1"));
    outputs::mainfn_append(&format!("   sta ZP_PTR_1+1"));
    outputs::mainfn_append(&format!("   ldy #0"));
    outputs::mainfn_append(&format!("   lda (ZP_PTR_1),y"));
    outputs::mainfn_append(&format!("   tax"));
    outputs::mainfn_append(&format!("   iny"));
    outputs::mainfn_append(&format!("   lda (ZP_PTR_1),y"));
    outputs::mainfn_append(&format!("   tay"));
    outputs::mainfn_append("   jsr _print__u16_x");
    outputs::mainfn_append("");

    return false;
}

fn as_type_u16_xx(part: LinePart) -> bool {
    let value = part.get_next().next;
    let value_part = part.get_next();
    let resolved: String;

    builtins::mark_as_used(&part.next);

    if value_part.is_varname() {
        resolved = get::var_fullname(&value);
    } else {
        println!("ERROR/TODO: Non variable U16 print on LN {}", part.ln_no);
        return true;
    }

    outputs::mainfn_append(&format!("   ; print__u16_xx {}", value));
    outputs::mainfn_append(&format!("   ldx {resolved}"));
    outputs::mainfn_append(&format!("   ldy {resolved}+1"));
    outputs::mainfn_append("   jsr _print__u16_xx");
    outputs::mainfn_append("");

    return false;
}

fn as_type_u16ptr_xx(part: LinePart) -> bool {
    let value = part.get_next().next;
    let value_part = part.get_next();
    let resolved: String;

    builtins::mark_as_used("print__u16_xx");

    if !fn_args::is_type_u16ptr(&value_part) {
        println!(
            "ERROR: ln:{} Expected a u16ptr type; got `{}`",
            part.ln_no, value_part.next
        );
        return true;
    }
    match fn_args::get_u16ptr_str(&value_part) {
        Some(val_str) => {
            resolved = val_str;
        }
        None => {
            println!(
                "ERROR: ln:{} Failed to get u16ptr value of `{}`",
                part.ln_no, value_part.next
            );
            return true;
        }
    };

    outputs::mainfn_append(&format!("   ; print__u16ptr_xx {}", value));
    outputs::mainfn_append(&format!("   lda {resolved}"));
    outputs::mainfn_append(&format!("   sta ZP_PTR_1"));
    outputs::mainfn_append(&format!("   lda {resolved}+1"));
    outputs::mainfn_append(&format!("   sta ZP_PTR_1+1"));
    outputs::mainfn_append(&format!("   ldy #0"));
    outputs::mainfn_append(&format!("   lda (ZP_PTR_1),y"));
    outputs::mainfn_append(&format!("   tax"));
    outputs::mainfn_append(&format!("   iny"));
    outputs::mainfn_append(&format!("   lda (ZP_PTR_1),y"));
    outputs::mainfn_append(&format!("   tay"));
    outputs::mainfn_append("   jsr _print__u16_xx");
    outputs::mainfn_append("");

    return false;
}

fn as_type_u24(part: LinePart) -> bool {
    let value = part.get_next().next;
    let value_part = part.get_next();
    let resolved: String;

    builtins::mark_as_used(&part.next);

    if value_part.is_varname() {
        resolved = get::var_fullname(&value);
    } else {
        println!("ERROR/TODO: Non variable u24 print on LN {}", part.ln_no);
        return true;
    }

    outputs::mainfn_append(&format!("   ; print__u24 {}", value));
    outputs::mainfn_append(&format!("   ldx {resolved}"));
    outputs::mainfn_append(&format!("   ldy {resolved}+1"));
    outputs::mainfn_append(&format!("   lda {resolved}+2"));
    outputs::mainfn_append("   jsr _print__u24");
    outputs::mainfn_append("");

    return false;
}

fn as_type_u24ptr(part: LinePart) -> bool {
    let value = part.get_next().next;
    let value_part = part.get_next();
    let resolved: String;

    builtins::mark_as_used("print__u24");

    if !fn_args::is_type_u24ptr(&value_part) {
        println!(
            "ERROR: ln:{} Expected a u24ptr type; got `{}`",
            part.ln_no, value_part.next
        );
        return true;
    }
    match fn_args::get_u24ptr_str(&value_part) {
        Some(val_str) => {
            resolved = val_str;
        }
        None => {
            println!(
                "ERROR: ln:{} Failed to get u24ptr value of `{}`",
                part.ln_no, value_part.next
            );
            return true;
        }
    };

    outputs::mainfn_append(&format!("   ; print__u24ptr {}", value));
    outputs::mainfn_append(&format!("   lda {resolved}"));
    outputs::mainfn_append(&format!("   sta ZP_PTR_1"));
    outputs::mainfn_append(&format!("   lda {resolved}+1"));
    outputs::mainfn_append(&format!("   sta ZP_PTR_1+1"));
    outputs::mainfn_append(&format!("   ldy #0"));
    outputs::mainfn_append(&format!("   lda (ZP_PTR_1),y"));
    outputs::mainfn_append(&format!("   sta r0"));
    outputs::mainfn_append(&format!("   iny"));
    outputs::mainfn_append(&format!("   lda (ZP_PTR_1),y"));
    outputs::mainfn_append(&format!("   sta r0+1"));
    outputs::mainfn_append(&format!("   iny"));
    outputs::mainfn_append(&format!("   lda (ZP_PTR_1),y"));
    outputs::mainfn_append(&format!("   sta r0+2"));
    //
    outputs::mainfn_append(&format!("   ldx r0"));
    outputs::mainfn_append(&format!("   ldy r0+1"));
    outputs::mainfn_append(&format!("   lda r0+2"));
    //
    outputs::mainfn_append("   jsr _print__u24");
    outputs::mainfn_append("");

    return false;
}

fn as_type_u24_b(part: LinePart) -> bool {
    let value = part.get_next().next;
    let value_part = part.get_next();
    let resolved: String;

    builtins::mark_as_used(&part.next);

    if value_part.is_varname() {
        resolved = get::var_fullname(&value);
    } else {
        println!("ERROR/TODO: Non variable u24 print on LN {}", part.ln_no);
        return true;
    }

    outputs::mainfn_append(&format!("   ; print__u24_b {}", value));
    outputs::mainfn_append(&format!("   ldx {resolved}"));
    outputs::mainfn_append(&format!("   ldy {resolved}+1"));
    outputs::mainfn_append(&format!("   lda {resolved}+2"));
    outputs::mainfn_append("   jsr _print__u24_b");
    outputs::mainfn_append("");

    return false;
}

fn as_type_u24ptr_b(part: LinePart) -> bool {
    let value = part.get_next().next;
    let value_part = part.get_next();
    let resolved: String;

    builtins::mark_as_used("print__u24_b");

    if !fn_args::is_type_u24ptr(&value_part) {
        println!(
            "ERROR: ln:{} Expected a u24ptr type; got `{}`",
            part.ln_no, value_part.next
        );
        return true;
    }
    match fn_args::get_u24ptr_str(&value_part) {
        Some(val_str) => {
            resolved = val_str;
        }
        None => {
            println!(
                "ERROR: ln:{} Failed to get u24ptr value of `{}`",
                part.ln_no, value_part.next
            );
            return true;
        }
    };

    outputs::mainfn_append(&format!("   ; print__u24ptr_b {}", value));
    outputs::mainfn_append(&format!("   lda {resolved}"));
    outputs::mainfn_append(&format!("   sta ZP_PTR_1"));
    outputs::mainfn_append(&format!("   lda {resolved}+1"));
    outputs::mainfn_append(&format!("   sta ZP_PTR_1+1"));
    outputs::mainfn_append(&format!("   ldy #0"));
    outputs::mainfn_append(&format!("   lda (ZP_PTR_1),y"));
    outputs::mainfn_append(&format!("   sta r0"));
    outputs::mainfn_append(&format!("   iny"));
    outputs::mainfn_append(&format!("   lda (ZP_PTR_1),y"));
    outputs::mainfn_append(&format!("   sta r0+1"));
    outputs::mainfn_append(&format!("   iny"));
    outputs::mainfn_append(&format!("   lda (ZP_PTR_1),y"));
    outputs::mainfn_append(&format!("   sta r0+2"));
    //
    outputs::mainfn_append(&format!("   ldx r0"));
    outputs::mainfn_append(&format!("   ldy r0+1"));
    outputs::mainfn_append(&format!("   lda r0+2"));
    //
    outputs::mainfn_append("   jsr _print__u24_b");
    outputs::mainfn_append("");

    return false;
}

fn as_type_u24_x(part: LinePart) -> bool {
    let value = part.get_next().next;
    let value_part = part.get_next();
    let resolved: String;

    builtins::mark_as_used(&part.next);

    if value_part.is_varname() {
        resolved = get::var_fullname(&value);
    } else {
        println!("ERROR/TODO: Non variable u24 print on LN {}", part.ln_no);
        return true;
    }

    outputs::mainfn_append(&format!("   ; print__u24_x {}", value));
    outputs::mainfn_append(&format!("   ldx {resolved}"));
    outputs::mainfn_append(&format!("   ldy {resolved}+1"));
    outputs::mainfn_append(&format!("   lda {resolved}+2"));
    outputs::mainfn_append("   jsr _print__u24_x");
    outputs::mainfn_append("");

    return false;
}

fn as_type_u24ptr_x(part: LinePart) -> bool {
    let value = part.get_next().next;
    let value_part = part.get_next();
    let resolved: String;

    builtins::mark_as_used("print__u24_x");

    if !fn_args::is_type_u24ptr(&value_part) {
        println!(
            "ERROR: ln:{} Expected a u24ptr type; got `{}`",
            part.ln_no, value_part.next
        );
        return true;
    }
    match fn_args::get_u24ptr_str(&value_part) {
        Some(val_str) => {
            resolved = val_str;
        }
        None => {
            println!(
                "ERROR: ln:{} Failed to get u24ptr value of `{}`",
                part.ln_no, value_part.next
            );
            return true;
        }
    };

    outputs::mainfn_append(&format!("   ; print__u24ptr_x {}", value));
    outputs::mainfn_append(&format!("   lda {resolved}"));
    outputs::mainfn_append(&format!("   sta ZP_PTR_1"));
    outputs::mainfn_append(&format!("   lda {resolved}+1"));
    outputs::mainfn_append(&format!("   sta ZP_PTR_1+1"));
    outputs::mainfn_append(&format!("   ldy #0"));
    outputs::mainfn_append(&format!("   lda (ZP_PTR_1),y"));
    outputs::mainfn_append(&format!("   sta r0"));
    outputs::mainfn_append(&format!("   iny"));
    outputs::mainfn_append(&format!("   lda (ZP_PTR_1),y"));
    outputs::mainfn_append(&format!("   sta r0+1"));
    outputs::mainfn_append(&format!("   iny"));
    outputs::mainfn_append(&format!("   lda (ZP_PTR_1),y"));
    outputs::mainfn_append(&format!("   sta r0+2"));
    //
    outputs::mainfn_append(&format!("   ldx r0"));
    outputs::mainfn_append(&format!("   ldy r0+1"));
    outputs::mainfn_append(&format!("   lda r0+2"));
    //
    outputs::mainfn_append("   jsr _print__u24_x");
    outputs::mainfn_append("");

    return false;
}

fn as_type_u24_xx(part: LinePart) -> bool {
    let value = part.get_next().next;
    let value_part = part.get_next();
    let resolved: String;

    builtins::mark_as_used(&part.next);

    if value_part.is_varname() {
        resolved = get::var_fullname(&value);
    } else {
        println!("ERROR/TODO: Non variable u24 print on LN {}", part.ln_no);
        return true;
    }

    outputs::mainfn_append(&format!("   ; print__u24_xx {}", value));
    outputs::mainfn_append(&format!("   ldx {resolved}"));
    outputs::mainfn_append(&format!("   ldy {resolved}+1"));
    outputs::mainfn_append(&format!("   lda {resolved}+2"));
    outputs::mainfn_append("   jsr _print__u24_xx");
    outputs::mainfn_append("");

    return false;
}

fn as_type_u24ptr_xx(part: LinePart) -> bool {
    let value = part.get_next().next;
    let value_part = part.get_next();
    let resolved: String;

    builtins::mark_as_used("print__u24_xx");

    if !fn_args::is_type_u24ptr(&value_part) {
        println!(
            "ERROR: ln:{} Expected a u24ptr type; got `{}`",
            part.ln_no, value_part.next
        );
        return true;
    }
    match fn_args::get_u24ptr_str(&value_part) {
        Some(val_str) => {
            resolved = val_str;
        }
        None => {
            println!(
                "ERROR: ln:{} Failed to get u24ptr value of `{}`",
                part.ln_no, value_part.next
            );
            return true;
        }
    };

    outputs::mainfn_append(&format!("   ; print__u24ptr_xx {}", value));
    outputs::mainfn_append(&format!("   lda {resolved}"));
    outputs::mainfn_append(&format!("   sta ZP_PTR_1"));
    outputs::mainfn_append(&format!("   lda {resolved}+1"));
    outputs::mainfn_append(&format!("   sta ZP_PTR_1+1"));
    outputs::mainfn_append(&format!("   ldy #0"));
    outputs::mainfn_append(&format!("   lda (ZP_PTR_1),y"));
    outputs::mainfn_append(&format!("   sta r0"));
    outputs::mainfn_append(&format!("   iny"));
    outputs::mainfn_append(&format!("   lda (ZP_PTR_1),y"));
    outputs::mainfn_append(&format!("   sta r0+1"));
    outputs::mainfn_append(&format!("   iny"));
    outputs::mainfn_append(&format!("   lda (ZP_PTR_1),y"));
    outputs::mainfn_append(&format!("   sta r0+2"));
    //
    outputs::mainfn_append(&format!("   ldx r0"));
    outputs::mainfn_append(&format!("   ldy r0+1"));
    outputs::mainfn_append(&format!("   lda r0+2"));
    //
    outputs::mainfn_append("   jsr _print__u24_xx");
    outputs::mainfn_append("");

    return false;
}

fn as_type_ptr(part: LinePart) -> bool {
    let value = part.get_next().next;
    let value_part = part.get_next();
    let resolved: String;

    builtins::mark_as_used("print__ptr");

    if value_part.is_varname() {
        resolved = get::var_fullname(&value);
    } else {
        println!("ERROR/TODO: Non variable U16 print on LN {}", part.ln_no);
        return true;
    }

    outputs::mainfn_append(&format!("   ; print__ptr {}", value));
    outputs::mainfn_append(&format!("   ldx {resolved}"));
    outputs::mainfn_append(&format!("   ldy {resolved}+1"));
    outputs::mainfn_append("   jsr _print__ptr");
    outputs::mainfn_append("");

    return false;
}

pub fn now(part: LinePart) -> bool {
    if part.next == "print__bool" {
        return as_type_bool(part);
    } else if part.next == "print__char" {
        return as_type_char(part);
    } else if part.next == "print__endl" {
        return as_type_endl(part);
    } else if part.next == "print__file" {
        return as_type_ptr(part);
    } else if part.next == "print__ptr" {
        return as_type_ptr(part);
    } else if part.next == "print__str" {
        return as_type_str(part);
    } else if part.next == "print__str8" {
        return as_type_str8(part);
    } else if part.next == "print__str16" {
        return as_type_str16(part);
    } else if part.next == "print__i8" {
        return as_type_i8(part);
    } else if part.next == "print__i8_b" {
        return as_type_i8_b(part);
    } else if part.next == "print__i8ptr" {
        return as_type_i8ptr(part);
    } else if part.next == "print__i8ptr_b" {
        return as_type_i8ptr_b(part);
    } else if part.next == "print__i16" {
        return as_type_i16(part);
    } else if part.next == "print__i16_b" {
        return as_type_i16_b(part);
    } else if part.next == "print__i16ptr" {
        return as_type_i16ptr(part);
    } else if part.next == "print__i16ptr_b" {
        return as_type_i16ptr_b(part);
    } else if part.next == "print__i24" {
        return as_type_i24(part);
    } else if part.next == "print__i24_b" {
        return as_type_i24_b(part);
    } else if part.next == "print__i24ptr" {
        return as_type_i24ptr(part);
    } else if part.next == "print__i24ptr_b" {
        return as_type_i24ptr_b(part);
    } else if part.next == "print__u8" {
        return as_type_u8(part);
    } else if part.next == "print__u8_b" {
        return as_type_u8_b(part);
    } else if part.next == "print__u8_x" {
        return as_type_u8_x(part);
    } else if part.next == "print__u8_xx" {
        return as_type_u8_xx(part);
    } else if part.next == "print__u8ptr" {
        return as_type_u8ptr(part);
    } else if part.next == "print__u8ptr_b" {
        return as_type_u8ptr_b(part);
    } else if part.next == "print__u8ptr_x" {
        return as_type_u8ptr_x(part);
    } else if part.next == "print__u8ptr_xx" {
        return as_type_u8ptr_xx(part);
    } else if part.next == "print__u16" {
        return as_type_u16(part);
    } else if part.next == "print__u16_b" {
        return as_type_u16_b(part);
    } else if part.next == "print__u16_x" {
        return as_type_u16_x(part);
    } else if part.next == "print__u16_xx" {
        return as_type_u16_xx(part);
    } else if part.next == "print__u16ptr" {
        return as_type_u16ptr(part);
    } else if part.next == "print__u16ptr_b" {
        return as_type_u16ptr_b(part);
    } else if part.next == "print__u16ptr_x" {
        return as_type_u16ptr_x(part);
    } else if part.next == "print__u16ptr_xx" {
        return as_type_u16ptr_xx(part);
    } else if part.next == "print__u24" {
        return as_type_u24(part);
    } else if part.next == "print__u24_b" {
        return as_type_u24_b(part);
    } else if part.next == "print__u24_x" {
        return as_type_u24_x(part);
    } else if part.next == "print__u24_xx" {
        return as_type_u24_xx(part);
    } else if part.next == "print__u24ptr" {
        return as_type_u24ptr(part);
    } else if part.next == "print__u24ptr_b" {
        return as_type_u24ptr_b(part);
    } else if part.next == "print__u24ptr_x" {
        return as_type_u24ptr_x(part);
    } else if part.next == "print__u24ptr_xx" {
        return as_type_u24ptr_xx(part);
    } else {
        println!(
            "ERROR: ln:{} Unhandled builtin function variant `{}`.",
            part.ln_no, part.next
        );
        return true;
    }
}
