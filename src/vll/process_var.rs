use crate::vll::outputs;

use crate::vll::line_part::LinePart;


fn as_type_bool(part: LinePart) -> bool {
    let     globname: String;
    let     varname = part.get_next().next;
    let mut bool_byte: Vec<u8> = Vec::new();

    globname = format!("var__{}__{}", 
        outputs::get_active_fn(), 
        varname);

    bool_byte.push(0);

    outputs::set_var_index(&globname);
    outputs::varnames_append(&globname);
    outputs::vartypes_append("bool");
    outputs::varvalues_append(bool_byte);

    return false;
}

fn as_type_char(part: LinePart) -> bool {
    let     globname: String;
    let     varname = part.get_next().next;
    let mut u8_byte: Vec<u8> = Vec::new();

    globname = format!("var__{}__{}", 
        outputs::get_active_fn(), 
        varname);

    u8_byte.push(0);

    outputs::set_var_index(&globname);
    outputs::varnames_append(&globname);
    outputs::vartypes_append("char");
    outputs::varvalues_append(u8_byte);

    return false;
}

fn as_type_file(part: LinePart) -> bool {
    let     globname: String;
    let     varname = part.get_next().next;
    let mut file_bytes: Vec<u8> = Vec::new();

    globname = format!("var__{}__{}", 
        outputs::get_active_fn(), 
        varname);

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
    let     globname: String;
    let     varname = part.get_next().next;
    let mut u16_bytes: Vec<u8> = Vec::new();

    globname = format!("var__{}__{}", 
        outputs::get_active_fn(), 
        varname);

    u16_bytes.push(0);
    u16_bytes.push(0);

    outputs::set_var_index(&globname);
    outputs::varnames_append(&globname);
    outputs::vartypes_append("ptr");
    outputs::varvalues_append(u16_bytes);

    return false;
}

fn as_type_i8(part: LinePart) -> bool {
    let     globname: String;
    let     varname = part.get_next().next;
    let mut i8_byte: Vec<u8> = Vec::new();

    globname = format!("var__{}__{}", 
        outputs::get_active_fn(), 
        varname);

    i8_byte.push(0);

    outputs::set_var_index(&globname);
    outputs::varnames_append(&globname);
    outputs::vartypes_append("i8");
    outputs::varvalues_append(i8_byte);

    return false;
}

fn as_type_i16(part: LinePart) -> bool {
    let     globname: String;
    let     varname = part.get_next().next;
    let mut i16_bytes: Vec<u8> = Vec::new();

    globname = format!("var__{}__{}", 
        outputs::get_active_fn(), 
        varname);

    i16_bytes.push(0);
    i16_bytes.push(0);

    outputs::set_var_index(&globname);
    outputs::varnames_append(&globname);
    outputs::vartypes_append("i16");
    outputs::varvalues_append(i16_bytes);

    return false;
}

fn as_type_i24(part: LinePart) -> bool {
    let     globname: String;
    let     varname = part.get_next().next;
    let mut i24_bytes: Vec<u8> = Vec::new();

    globname = format!("var__{}__{}", 
        outputs::get_active_fn(), 
        varname);

    i24_bytes.push(0);
    i24_bytes.push(0);
    i24_bytes.push(0);

    outputs::set_var_index(&globname);
    outputs::varnames_append(&globname);
    outputs::vartypes_append("i24");
    outputs::varvalues_append(i24_bytes);

    return false;
}

fn as_type_u8(part: LinePart) -> bool {
    let     globname: String;
    let     varname = part.get_next().next;
    let mut u8_byte: Vec<u8> = Vec::new();

    globname = format!("var__{}__{}", 
        outputs::get_active_fn(), 
        varname);

    u8_byte.push(0);

    outputs::set_var_index(&globname);
    outputs::varnames_append(&globname);
    outputs::vartypes_append("u8");
    outputs::varvalues_append(u8_byte);

    return false;
}

fn as_type_u16(part: LinePart) -> bool {
    let     globname: String;
    let     varname = part.get_next().next;
    let mut u16_bytes: Vec<u8> = Vec::new();

    globname = format!("var__{}__{}", 
        outputs::get_active_fn(), 
        varname);

    u16_bytes.push(0);
    u16_bytes.push(0);

    outputs::set_var_index(&globname);
    outputs::varnames_append(&globname);
    outputs::vartypes_append("u16");
    outputs::varvalues_append(u16_bytes);

    return false;
}

fn as_type_u24(part: LinePart) -> bool {
    let     globname: String;
    let     varname = part.get_next().next;
    let mut u24_bytes: Vec<u8> = Vec::new();

    globname = format!("var__{}__{}", 
        outputs::get_active_fn(), 
        varname);

    u24_bytes.push(0);
    u24_bytes.push(0);
    u24_bytes.push(0);

    outputs::set_var_index(&globname);
    outputs::varnames_append(&globname);
    outputs::vartypes_append("u24");
    outputs::varvalues_append(u24_bytes);

    return false;
}

fn as_type_slice16(part: LinePart) -> bool {
    let globname:    String;
    let varname = part.get_next().next;

    globname = format!("var__{}__{}", 
        outputs::get_active_fn(), 
        varname);

    let vardef: &str = &part.next;
    let mut basetype: Option<String> = None;
    for (partno, defpart) in vardef.split("__").enumerate() {
        match partno {
            0 | 1 => {},
            2 => {
                basetype = Some(defpart.to_string());
                break;
            },
            _ => {},
        }
    }

    if basetype.is_none() {
        println!("ERROR: ln:{} malformed slice variable definition.",
            part.ln_no);
        return true;
    }

    outputs::set_slice16_index(&globname);
    outputs::slice16names_append(&globname);
    outputs::slice16types_append(&(basetype.unwrap()));

    return false;
}

fn as_type_str8(part: LinePart) -> bool {
    let     globname:    String;
    let     len_sz: usize;
    let     str8_decl  = part.next.clone();
    let     strval_part: Option<LinePart>;
    let     varname = part.get_next().next;
    let     subsequent = part.get_next().get_next();
    let     init_len: u8;
    let mut str_bytes: Vec<u8> = Vec::new();

    globname = format!("var__{}__{}", 
        outputs::get_active_fn(), 
        varname);

    // `var__str8,` <- clip off first 10 chars
    let len_str = &str8_decl[10..];
    match len_str.parse::<usize>() {
        Ok(sz) => {
            len_sz = sz; 
        },
        Err(_) => {
            println!("ERROR: ln:{} var__str8 provided invalid length `{}`.",
                part.ln_no, len_str);
            return true;
        },
    }
    if len_sz > 0xFF {
        println!("ERROR: ln:{} var__str8 with excessive length (i.e., > 0xFF); got `{}`.",
            part.ln_no, len_str);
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
            },
            None => {
                println!("ERROR: ln:{} Invalid initial string value supplied.",
                    part.ln_no );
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
    let     globname:    String;
    let     len_sz: usize;
    let     str16_decl  = part.next.clone();
    let     strval_part: Option<LinePart>;
    let     varname = part.get_next().next;
    let     subsequent = part.get_next().get_next();
    let     init_len: u16;
    let mut str_bytes: Vec<u8> = Vec::new();

    globname = format!("var__{}__{}", 
        outputs::get_active_fn(), 
        varname);

    // `var__str16,` <- clip off first 11 chars
    let len_str = &str16_decl[11..];
    match len_str.parse::<usize>() {
        Ok(sz) => {
            len_sz = sz; 
        },
        Err(_) => {
            println!("ERROR: ln:{} var__str8 provided invalid length `{}`.",
                part.ln_no, len_str);
            return true;
        },
    }
    if len_sz > 0xFFFF {
        println!("ERROR: ln:{} var__str16 with excessive length (i.e., > 0xFFFF); got `{}`.",
            part.ln_no, len_str);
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
            },
            None => {
                println!("ERROR: ln:{} Invalid initial string value supplied.",
                    part.ln_no );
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
    let active_fn: String;

    active_fn = outputs::get_active_fn();
    if active_fn.len() == 0 {
        println!("ERROR: ln:{} var set outside of function.", 
            part.ln_no);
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
            part.ln_no, part.next);
        return true;
    }
}
