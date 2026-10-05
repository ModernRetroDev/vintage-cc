use crate::vll::fn_args;
use crate::vll::get;
use crate::vll::outputs;

use crate::vll::line_part::LinePart;

use crate::vll::errmsg::errmsg;
use crate::vll::errmsg::VError;

fn as_type_bool(part: LinePart) -> Result<(), VError> {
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
                return errmsg(
                    part.ln_no,
                    &format!("Unsupported bool type `{}`; expected true or false.", value),
                );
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

    return Ok(());
}

fn as_type_char(part: LinePart) -> Result<(), VError> {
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
            return errmsg(
                part.ln_no,
                &format!(
                    "Expected a char type; got `{}` instead.",
                    value.next
                ),
            );
        }
        let char_val_str = match fn_args::get_char_value_str(&value) {
            Some(v) => v,
            None => {
                return errmsg(
                    part.ln_no,
                    &format!("Failed to get u8 value of `{}`", value.next),
                );
            }
        };

        if !char_val_str.starts_with("#$") {
            return errmsg(
                part.ln_no,
                &format!("Expected a char literal value; got `{}`", value.next),
            );
        }

        let hval: u8 = match u8::from_str_radix(&char_val_str[2..], 16) {
            Ok(v) => v,
            Err(_) => {
                return errmsg(
                    part.ln_no,
                    &format!("Expected a u8 value; got `{}`", char_val_str),
                );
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

    return Ok(());
}

fn as_type_file(part: LinePart) -> Result<(), VError> {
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

    return Ok(());
}

fn as_type_ptr(part: LinePart) -> Result<(), VError> {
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
            return errmsg(
                part.ln_no,
                &format!("Expected a u16 type; got `{}` instead.", value.next),
            );
        }
        let val_str = match fn_args::get_u16_value_str(&value) {
            Some(v) => v,
            None => {
                return errmsg(
                    part.ln_no,
                    &format!("Failed to get u16 value of `{}`", value.next),
                );
            }
        };

        if !val_str.starts_with("#") {
            return errmsg(
                part.ln_no,
                &format!("Expected a u16 literal value; got `{}`", value.next),
            );
        }

        let hval: u16 = match u16::from_str_radix(&val_str[1..], 10) {
            Ok(v) => v,
            Err(_) => {
                return errmsg(
                    part.ln_no,
                    &format!("Expected a u16 value; got `{}`", val_str),
                );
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

    return Ok(());
}

fn as_type_i8(part: LinePart) -> Result<(), VError> {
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
            return errmsg(
                part.ln_no,
                &format!("Expected an i8 type; got `{}` instead.", value.next),
            );
        }
        let val_str = match fn_args::get_i8_value_str(&value) {
            Some(v) => v,
            None => {
                return errmsg(
                    part.ln_no,
                    &format!("Failed to get i8 value of `{}`", value.next),
                );
            }
        };

        if !val_str.starts_with("#$") {
            return errmsg(
                part.ln_no,
                &format!("Expected an i8 literal value; got `{}`", value.next),
            );
        }

        let hval: u8 = match u8::from_str_radix(&val_str[2..], 16) {
            Ok(v) => v,
            Err(_) => {
                return errmsg(
                    part.ln_no,
                    &format!("Expected an i8 value; got `{}`", val_str),
                );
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

    return Ok(());
}

fn as_type_i16(part: LinePart) -> Result<(), VError> {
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
            return errmsg(
                part.ln_no,
                &format!(
                    "Expected an i16 type; got `{}` instead.",
                    value.next
                ),
            );
        }
        let val_str = match fn_args::get_i16_value_str(&value) {
            Some(v) => v,
            None => {
                return errmsg(
                    part.ln_no,
                    &format!("Failed to get i16 value of `{}`", value.next),
                );
            }
        };

        if !val_str.starts_with("#$") {
            return errmsg(
                part.ln_no,
                &format!("Expected an i16 literal value; got `{}`", value.next),
            );
        }

        let hval: u16 = match u16::from_str_radix(&val_str[2..], 16) {
            Ok(v) => v,
            Err(_) => {
                return errmsg(
                    part.ln_no,
                    &format!("Expected an i16 value; got `{}`", val_str),
                );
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

    return Ok(());
}

fn as_type_i24(part: LinePart) -> Result<(), VError> {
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
            return errmsg(
                part.ln_no,
                &format!(
                    "Expected an i24 type; got `{}` instead.",
                    value.next
                ),
            );
        }
        let val_str = match fn_args::get_i24_value_str(&value) {
            Some(v) => v,
            None => {
                return errmsg(
                    part.ln_no,
                    &format!("Failed to get i24 value of `{}`", value.next),
                );
            }
        };

        if !val_str.starts_with("#$") {
            return errmsg(
                part.ln_no,
                &format!("Expected an i24 literal value; got `{}`", value.next),
            );
        }

        let hval: u32 = match u32::from_str_radix(&val_str[2..], 16) {
            Ok(v) => v,
            Err(_) => {
                return errmsg(
                    part.ln_no,
                    &format!("Expected an i24 value; got `{}`", val_str),
                );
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

    return Ok(());
}

fn as_type_u8(part: LinePart) -> Result<(), VError> {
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
            return errmsg(
                part.ln_no,
                &format!("Expected a u8 type; got `{}` instead.", value.next),
            );
        }
        let val_str = match fn_args::get_u8_value_str(&value) {
            Some(v) => v,
            None => {
                return errmsg(
                    part.ln_no,
                    &format!("Failed to get u8 value of `{}`", value.next),
                );
            }
        };

        if !val_str.starts_with("#") {
            return errmsg(
                part.ln_no,
                &format!("Expected a u8 literal value; got `{}`", value.next),
            );
        }

        let hval: u8 = match u8::from_str_radix(&val_str[1..], 10) {
            Ok(v) => v,
            Err(_) => {
                return errmsg(
                    part.ln_no,
                    &format!("Expected a u8 value; got `{}`", val_str),
                );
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

    return Ok(());
}

fn as_type_u16(part: LinePart) -> Result<(), VError> {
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
            return errmsg(
                part.ln_no,
                &format!("Expected a u16 type; got `{}` instead.", value.next),
            );
        }
        let val_str = match fn_args::get_u16_value_str(&value) {
            Some(v) => v,
            None => {
                return errmsg(
                    part.ln_no,
                    &format!("Failed to get u16 value of `{}`", value.next),
                );
            }
        };

        if !val_str.starts_with("#") {
            return errmsg(
                part.ln_no,
                &format!("Expected a u16 literal value; got `{}`", value.next),
            );
        }

        let hval: u16 = match u16::from_str_radix(&val_str[1..], 10) {
            Ok(v) => v,
            Err(_) => {
                return errmsg(
                    part.ln_no,
                    &format!("Expected a u16 value; got `{}`", val_str),
                );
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

    return Ok(());
}

fn as_type_u24(part: LinePart) -> Result<(), VError> {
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
            return errmsg(
                part.ln_no,
                &format!("Expected a u24 type; got `{}` instead.", value.next),
            );
        }
        let val_str = match fn_args::get_u24_value_str(&value) {
            Some(v) => v,
            None => {
                return errmsg(
                    part.ln_no,
                    &format!("Failed to get u24 value of `{}`", value.next),
                );
            }
        };

        if !val_str.starts_with("#") {
            return errmsg(
                part.ln_no,
                &format!("Expected a u24 literal value; got `{}`", value.next),
            );
        }

        let hval: u32 = match u32::from_str_radix(&val_str[1..], 10) {
            Ok(v) => v,
            Err(_) => {
                return errmsg(
                    part.ln_no,
                    &format!("Expected a u24 value; got `{}`", val_str),
                );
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

    return Ok(());
}

fn as_type_slice16(part: LinePart) -> Result<(), VError> {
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
        return errmsg(part.ln_no, "malformed slice variable definition.");
    }

    outputs::set_slice16_index(&globname);
    outputs::slice16names_append(&globname);
    outputs::slice16types_append(&(basetype.unwrap()));

    return Ok(());
}

fn as_type_str8(part: LinePart) -> Result<(), VError> {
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
            return errmsg(
                part.ln_no,
                &format!("var__str8 provided invalid length `{}`.", len_str),
            );
        }
    }
    if len_sz > 0xFF {
        return errmsg(
            part.ln_no,
            &format!(
                "var__str8 with excessive length (i.e., > 0xFF); got `{}`.",
                len_str
            ),
        );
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
                return errmsg(part.ln_no, "Invalid initial string value supplied.");
            }
        }
    }

    outputs::set_str8_index(&globname);
    outputs::str8names_append(&globname);
    outputs::str8values_append(str_bytes);
    outputs::str8len0_append(init_len);

    return Ok(());
}

fn as_type_str16(part: LinePart) -> Result<(), VError> {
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
            return errmsg(
                part.ln_no,
                &format!("var__str8 provided invalid length `{}`.", len_str),
            );
        }
    }
    if len_sz > 0xFFFF {
        return errmsg(
            part.ln_no,
            &format!(
                "var__str16 with excessive length (i.e., > 0xFFFF); got `{}`.",
                len_str
            ),
        );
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
                return errmsg(part.ln_no, "Invalid initial string value supplied.");
            }
        }
    }

    outputs::set_str16_index(&globname);
    outputs::str16names_append(&globname);
    outputs::str16values_append(str_bytes);
    outputs::str16len0_append(init_len);

    return Ok(());
}

pub fn now(part: LinePart) -> Result<(), VError> {
    // outputs::init_append()

    let active_fn = outputs::get_active_fn();
    let active_gblk = outputs::get_active_global_blk();

    if active_fn.len() == 0 && active_gblk.len() == 0 {
        return errmsg(part.ln_no, "var set outside of function.");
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
        return errmsg(
            part.ln_no,
            &format!("Unhandled builtin function variant `{}`.", part.next),
        );
    }
}
