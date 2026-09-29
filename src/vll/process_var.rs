use crate::vll::fn_args;
use crate::vll::get;
use crate::vll::outputs;

use crate::vll::line_part::LinePart;

fn as_type_bool(part: LinePart) -> bool {
    let mut globname: String;
    let varname = part.get_next().next;
    let subsequent = part.get_next().get_next();
    let mut bool_byte: Vec<u8> = Vec::new();

    globname = get::var_fullname_opt(&varname, false);
    if globname == "" {
        globname = format!("var__{}__{}", outputs::get_active_fn(), varname);
    }

    if subsequent.next == "=" {
        let value = subsequent.get_next().next;

        match &value[..] {
            "false" => {
                bool_byte.push(0);
            }
            "true" => {
                bool_byte.push(1);
            }
            _ => {
                println!(
                    "ERROR: ln:{} Unsupported bool type `{}`; expected true or false.",
                    part.ln_no, value
                );
                return true;
            }
        }
    } else {
        // no initial value specified; just allocate space
        bool_byte.push(0);
    }

    outputs::set_var_index(&globname);
    outputs::varnames_append(&globname);
    outputs::vartypes_append("bool");
    outputs::varvalues_append(bool_byte);

    return false;
}

fn as_type_char(part: LinePart) -> bool {
    let mut globname: String;
    let varname = part.get_next().next;
    let subsequent = part.get_next().get_next();
    let mut u8_byte: Vec<u8> = Vec::new();

    globname = get::var_fullname_opt(&varname, false);
    if globname == "" {
        globname = format!("var__{}__{}", outputs::get_active_fn(), varname);
    }

    if subsequent.next == "=" {
        let value = subsequent.get_next();

        if !fn_args::is_type_char(&value) {
            println!(
                "ERROR: ln:{} EQUALS: Expected a char type; got `{}` instead.",
                part.ln_no, value.next
            );
            return true;
        }
        let char_val_str = match fn_args::get_char_value_str(&value) {
            Some(v) => v,
            None => {
                println!(
                    "ERROR: ln:{} Failed to get u8 value of `{}`",
                    part.ln_no, value.next
                );
                return true;
            }
        };

        if !char_val_str.starts_with("#$") {
            println!(
                "ERROR: ln:{} Expected a char literal value; got `{}`",
                part.ln_no, value.next
            );
            return true;
        }

        let hval: u8 = match u8::from_str_radix(&char_val_str[2..], 16) {
            Ok(v) => v,
            Err(_) => {
                println!(
                    "ERROR: ln:{} Expected a u8 value; got `{}`",
                    part.ln_no, char_val_str
                );
                return true;
            }
        };
        u8_byte.push(hval);
    } else {
        // no initial value specified; just allocate space
        u8_byte.push(0);
    }

    outputs::set_var_index(&globname);
    outputs::varnames_append(&globname);
    outputs::vartypes_append("char");
    outputs::varvalues_append(u8_byte);

    return false;
}

fn as_type_file(part: LinePart) -> bool {
    let mut globname: String;
    let varname = part.get_next().next;
    let mut file_bytes: Vec<u8> = Vec::new();

    globname = get::var_fullname_opt(&varname, false);
    if globname == "" {
        globname = format!("var__{}__{}", outputs::get_active_fn(), varname);
    }

    file_bytes.push(0); // .ptr_addr[0]
    file_bytes.push(0); // .ptr_addr[1]
                        //
    file_bytes.push(0); // .mode
    file_bytes.push(0); // .device
    file_bytes.push(0); // .channel
    file_bytes.push(0); // .status
                        //
    file_bytes.push(0); // .fname[0]
    file_bytes.push(0); // .fname[1]

    outputs::set_var_index(&globname);
    outputs::varnames_append(&globname);
    outputs::vartypes_append("file");
    outputs::varvalues_append(file_bytes);

    return false;
}

fn as_type_ptr(part: LinePart) -> bool {
    let mut globname: String;
    let varname = part.get_next().next;
    let subsequent = part.get_next().get_next();
    let mut u16_bytes: Vec<u8> = Vec::new();

    globname = get::var_fullname_opt(&varname, false);
    if globname == "" {
        globname = format!("var__{}__{}", outputs::get_active_fn(), varname);
    }

    if subsequent.next == "=" {
        let value = subsequent.get_next();

        if !fn_args::is_type_u16(&value) {
            println!(
                "ERROR: ln:{} EQUALS: Expected a u16 type; got `{}` instead.",
                part.ln_no, value.next
            );
            return true;
        }
        let val_str = match fn_args::get_u16_value_str(&value) {
            Some(v) => v,
            None => {
                println!(
                    "ERROR: ln:{} Failed to get u16 value of `{}`",
                    part.ln_no, value.next
                );
                return true;
            }
        };

        if !val_str.starts_with("#") {
            println!(
                "ERROR: ln:{} Expected a u16 literal value; got `{}`",
                part.ln_no, value.next
            );
            return true;
        }

        let hval: u16 = match u16::from_str_radix(&val_str[1..], 10) {
            Ok(v) => v,
            Err(_) => {
                println!(
                    "ERROR: ln:{} Expected a u16 value; got `{}`",
                    part.ln_no, val_str
                );
                return true;
            }
        };
        u16_bytes.push((0xFF & hval).try_into().unwrap());
        u16_bytes.push(((0xFF00 & hval) >> 8).try_into().unwrap());
    } else {
        // no initial value specified; just allocate space
        u16_bytes.push(0);
        u16_bytes.push(0);
    }

    outputs::set_var_index(&globname);
    outputs::varnames_append(&globname);
    outputs::vartypes_append("ptr");
    outputs::varvalues_append(u16_bytes);

    return false;
}

fn as_type_i8(part: LinePart) -> bool {
    let mut globname: String;
    let varname = part.get_next().next;
    let subsequent = part.get_next().get_next();
    let mut i8_byte: Vec<u8> = Vec::new();

    globname = get::var_fullname_opt(&varname, false);
    if globname == "" {
        globname = format!("var__{}__{}", outputs::get_active_fn(), varname);
    }

    if subsequent.next == "=" {
        let value = subsequent.get_next();

        if !fn_args::is_type_i8(&value) {
            println!(
                "ERROR: ln:{} EQUALS: Expected an i8 type; got `{}` instead.",
                part.ln_no, value.next
            );
            return true;
        }
        let val_str = match fn_args::get_i8_value_str(&value) {
            Some(v) => v,
            None => {
                println!(
                    "ERROR: ln:{} Failed to get i8 value of `{}`",
                    part.ln_no, value.next
                );
                return true;
            }
        };

        if !val_str.starts_with("#$") {
            println!(
                "ERROR: ln:{} Expected an i8 literal value; got `{}`",
                part.ln_no, value.next
            );
            return true;
        }

        let hval: u8 = match u8::from_str_radix(&val_str[2..], 16) {
            Ok(v) => v,
            Err(_) => {
                println!(
                    "ERROR: ln:{} Expected an i8 value; got `{}`",
                    part.ln_no, val_str
                );
                return true;
            }
        };
        i8_byte.push(hval);
    } else {
        // no initial value specified; just allocate space
        i8_byte.push(0);
    }

    outputs::set_var_index(&globname);
    outputs::varnames_append(&globname);
    outputs::vartypes_append("i8");
    outputs::varvalues_append(i8_byte);

    return false;
}

fn as_type_i16(part: LinePart) -> bool {
    let mut globname: String;
    let varname = part.get_next().next;
    let subsequent = part.get_next().get_next();
    let mut i16_bytes: Vec<u8> = Vec::new();

    globname = get::var_fullname_opt(&varname, false);
    if globname == "" {
        globname = format!("var__{}__{}", outputs::get_active_fn(), varname);
    }

    if subsequent.next == "=" {
        let value = subsequent.get_next();

        if !fn_args::is_type_i16(&value) {
            println!(
                "ERROR: ln:{} EQUALS: Expected an i16 type; got `{}` instead.",
                part.ln_no, value.next
            );
            return true;
        }
        let val_str = match fn_args::get_i16_value_str(&value) {
            Some(v) => v,
            None => {
                println!(
                    "ERROR: ln:{} Failed to get i16 value of `{}`",
                    part.ln_no, value.next
                );
                return true;
            }
        };

        if !val_str.starts_with("#$") {
            println!(
                "ERROR: ln:{} Expected an i16 literal value; got `{}`",
                part.ln_no, value.next
            );
            return true;
        }

        let hval: u16 = match u16::from_str_radix(&val_str[2..], 16) {
            Ok(v) => v,
            Err(_) => {
                println!(
                    "ERROR: ln:{} Expected an i16 value; got `{}`",
                    part.ln_no, val_str
                );
                return true;
            }
        };
        i16_bytes.push((0xFF & hval).try_into().unwrap());
        i16_bytes.push(((0xFF00 & hval) >> 8).try_into().unwrap());
    } else {
        // no initial value specified; just allocate space
        i16_bytes.push(0);
        i16_bytes.push(0);
    }

    outputs::set_var_index(&globname);
    outputs::varnames_append(&globname);
    outputs::vartypes_append("i16");
    outputs::varvalues_append(i16_bytes);

    return false;
}

fn as_type_i24(part: LinePart) -> bool {
    let mut globname: String;
    let varname = part.get_next().next;
    let subsequent = part.get_next().get_next();
    let mut i24_bytes: Vec<u8> = Vec::new();

    globname = get::var_fullname_opt(&varname, false);
    if globname == "" {
        globname = format!("var__{}__{}", outputs::get_active_fn(), varname);
    }

    if subsequent.next == "=" {
        let value = subsequent.get_next();

        if !fn_args::is_type_i24(&value) {
            println!(
                "ERROR: ln:{} EQUALS: Expected an i24 type; got `{}` instead.",
                part.ln_no, value.next
            );
            return true;
        }
        let val_str = match fn_args::get_i24_value_str(&value) {
            Some(v) => v,
            None => {
                println!(
                    "ERROR: ln:{} Failed to get i24 value of `{}`",
                    part.ln_no, value.next
                );
                return true;
            }
        };

        if !val_str.starts_with("#$") {
            println!(
                "ERROR: ln:{} Expected an i24 literal value; got `{}`",
                part.ln_no, value.next
            );
            return true;
        }

        let hval: u32 = match u32::from_str_radix(&val_str[2..], 16) {
            Ok(v) => v,
            Err(_) => {
                println!(
                    "ERROR: ln:{} Expected an i24 value; got `{}`",
                    part.ln_no, val_str
                );
                return true;
            }
        };
        i24_bytes.push((0xFF & hval).try_into().unwrap());
        i24_bytes.push(((0xFF00 & hval) >> 8).try_into().unwrap());
        i24_bytes.push(((0xFF0000 & hval) >> 16).try_into().unwrap());
    } else {
        // no initial value specified; just allocate space
        i24_bytes.push(0);
        i24_bytes.push(0);
        i24_bytes.push(0);
    }

    outputs::set_var_index(&globname);
    outputs::varnames_append(&globname);
    outputs::vartypes_append("i24");
    outputs::varvalues_append(i24_bytes);

    return false;
}

fn as_type_u8(part: LinePart) -> bool {
    let mut globname: String;
    let varname = part.get_next().next;
    let subsequent = part.get_next().get_next();
    let mut u8_byte: Vec<u8> = Vec::new();

    globname = get::var_fullname_opt(&varname, false);
    if globname == "" {
        globname = format!("var__{}__{}", outputs::get_active_fn(), varname);
    }

    if subsequent.next == "=" {
        let value = subsequent.get_next();

        if !fn_args::is_type_u8(&value) {
            println!(
                "ERROR: ln:{} EQUALS: Expected a u8 type; got `{}` instead.",
                part.ln_no, value.next
            );
            return true;
        }
        let val_str = match fn_args::get_u8_value_str(&value) {
            Some(v) => v,
            None => {
                println!(
                    "ERROR: ln:{} Failed to get u8 value of `{}`",
                    part.ln_no, value.next
                );
                return true;
            }
        };

        if !val_str.starts_with("#") {
            println!(
                "ERROR: ln:{} Expected a u8 literal value; got `{}`",
                part.ln_no, value.next
            );
            return true;
        }

        let hval: u8 = match u8::from_str_radix(&val_str[1..], 10) {
            Ok(v) => v,
            Err(_) => {
                println!(
                    "ERROR: ln:{} Expected a u8 value; got `{}`",
                    part.ln_no, val_str
                );
                return true;
            }
        };
        u8_byte.push(hval);
    } else {
        // no initial value specified; just allocate space
        u8_byte.push(0);
    }

    outputs::set_var_index(&globname);
    outputs::varnames_append(&globname);
    outputs::vartypes_append("u8");
    outputs::varvalues_append(u8_byte);

    return false;
}

fn as_type_u16(part: LinePart) -> bool {
    let mut globname: String;
    let varname = part.get_next().next;
    let subsequent = part.get_next().get_next();
    let mut u16_bytes: Vec<u8> = Vec::new();

    globname = get::var_fullname_opt(&varname, false);
    if globname == "" {
        globname = format!("var__{}__{}", outputs::get_active_fn(), varname);
    }

    if subsequent.next == "=" {
        let value = subsequent.get_next();

        if !fn_args::is_type_u16(&value) {
            println!(
                "ERROR: ln:{} EQUALS: Expected a u16 type; got `{}` instead.",
                part.ln_no, value.next
            );
            return true;
        }
        let val_str = match fn_args::get_u16_value_str(&value) {
            Some(v) => v,
            None => {
                println!(
                    "ERROR: ln:{} Failed to get u16 value of `{}`",
                    part.ln_no, value.next
                );
                return true;
            }
        };

        if !val_str.starts_with("#") {
            println!(
                "ERROR: ln:{} Expected a u16 literal value; got `{}`",
                part.ln_no, value.next
            );
            return true;
        }

        let hval: u16 = match u16::from_str_radix(&val_str[1..], 10) {
            Ok(v) => v,
            Err(_) => {
                println!(
                    "ERROR: ln:{} Expected a u16 value; got `{}`",
                    part.ln_no, val_str
                );
                return true;
            }
        };
        u16_bytes.push((0xFF & hval).try_into().unwrap());
        u16_bytes.push(((0xFF00 & hval) >> 8).try_into().unwrap());
    } else {
        // no initial value specified; just allocate space
        u16_bytes.push(0);
        u16_bytes.push(0);
    }

    outputs::set_var_index(&globname);
    outputs::varnames_append(&globname);
    outputs::vartypes_append("u16");
    outputs::varvalues_append(u16_bytes);

    return false;
}

fn as_type_u24(part: LinePart) -> bool {
    let mut globname: String;
    let varname = part.get_next().next;
    let subsequent = part.get_next().get_next();
    let mut u24_bytes: Vec<u8> = Vec::new();

    globname = get::var_fullname_opt(&varname, false);
    if globname == "" {
        globname = format!("var__{}__{}", outputs::get_active_fn(), varname);
    }

    if subsequent.next == "=" {
        let value = subsequent.get_next();

        if !fn_args::is_type_u24(&value) {
            println!(
                "ERROR: ln:{} EQUALS: Expected a u24 type; got `{}` instead.",
                part.ln_no, value.next
            );
            return true;
        }
        let val_str = match fn_args::get_u24_value_str(&value) {
            Some(v) => v,
            None => {
                println!(
                    "ERROR: ln:{} Failed to get u24 value of `{}`",
                    part.ln_no, value.next
                );
                return true;
            }
        };

        if !val_str.starts_with("#") {
            println!(
                "ERROR: ln:{} Expected a u24 literal value; got `{}`",
                part.ln_no, value.next
            );
            return true;
        }

        let hval: u32 = match u32::from_str_radix(&val_str[1..], 10) {
            Ok(v) => v,
            Err(_) => {
                println!(
                    "ERROR: ln:{} Expected a u24 value; got `{}`",
                    part.ln_no, val_str
                );
                return true;
            }
        };
        u24_bytes.push((0xFF & hval).try_into().unwrap());
        u24_bytes.push(((0xFF00 & hval) >> 8).try_into().unwrap());
        u24_bytes.push(((0xFF0000 & hval) >> 16).try_into().unwrap());
    } else {
        // no initial value specified; just allocate space
        u24_bytes.push(0);
        u24_bytes.push(0);
        u24_bytes.push(0);
    }

    outputs::set_var_index(&globname);
    outputs::varnames_append(&globname);
    outputs::vartypes_append("u24");
    outputs::varvalues_append(u24_bytes);

    return false;
}

fn as_type_slice16(part: LinePart) -> bool {
    let mut globname: String;
    let varname = part.get_next().next;

    globname = get::var_fullname_opt(&varname, false);
    if globname == "" {
        globname = format!("var__{}__{}", outputs::get_active_fn(), varname);
    }

    let vardef: &str = &part.next;
    let mut basetype: Option<String> = None;
    for (partno, defpart) in vardef.split("__").enumerate() {
        match partno {
            0 | 1 => {}
            2 => {
                basetype = Some(defpart.to_string());
                break;
            }
            _ => {}
        }
    }

    if basetype.is_none() {
        println!(
            "ERROR: ln:{} malformed slice variable definition.",
            part.ln_no
        );
        return true;
    }

    outputs::set_slice16_index(&globname);
    outputs::slice16names_append(&globname);
    outputs::slice16types_append(&(basetype.unwrap()));

    return false;
}

fn as_type_str8(part: LinePart) -> bool {
    let mut globname: String;
    let len_sz: usize;
    let str8_decl = part.next.clone();
    let strval_part: Option<LinePart>;
    let varname = part.get_next().next;
    let subsequent = part.get_next().get_next();
    let init_len: u8;
    let mut str_bytes: Vec<u8> = Vec::new();

    globname = get::var_fullname_opt(&varname, false);
    if globname == "" {
        globname = format!("var__{}__{}", outputs::get_active_fn(), varname);
    }

    // `var__str8,` <- clip off first 10 chars
    let len_str = &str8_decl[10..];
    match len_str.parse::<usize>() {
        Ok(sz) => {
            len_sz = sz;
        }
        Err(_) => {
            println!(
                "ERROR: ln:{} var__str8 provided invalid length `{}`.",
                part.ln_no, len_str
            );
            return true;
        }
    }
    if len_sz > 0xFF {
        println!(
            "ERROR: ln:{} var__str8 with excessive length (i.e., > 0xFF); got `{}`.",
            part.ln_no, len_str
        );
        return true;
    }

    if subsequent.next != "=" {
        init_len = 0;
        for _ in 0..len_sz {
            str_bytes.push(0);
        }
    } else {
        init_len = len_sz as u8;
        strval_part = subsequent.get_next_str();
        match strval_part {
            Some(strval_part) => {
                let stop = strval_part.next.len() - 1;
                let str_data = &strval_part.next[1..stop];
                for byte in str_data.bytes() {
                    str_bytes.push(byte);
                }
            }
            None => {
                println!(
                    "ERROR: ln:{} Invalid initial string value supplied.",
                    part.ln_no
                );
                return true;
            }
        }
    }

    outputs::set_str8_index(&globname);
    outputs::str8names_append(&globname);
    outputs::str8values_append(str_bytes);
    outputs::str8len0_append(init_len);

    return false;
}

fn as_type_str16(part: LinePart) -> bool {
    let mut globname: String;
    let len_sz: usize;
    let str16_decl = part.next.clone();
    let strval_part: Option<LinePart>;
    let varname = part.get_next().next;
    let subsequent = part.get_next().get_next();
    let init_len: u16;
    let mut str_bytes: Vec<u8> = Vec::new();

    globname = get::var_fullname_opt(&varname, false);
    if globname == "" {
        globname = format!("var__{}__{}", outputs::get_active_fn(), varname);
    }

    // `var__str16,` <- clip off first 11 chars
    let len_str = &str16_decl[11..];
    match len_str.parse::<usize>() {
        Ok(sz) => {
            len_sz = sz;
        }
        Err(_) => {
            println!(
                "ERROR: ln:{} var__str8 provided invalid length `{}`.",
                part.ln_no, len_str
            );
            return true;
        }
    }
    if len_sz > 0xFFFF {
        println!(
            "ERROR: ln:{} var__str16 with excessive length (i.e., > 0xFFFF); got `{}`.",
            part.ln_no, len_str
        );
        return true;
    }

    if subsequent.next != "=" {
        init_len = 0;
        for _ in 0..len_sz {
            str_bytes.push(0);
        }
    } else {
        strval_part = subsequent.get_next_str();
        match strval_part {
            Some(strval_part) => {
                let stop = strval_part.next.len() - 1;
                let str_data = &strval_part.next[1..stop];
                for byte in str_data.bytes() {
                    str_bytes.push(byte);
                }
                init_len = str_bytes.len() as u16;

                while str_bytes.len() < len_sz {
                    str_bytes.push(0);
                }
            }
            None => {
                println!(
                    "ERROR: ln:{} Invalid initial string value supplied.",
                    part.ln_no
                );
                return true;
            }
        }
    }

    outputs::set_str16_index(&globname);
    outputs::str16names_append(&globname);
    outputs::str16values_append(str_bytes);
    outputs::str16len0_append(init_len);

    return false;
}

pub fn now(part: LinePart) -> bool {
    // outputs::init_append()

    let active_fn = outputs::get_active_fn();
    let active_gblk = outputs::get_active_global_blk();

    if active_fn.len() == 0 && active_gblk.len() == 0 {
        println!("ERROR: ln:{} var set outside of function.", part.ln_no);
        return true;
    }

    if part.next.starts_with("var__str8,") {
        return as_type_str8(part);
    } else if part.next.starts_with("var__str16,") {
        return as_type_str16(part);
    } else if part.next.starts_with("var__slice16__") {
        return as_type_slice16(part);
    } else if part.next == "var__bool" {
        return as_type_bool(part);
    } else if part.next == "var__char" {
        return as_type_char(part);
    } else if part.next == "var__ptr" {
        return as_type_ptr(part);
    } else if part.next == "var__i8" {
        return as_type_i8(part);
    } else if part.next == "var__i16" {
        return as_type_i16(part);
    } else if part.next == "var__i24" {
        return as_type_i24(part);
    } else if part.next == "var__u8" {
        return as_type_u8(part);
    } else if part.next == "var__u16" {
        return as_type_u16(part);
    } else if part.next == "var__u24" {
        return as_type_u24(part);
    } else if part.next == "var__file" {
        return as_type_file(part);
    } else {
        println!(
            "ERROR: ln:{} Unhandled builtin function variant `{}`.",
            part.ln_no, part.next
        );
        return true;
    }
}
