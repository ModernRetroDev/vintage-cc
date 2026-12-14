use crate::vhl::array;
use crate::vhl::check;
use crate::vhl::evalpart;
use crate::vhl::get;
use crate::vhl::outputs;
use crate::vhl::type_strings;

use crate::vhl::errmsg::errmsg;
use crate::vhl::errmsg::VError;

fn is_direct_deref(epart: &str) -> bool {
    return epart.contains("@:");
}

fn get_direct_deref_str(epart: &str) -> String {
    let stop_ind = epart.find("@:").unwrap();
    let start_ind = stop_ind + 2;

    let btype: String = epart[..stop_ind].to_string();
    let address: String = epart[start_ind..].to_string();
    let tempname: String = format!("_temp_ptr_{}", btype);

    outputs::mark_temptype_in_active_fn(&format!("ptr__{} {}", btype, tempname));
    outputs::lines_main_push(&format!("    equals__ptr_u16 .{} {}", tempname, address));
    return format!(".{tempname}");
}

pub fn resolve_varname(supplied: &str) -> String {
    if outputs::varname_is_fn_arg_in_active_fn(supplied) {
        return format!(".{}", outputs::get_fn_arg_varname_in_active_fn(supplied));
    } else if outputs::varname_is_global_ref_in_active_fn(supplied) {
        let global_blk_name = outputs::get_global_blk_name_from_varname_in_active_fn(supplied);
        let glob_var = supplied.split_once("::").unwrap().1;
        return format!("..{}.{}", global_blk_name, glob_var);
    } else if outputs::get_vartype(supplied).is_some() {
        return format!(".{}", supplied);
    } else {
        return supplied.to_string();
    }
}

pub fn resolve_supplied_arg(
    ln_no: u64,
    supplied_raw: &str,
    no_deref: bool,
) -> Result<String, VError> {
    let resolved_arg: String;
    let supplied: &str;

    supplied = supplied_raw.trim_end_matches('@');

    if no_deref {
        if outputs::varname_is_fn_arg_in_active_fn(supplied) {
            resolved_arg = format!(".{}", outputs::get_fn_arg_varname_in_active_fn(supplied));
        } else if outputs::varname_is_global_ref_in_active_fn(supplied) {
            let global_blk_name = outputs::get_global_blk_name_from_varname_in_active_fn(supplied);
            let glob_var = supplied.split_once("::").unwrap().1;
            resolved_arg = format!("..{}.{}", global_blk_name, glob_var);
        } else if array::arg_is_array(&supplied) {
            resolved_arg = format!(".{}", supplied);
        } else if type_strings::arg_is_strings_index(&supplied) {
            check::variable(ln_no, &supplied)?;
            let temp_var = type_strings::get_value(ln_no, &supplied)?;
            resolved_arg = format!(".{}", temp_var);
        } else if outputs::get_vartype(supplied).is_some() {
            check::variable(ln_no, &supplied)?;
            resolved_arg = format!(".{}", supplied);
        } else {
            resolved_arg = supplied.to_string();
        }
    } else {
        if outputs::varname_is_fn_arg_in_active_fn(supplied) {
            resolved_arg = format!(".{}", outputs::get_fn_arg_varname_in_active_fn(supplied));
        } else if outputs::varname_is_global_ref_in_active_fn(supplied) {
            let global_blk_name = outputs::get_global_blk_name_from_varname_in_active_fn(supplied);
            let glob_var = supplied.split_once("::").unwrap().1;
            resolved_arg = format!("..{}.{}", global_blk_name, glob_var);
        } else if array::arg_is_array(&supplied) {
            check::variable(ln_no, &supplied)?;
            let temp_var = array::get_value(ln_no, &supplied)?;
            resolved_arg = format!(".{}", temp_var);
        } else if outputs::get_vartype(supplied).is_some() {
            check::variable(ln_no, &supplied)?;
            resolved_arg = format!(".{}", supplied);
        } else {
            resolved_arg = supplied.to_string();
        }
    }

    check::is_unincluded_global(ln_no, supplied)?;

    return Ok(resolved_arg);
}

fn is_binary_literal(epart: &str) -> bool {
    let mut is_binary_lit: bool = false;
    if !epart.starts_with("0b") {
        return false;
    }

    for c in epart[2..].chars() {
        if c == '0' {
            is_binary_lit = true;
            continue;
        } else if c == '1' {
            is_binary_lit = true;
            continue;
        } else {
            return false;
        }
    }
    return is_binary_lit;
}
fn is_hex_literal(epart: &str) -> bool {
    let mut is_hex_lit: bool = false;
    if !epart.starts_with("0x") {
        return false;
    }

    for c in epart[2..].chars() {
        if c.is_ascii_hexdigit() {
            is_hex_lit = true;
            continue;
        } else {
            return false;
        }
    }
    return is_hex_lit;
}
fn is_iint_literal(epart: &str) -> bool {
    let mut is_iint_lit: bool = false;
    let mut first: bool = true;

    for c in epart.chars() {
        if first {
            first = false;
            if c == '-' {
                is_iint_lit = true;
                continue;
            }
        }
        if c.is_digit(10) {
            is_iint_lit = true;
            continue;
        } else {
            return false;
        }
    }
    return is_iint_lit;
}
fn is_uint_literal(epart: &str) -> bool {
    let mut is_uint_lit: bool = false;

    for c in epart.chars() {
        if c.is_digit(10) {
            is_uint_lit = true;
            continue;
        } else {
            return false;
        }
    }
    return is_uint_lit;
}
fn is_char_literal(epart: &str) -> bool {
    let mut ctr: usize = 0;
    let mut escaped: bool = false;

    if !epart.starts_with("'") {
        return false;
    }

    for c in epart[1..].chars() {
        match ctr {
            0 => {
                if c == '\\' {
                    escaped = true;
                } else if c == '\'' {
                    return false;
                }
            }
            1 => {
                if c == '\'' {
                    if escaped {
                        return false;
                    } else {
                        return true;
                    }
                }
            }
            2 => {
                if c == '\'' {
                    if escaped {
                        return true;
                    }
                }
            }
            _ => {
                return false;
            }
        }

        ctr += 1;
    }

    return false;
}

fn get_binary_literal_value(epart: &str) -> Option<u64> {
    let mut value: u64 = 0;
    let mut bit_worth: u64 = 1;

    let reversed: String = epart.chars().rev().collect::<String>();

    for c in reversed.chars() {
        if c == 'b' {
            break;
        } else if c == '1' {
            value += bit_worth;
        }

        bit_worth = bit_worth * 2;
    }
    return Some(value);
}
fn get_hex_literal_value(epart: &str) -> Option<u64> {
    let mut value: u64 = 0;
    let mut bit_worth: u64 = 1;
    let mut nextval: u64;

    let reversed: String = epart.chars().rev().collect::<String>();

    for c in reversed.chars() {
        if c == 'x' {
            break;
        }
        nextval = match c {
            '0' => 0,
            '1' => 1,
            '2' => 2,
            '3' => 3,
            '4' => 4,
            '5' => 5,
            '6' => 6,
            '7' => 7,
            '8' => 8,
            '9' => 9,
            'a' | 'A' => 10,
            'b' | 'B' => 11,
            'c' | 'C' => 12,
            'd' | 'D' => 13,
            'e' | 'E' => 14,
            'f' | 'F' => 15,
            'x' => {
                break;
            }
            _ => {
                return None;
            }
        };

        value += bit_worth * nextval;

        bit_worth = bit_worth * 16;
    }
    return Some(value);
}
fn get_uint_literal_value(epart: &str) -> Option<u64> {
    match epart.parse::<u64>() {
        Ok(value) => {
            return Some(value);
        }
        Err(_) => {
            return None;
        }
    }
}
fn get_iint_literal_value(epart: &str) -> Option<i64> {
    match epart.parse::<i64>() {
        Ok(value) => {
            return Some(value);
        }
        Err(_) => {
            return None;
        }
    }
}
fn get_char_literal_value(epart: &str) -> String {
    let mut ctr: usize = 0;
    let mut escaped: bool = false;
    let mut char_lit: String = "'".to_string();

    for c in epart[1..].chars() {
        char_lit.push(c);

        if ctr == 0 && c == '\\' {
            escaped = true;
            continue;
        }
        if escaped {
            if ctr == 2 {
                break;
            }
        } else if ctr == 1 {
            break;
        }

        ctr += 1;
    }

    return char_lit;
}

fn is_str_literal(epart: &str) -> bool {
    //------------------------------------------------------------------------//
    // Walk through the line finding the start and end quote location         //
    //------------------------------------------------------------------------//
    let mut escaped_char: bool = false;
    let mut start_copy: bool = true;
    let mut has_end_quote: bool = false;

    for c in epart.chars() {
        if start_copy {
            if c == '"' {
                start_copy = false;
                continue;
            }
        } else {
            if !escaped_char {
                match c {
                    '\\' => {
                        escaped_char = true;
                    }
                    '"' => {
                        // end of the string
                        has_end_quote = true;
                        break;
                    }
                    _ => {}
                }
                if c == '\\' {
                    escaped_char = true;
                }
            }
        }
    }

    if !has_end_quote {
        return false;
    }

    return true;
}

pub fn is_type_str(ln_no: u64, epart: &str, deref_okay: bool) -> bool {
    match evalpart::get_basetype(ln_no, epart, deref_okay, true) {
        Ok(btype) => {
            if btype == "str" {
                return true;
            } else if btype == "slice,str" {
                return true;
            } else if btype.starts_with("str,") {
                return true;
            }
            return false;
        }
        Err(_) => {}
    }

    if is_str_literal(epart) {
        return true;
    }

    return false;
}

fn get_str_literal_value(ln_no: u64, epart: &str) -> Result<String, VError> {
    //------------------------------------------------------------------------//
    // Walk through the line finding the start and end quote location         //
    //------------------------------------------------------------------------//
    let mut escaped_char: bool = false;
    let mut start_copy: bool = true;
    let mut copy_chars: bool = false;
    let mut value_str: String = "".to_string();
    let mut has_end_quote: bool = false;
    let mut breakout: bool = false;

    for c in epart.chars() {
        if start_copy {
            if c == '"' {
                copy_chars = true;
                start_copy = false;
            }
        } else {
            if !escaped_char {
                match c {
                    '\\' => {
                        escaped_char = true;
                    }
                    '"' => {
                        // end of the string
                        has_end_quote = true;
                        breakout = true;
                    }
                    _ => {}
                }
                if c == '\\' {
                    escaped_char = true;
                }
            }
        }

        if copy_chars {
            value_str.push(c)
        }
        if breakout {
            break;
        }
    }
    if !has_end_quote {
        _ = errmsg(
            ln_no,
            "Unable to locate trailing `\"` indicating end of string literal.",
        );
        return Err(VError::Handled);
    }

    return Ok(value_str);
}

pub fn get_str_value_str(ln_no: u64, epart: &str, deref_okay: bool) -> Result<String, VError> {
    if !is_type_str(ln_no, epart, deref_okay) {
        _ = errmsg(ln_no, &format!("Failed to get str value of `{}`.", epart));
        return Err(VError::Handled);
    }

    if is_str_literal(epart) {
        return get_str_literal_value(ln_no, epart);
    } else {
        return get::resolved_arg(ln_no, epart);
    }
}

pub fn is_type_char(ln_no: u64, epart: &str, deref_okay: bool) -> bool {
    match evalpart::get_basetype(ln_no, epart, deref_okay, true) {
        Ok(btype) => {
            if btype == "u8" || btype == "u8:ptr" {
                return true;
            } else if btype == "char" || btype == "char:ptr" {
                return true;
            }
            return false;
        }
        Err(_) => {}
    }

    if is_char_literal(epart) {
        return true;
    } else if is_binary_literal(epart) {
        let value = get_binary_literal_value(epart).unwrap();
        if value <= 255 {
            return true;
        } else {
            return false;
        }
    } else if is_hex_literal(epart) {
        let value = get_hex_literal_value(epart).unwrap();
        if value <= 255 {
            return true;
        } else {
            return false;
        }
    } else if is_uint_literal(epart) {
        let value = get_uint_literal_value(epart).unwrap();
        if value <= 255 {
            return true;
        } else {
            return false;
        }
    }

    return false;
}

pub fn get_char_value_str(ln_no: u64, epart: &str, deref_okay: bool) -> Result<String, VError> {
    if !is_type_char(ln_no, epart, deref_okay) {
        _ = errmsg(ln_no, &format!("Failed to get char value of `{}`.", epart));
        return Err(VError::Handled);
    }

    if is_char_literal(epart) {
        return Ok(get_char_literal_value(epart));
    } else if is_binary_literal(epart) {
        return Ok(epart.to_string());
    } else if is_hex_literal(epart) {
        return Ok(epart.to_string());
    } else if is_uint_literal(epart) {
        return Ok(epart.to_string());
    } else if is_direct_deref(epart) {
        return Ok(get_direct_deref_str(epart));
    } else {
        return get::resolved_arg(ln_no, epart);
    }
}

pub fn is_type_i8(ln_no: u64, epart: &str, deref_okay: bool) -> bool {
    match evalpart::get_basetype(ln_no, epart, deref_okay, true) {
        Ok(btype) => {
            if btype == "i8" || btype == "i8:ptr" {
                return true;
            }
            return false;
        }
        Err(_) => {}
    }

    if is_binary_literal(epart) {
        let value = get_binary_literal_value(epart).unwrap();
        if value <= 127 {
            return true;
        } else {
            return false;
        }
    } else if is_hex_literal(epart) {
        let value = get_hex_literal_value(epart).unwrap();
        if value <= 127 {
            return true;
        } else {
            return false;
        }
    } else if is_iint_literal(epart) {
        let value = get_iint_literal_value(epart).unwrap();
        if value < -128 {
            return false;
        } else if value > 127 {
            return false;
        } else {
            return true;
        }
    }

    return false;
}

pub fn get_i8_value_str(ln_no: u64, epart: &str, deref_okay: bool) -> Result<String, VError> {
    if !is_type_i8(ln_no, epart, deref_okay) {
        _ = errmsg(ln_no, &format!("Failed to get i8 value of `{}`.", epart));
        return Err(VError::Handled);
    }

    if is_binary_literal(epart) {
        return Ok(epart.to_string());
    } else if is_hex_literal(epart) {
        return Ok(epart.to_string());
    } else if is_iint_literal(epart) {
        return Ok(epart.to_string());
    } else if is_direct_deref(epart) {
        return Ok(get_direct_deref_str(epart));
    } else {
        return get::resolved_arg(ln_no, epart);
    }
}

pub fn is_type_i16(ln_no: u64, epart: &str, deref_okay: bool) -> bool {
    match evalpart::get_basetype(ln_no, epart, deref_okay, true) {
        Ok(btype) => {
            if btype == "i16" || btype == "i16:ptr" {
                return true;
            }
            return false;
        }
        Err(_) => {}
    }

    if is_binary_literal(epart) {
        let value = get_binary_literal_value(epart).unwrap();
        if value <= 32767 {
            return true;
        } else {
            return false;
        }
    } else if is_hex_literal(epart) {
        let value = get_hex_literal_value(epart).unwrap();
        if value <= 32767 {
            return true;
        } else {
            return false;
        }
    } else if is_iint_literal(epart) {
        let value = get_iint_literal_value(epart).unwrap();
        if value < -32768 {
            return false;
        } else if value > 32767 {
            return false;
        } else {
            return true;
        }
    }

    return false;
}

pub fn get_i16_value_str(ln_no: u64, epart: &str, deref_okay: bool) -> Result<String, VError> {
    if !is_type_i16(ln_no, epart, deref_okay) {
        _ = errmsg(ln_no, &format!("Failed to get i16 value of `{}`.", epart));
        return Err(VError::Handled);
    }

    if is_binary_literal(epart) {
        return Ok(epart.to_string());
    } else if is_hex_literal(epart) {
        return Ok(epart.to_string());
    } else if is_iint_literal(epart) {
        return Ok(epart.to_string());
    } else if is_direct_deref(epart) {
        return Ok(get_direct_deref_str(epart));
    } else {
        return get::resolved_arg(ln_no, epart);
    }
}

pub fn is_type_i24(ln_no: u64, epart: &str, deref_okay: bool) -> bool {
    match evalpart::get_basetype(ln_no, epart, deref_okay, true) {
        Ok(btype) => {
            if btype == "i24" || btype == "i24:ptr" {
                return true;
            }
            return false;
        }
        Err(_) => {}
    }

    if is_binary_literal(epart) {
        let value = get_binary_literal_value(epart).unwrap();
        if value <= 8388607 {
            return true;
        } else {
            return false;
        }
    } else if is_hex_literal(epart) {
        let value = get_hex_literal_value(epart).unwrap();
        if value <= 8388607 {
            return true;
        } else {
            return false;
        }
    } else if is_iint_literal(epart) {
        let value = get_iint_literal_value(epart).unwrap();
        if value < -8388608 {
            return false;
        } else if value > 8388607 {
            return false;
        } else {
            return true;
        }
    }

    return false;
}

pub fn get_i24_value_str(ln_no: u64, epart: &str, deref_okay: bool) -> Result<String, VError> {
    if !is_type_i24(ln_no, epart, deref_okay) {
        _ = errmsg(ln_no, &format!("Failed to get i24 value of `{}`.", epart));
        return Err(VError::Handled);
    }

    if is_binary_literal(epart) {
        return Ok(epart.to_string());
    } else if is_hex_literal(epart) {
        return Ok(epart.to_string());
    } else if is_iint_literal(epart) {
        return Ok(epart.to_string());
    } else if is_direct_deref(epart) {
        return Ok(get_direct_deref_str(epart));
    } else {
        return get::resolved_arg(ln_no, epart);
    }
}

pub fn is_type_bool(ln_no: u64, epart: &str, deref_okay: bool) -> bool {
    match evalpart::get_basetype(ln_no, epart, deref_okay, true) {
        Ok(btype) => {
            if btype == "bool" || btype == "bool:ptr" {
                return true;
            }
            return false;
        }
        Err(_) => {}
    }

    match epart {
        "false" | "false;" | "true" | "true;" => {
            return true;
        }
        _ => {}
    }

    return false;
}

pub fn get_bool_value_str(ln_no: u64, epart: &str, deref_okay: bool) -> Result<String, VError> {
    if !is_type_bool(ln_no, epart, deref_okay) {
        _ = errmsg(ln_no, &format!("Failed to get bool value of `{}`.", epart));
        return Err(VError::Handled);
    }

    match epart {
        "false" | "false;" => {
            return Ok("false".to_string());
        }
        "true" | "true;" => {
            return Ok("true".to_string());
        }
        _ => {
            return get::resolved_arg(ln_no, epart);
        }
    }
}

// pub fn is_type_str(ln_no: u64, epart: &str, deref_okay: bool) -> bool {
//     match outputs::get_vartype(epart) {
//         Some(vtype) => {
//             if vtype.starts_with("str,8") || vtype.starts_with("str,16") {
//                 return true;
//             }
//         }
//         None => {}
//     };

//     if is_str_literal(epart.starts_with("\"")) {
//         return true;
//     }

//     return false;
// }

// pub fn get_u8_value_str(ln_no: u64, epart: &str, deref_okay: bool) -> Option<String> {
//     if !is_type_str(ln_no, epart, deref_okay) {
//         return None;
//     }

//     if is_str_literal(epart.starts_with("\"")) {
//         return line_part::get_next;
//     }

//     // if is_binary_literal(epart) {
//     //     return Some(epart.to_string());
//     // } else if is_hex_literal(epart) {
//     //     return Some(epart.to_string());
//     // } else if is_uint_literal(epart) {
//     //     return Some(epart.to_string());
//     // } else if is_direct_deref(epart) {
//     //     return Some(get_direct_deref_str(epart));
//     // } else {
//     //     return get::resolved_arg(ln_no, epart);
//     // }
// }

pub fn is_type_u8(ln_no: u64, epart: &str, deref_okay: bool) -> bool {
    match evalpart::get_basetype(ln_no, epart, deref_okay, true) {
        Ok(btype) => {
            if btype == "u8" || btype == "u8:ptr" {
                return true;
            } else if btype == "char" || btype == "char:ptr" {
                return true;
            }
            return false;
        }
        Err(_) => {}
    }

    if is_binary_literal(epart) {
        let value = get_binary_literal_value(epart).unwrap();
        if value <= 255 {
            return true;
        } else {
            return false;
        }
    } else if is_hex_literal(epart) {
        let value = get_hex_literal_value(epart).unwrap();
        if value <= 255 {
            return true;
        } else {
            return false;
        }
    } else if is_uint_literal(epart) {
        let value = get_uint_literal_value(epart).unwrap();
        if value <= 255 {
            return true;
        } else {
            return false;
        }
    }

    return false;
}

pub fn get_u8_value_str(ln_no: u64, epart: &str, deref_okay: bool) -> Result<String, VError> {
    if !is_type_u8(ln_no, epart, deref_okay) {
        _ = errmsg(ln_no, &format!("Failed to get u8 value of `{}`.", epart));
        return Err(VError::Handled);
    }

    if is_binary_literal(epart) {
        return Ok(epart.to_string());
    } else if is_hex_literal(epart) {
        return Ok(epart.to_string());
    } else if is_uint_literal(epart) {
        return Ok(epart.to_string());
    } else if is_direct_deref(epart) {
        return Ok(get_direct_deref_str(epart));
    } else {
        return get::resolved_arg(ln_no, epart);
    }
}

pub fn is_type_u16(ln_no: u64, epart: &str, deref_okay: bool) -> bool {
    match evalpart::get_basetype(ln_no, epart, deref_okay, true) {
        Ok(btype) => {
            if btype == "u16" || btype == "u16:ptr" {
                return true;
            }
            return false;
        }
        Err(_) => {}
    }

    if is_binary_literal(epart) {
        let value = get_binary_literal_value(epart).unwrap();
        if value <= 0xFFFF {
            return true;
        } else {
            return false;
        }
    } else if is_hex_literal(epart) {
        let value = get_hex_literal_value(epart).unwrap();
        if value <= 0xFFFF {
            return true;
        } else {
            return false;
        }
    } else if is_uint_literal(epart) {
        let value = get_uint_literal_value(epart).unwrap();
        if value <= 0xFFFF {
            return true;
        } else {
            return false;
        }
    }

    return false;
}

pub fn get_u16_value_str(ln_no: u64, epart: &str, deref_okay: bool) -> Result<String, VError> {
    if !is_type_u16(ln_no, epart, deref_okay) {
        _ = errmsg(ln_no, &format!("Failed to get u16 value of `{}`.", epart));
        return Err(VError::Handled);
    }

    if is_binary_literal(epart) {
        return Ok(epart.to_string());
    } else if is_hex_literal(epart) {
        return Ok(epart.to_string());
    } else if is_uint_literal(epart) {
        return Ok(epart.to_string());
    } else if is_direct_deref(epart) {
        return Ok(get_direct_deref_str(epart));
    } else {
        return get::resolved_arg(ln_no, epart);
    }
}

pub fn is_type_u24(ln_no: u64, epart: &str, deref_okay: bool) -> bool {
    match evalpart::get_basetype(ln_no, epart, deref_okay, true) {
        Ok(btype) => {
            if btype == "u24" || btype == "u24:ptr" {
                return true;
            }
            return false;
        }
        Err(_) => {}
    }

    if is_binary_literal(epart) {
        let value = get_binary_literal_value(epart).unwrap();
        if value <= 0xFFFFFF {
            return true;
        } else {
            return false;
        }
    } else if is_hex_literal(epart) {
        let value = get_hex_literal_value(epart).unwrap();
        if value <= 0xFFFFFF {
            return true;
        } else {
            return false;
        }
    } else if is_uint_literal(epart) {
        let value = get_uint_literal_value(epart).unwrap();
        if value <= 0xFFFFFF {
            return true;
        } else {
            return false;
        }
    }

    return false;
}

pub fn get_u24_value_str(ln_no: u64, epart: &str, deref_okay: bool) -> Result<String, VError> {
    if !is_type_u24(ln_no, epart, deref_okay) {
        _ = errmsg(ln_no, &format!("Failed to get u24 value of `{}`.", epart));
        return Err(VError::Handled);
    }

    if is_binary_literal(epart) {
        return Ok(epart.to_string());
    } else if is_hex_literal(epart) {
        return Ok(epart.to_string());
    } else if is_uint_literal(epart) {
        return Ok(epart.to_string());
    } else if is_direct_deref(epart) {
        return Ok(get_direct_deref_str(epart));
    } else {
        return get::resolved_arg(ln_no, epart);
    }
}
