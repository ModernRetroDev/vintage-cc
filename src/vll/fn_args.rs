use crate::vll::errmsg::errmsg;
use crate::vll::errmsg::VError;
use crate::vll::get;
use crate::vll::outputs;

use crate::vll::line_part::LinePart;

fn errmsg_str(line_no: u64, msg: &str) -> Result<String, VError> {
    errmsg(line_no, msg)?;
    return Err(VError::Handled);
}

fn is_binary_literal(part: &LinePart) -> bool {
    let mut is_binary_lit: bool = false;
    if !part.next.starts_with("0b") {
        return false;
    }

    for c in part.next[2..].chars() {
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
fn is_hex_literal(part: &LinePart) -> bool {
    let mut is_hex_lit: bool = false;
    if !part.next.starts_with("0x") {
        return false;
    }

    for c in part.next[2..].chars() {
        if c.is_ascii_hexdigit() {
            is_hex_lit = true;
            continue;
        } else {
            return false;
        }
    }
    return is_hex_lit;
}
fn is_iint_literal(part: &LinePart) -> bool {
    let mut is_iint_lit: bool = false;
    let mut first: bool = true;

    for c in part.next.chars() {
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
fn is_uint_literal(part: &LinePart) -> bool {
    let mut is_uint_lit: bool = false;

    for c in part.next.chars() {
        if c.is_digit(10) {
            is_uint_lit = true;
            continue;
        } else {
            return false;
        }
    }
    return is_uint_lit;
}
fn is_char_literal(part: &LinePart) -> bool {
    let mut ctr: usize = 0;
    let mut escaped: bool = false;

    if !part.next.starts_with("'") {
        return false;
    }

    for c in part.next[1..].chars() {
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

fn get_binary_literal_value(part: &LinePart) -> Option<u64> {
    let mut value: u64 = 0;
    let mut bit_worth: u64 = 1;

    let reversed: String = part.next.chars().rev().collect::<String>();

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
fn get_hex_literal_value(part: &LinePart) -> Option<u64> {
    let mut value: u64 = 0;
    let mut bit_worth: u64 = 1;
    let mut nextval: u64;

    let reversed: String = part.next.chars().rev().collect::<String>();

    for c in reversed.chars() {
        if c == 'x' {
            break;
        }
        match c {
            'x' => {
                break;
            }
            '0' => {
                nextval = 0;
            }
            '1' => {
                nextval = 1;
            }
            '2' => {
                nextval = 2;
            }
            '3' => {
                nextval = 3;
            }
            '4' => {
                nextval = 4;
            }
            '5' => {
                nextval = 5;
            }
            '6' => {
                nextval = 6;
            }
            '7' => {
                nextval = 7;
            }
            '8' => {
                nextval = 8;
            }
            '9' => {
                nextval = 9;
            }
            'a' | 'A' => {
                nextval = 10;
            }
            'b' | 'B' => {
                nextval = 11;
            }
            'c' | 'C' => {
                nextval = 12;
            }
            'd' | 'D' => {
                nextval = 13;
            }
            'e' | 'E' => {
                nextval = 14;
            }
            'f' | 'F' => {
                nextval = 15;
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
fn get_iint_literal_value(part: &LinePart) -> Option<i64> {
    match part.next.parse::<i64>() {
        Ok(value) => {
            return Some(value);
        }
        Err(_) => {
            return None;
        }
    }
}
fn get_iint_literal_value_as_str(part: &LinePart, itype: &str) -> Option<String> {
    let ival: i64 = match part.next.parse::<i64>() {
        Ok(value) => value,
        Err(_) => {
            return None;
        }
    };

    if ival < 0 {
        match itype {
            "i8" => {
                let mut vmod: i64 = -ival;
                vmod -= 1;
                let mut v8: u8 = vmod as u8;
                v8 ^= 0xFF;
                v8 |= 0b10000000;
                return Some(format!("${:02X?}", v8));
            }
            "i16" => {
                let mut vmod: i64 = -ival;
                vmod -= 1;
                let mut v16: u16 = vmod as u16;
                v16 ^= 0xFFFF;
                v16 |= 0b1000000000000000;
                return Some(format!("${:04X?}", v16));
            }
            "i24" => {
                let mut vmod: i64 = -ival;
                vmod -= 1;
                let mut v24: u32 = vmod as u32;
                v24 ^= 0xFFFFFF;
                v24 |= 0b100000000000000000000000;
                return Some(format!("${:06X?}", v24));
            }
            _ => return None,
        }
    } else {
        // ival is positive
        match itype {
            "i8" => {
                let v8: u8 = ival as u8;
                return Some(format!("${:02X?}", v8));
            }
            "i16" => {
                let v16: u16 = ival as u16;
                return Some(format!("${:04X?}", v16));
            }
            "i24" => {
                let v24: u32 = ival as u32;
                return Some(format!("${:06X?}", v24));
            }
            _ => return None,
        }
    }
}
fn get_uint_literal_value(part: &LinePart) -> Option<u64> {
    match part.next.parse::<u64>() {
        Ok(value) => {
            return Some(value);
        }
        Err(_) => {
            return None;
        }
    }
}
fn get_char_literal_value(part: &LinePart) -> Option<String> {
    let mut ctr: usize = 0;
    let mut escaped: bool = false;
    let mut the_char: char = ' ';

    for c in part.next[1..].chars() {
        if ctr == 0 && c == '\\' {
            escaped = true;
        } else {
            the_char = c;
            break;
        }

        ctr += 1;
    }

    if escaped {
        the_char = match the_char {
            'n' => '\n',
            'r' => '\r',
            't' => '\t',
            '\\' => '\\',
            '"' => '"',
            _ => the_char,
        }
    }

    let hex_char = format!("${:02X}", the_char as u8);

    return Some(hex_char);
}

pub fn is_type_char(part: &LinePart) -> bool {
    if part.is_varname() {
        let part_res = get::var_fullname(&part.next);
        //--------------------------------------------------------------------//
        // Extract the variable name                                          //
        //--------------------------------------------------------------------//
        let vartype: String;
        match outputs::get_vartype(&part_res) {
            Some(vtype) => {
                vartype = vtype;
            }
            None => {
                return false;
            }
        }
        if vartype == "u8" || vartype == "char" {
            return true;
        }
        return false;
    } else if is_char_literal(&part) {
        return true;
    } else if is_binary_literal(&part) {
        let value = get_binary_literal_value(&part).unwrap();
        if value <= 255 {
            return true;
        } else {
            return false;
        }
    } else if is_hex_literal(&part) {
        let value = get_hex_literal_value(&part).unwrap();
        if value <= 255 {
            return true;
        } else {
            return false;
        }
    } else if is_uint_literal(&part) {
        let value = get_uint_literal_value(&part).unwrap();
        if value <= 255 {
            return true;
        } else {
            return false;
        }
    }

    return false;
}

pub fn get_char_value_str(part: &LinePart) -> Result<String, VError> {
    if !is_type_char(part) {
        return errmsg_str(
            part.ln_no,
            &format!("Expected a char type; got `{}` instead.", part.next),
        );
    }

    if part.is_varname() {
        return Ok(get::var_fullname(&part.next));
    } else if is_char_literal(&part) {
        match get_char_literal_value(&part) {
            Some(value) => {
                return Ok(format!("#{}", value));
            }
            None => {
                return errmsg_str(
                    part.ln_no,
                    &format!("Failed to get u8 value of `{}`", part.next),
                );
            }
        };
    } else if is_binary_literal(&part) {
        match get_binary_literal_value(&part) {
            Some(value) => {
                return Ok(format!("#{}", value));
            }
            None => {
                return errmsg_str(
                    part.ln_no,
                    &format!("Failed to get u8 value of `{}`", part.next),
                );
            }
        };
    } else if is_hex_literal(&part) {
        match get_hex_literal_value(&part) {
            Some(value) => {
                return Ok(format!("#{}", value));
            }
            None => {
                return errmsg_str(
                    part.ln_no,
                    &format!("Failed to get u8 value of `{}`", part.next),
                );
            }
        };
    } else if is_uint_literal(&part) {
        match get_uint_literal_value(&part) {
            Some(value) => {
                return Ok(format!("#{}", value));
            }
            None => {
                return errmsg_str(
                    part.ln_no,
                    &format!("Failed to get u8 value of `{}`", part.next),
                );
            }
        };
    }

    return errmsg_str(
        part.ln_no,
        &format!("Failed to get u8 value of `{}`", part.next),
    );
}

pub fn is_type_i8ptr(part: &LinePart) -> bool {
    if part.is_varname() {
        let part_res = get::var_fullname(&part.next);
        //--------------------------------------------------------------------//
        // Extract the variable name                                          //
        //--------------------------------------------------------------------//
        let vartype: String;
        match outputs::get_vartype(&part_res) {
            Some(vtype) => {
                vartype = vtype;
            }
            None => {
                return false;
            }
        }
        if vartype == "i8:ptr" {
            return true;
        }
    }

    return false;
}

pub fn get_i8ptr_str(part: &LinePart) -> Option<String> {
    if !is_type_i8ptr(part) {
        return None;
    }

    if part.is_varname() {
        return Some(get::var_fullname(&part.next));
    }

    return None;
}

pub fn is_type_i8(part: &LinePart) -> bool {
    if part.is_varname() {
        let part_res = get::var_fullname(&part.next);
        //--------------------------------------------------------------------//
        // Extract the variable name                                          //
        //--------------------------------------------------------------------//
        let vartype: String;
        match outputs::get_vartype(&part_res) {
            Some(vtype) => {
                vartype = vtype;
            }
            None => {
                return false;
            }
        }
        if vartype == "i8" {
            return true;
        }
        return false;
    } else if is_binary_literal(&part) {
        let value = get_binary_literal_value(&part).unwrap();
        if value <= 127 {
            return true;
        } else {
            return false;
        }
    } else if is_hex_literal(&part) {
        let value = get_hex_literal_value(&part).unwrap();
        if value <= 127 {
            return true;
        } else {
            return false;
        }
    } else if is_iint_literal(&part) {
        let value = get_iint_literal_value(&part).unwrap();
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

pub fn is_iint_value_negative(part: &LinePart) -> bool {
    if !is_type_i24(part) {
        return false;
    }
    let ival: i64 = match part.next.parse::<i64>() {
        Ok(value) => value,
        Err(_) => return false,
    };

    if ival < 0 {
        return true;
    } else {
        return false;
    }
}

pub fn get_i8_value_str(part: &LinePart) -> Result<String, VError> {
    if !is_type_i8(part) {
        return errmsg_str(
            part.ln_no,
            &format!("Expected an i8 type; got `{}` instead.", part.next),
        );
    }

    if part.is_varname() {
        return Ok(get::var_fullname(&part.next));
    } else if is_binary_literal(&part) {
        match get_binary_literal_value(&part) {
            Some(value) => {
                return Ok(format!("#{}", value));
            }
            None => {
                return errmsg_str(
                    part.ln_no,
                    &format!("Failed to get i8 value of `{}`", part.next),
                );
            }
        };
    } else if is_hex_literal(&part) {
        match get_hex_literal_value(&part) {
            Some(value) => {
                return Ok(format!("#{}", value));
            }
            None => {
                return errmsg_str(
                    part.ln_no,
                    &format!("Failed to get i8 value of `{}`", part.next),
                );
            }
        };
    } else if is_iint_literal(&part) {
        match get_iint_literal_value_as_str(&part, "i8") {
            Some(value) => {
                return Ok(format!("#{}", value));
            }
            None => {
                return errmsg_str(
                    part.ln_no,
                    &format!("Failed to get i8 value of `{}`", part.next),
                );
            }
        };
    }

    return errmsg_str(
        part.ln_no,
        &format!("Failed to get i8 value of `{}`", part.next),
    );
}

pub fn is_type_i16(part: &LinePart) -> bool {
    if part.is_varname() {
        let part_res = get::var_fullname(&part.next);
        //--------------------------------------------------------------------//
        // Extract the variable name                                          //
        //--------------------------------------------------------------------//
        let vartype: String;
        match outputs::get_vartype(&part_res) {
            Some(vtype) => {
                vartype = vtype;
            }
            None => {
                return false;
            }
        }
        if vartype == "i16" {
            return true;
        }
        return false;
    } else if is_binary_literal(&part) {
        let value = get_binary_literal_value(&part).unwrap();
        if value <= 32767 {
            return true;
        } else {
            return false;
        }
    } else if is_hex_literal(&part) {
        let value = get_hex_literal_value(&part).unwrap();
        if value <= 32767 {
            return true;
        } else {
            return false;
        }
    } else if is_iint_literal(&part) {
        let value = get_iint_literal_value(&part).unwrap();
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

pub fn get_i16_value_str(part: &LinePart) -> Result<String, VError> {
    if !is_type_i16(part) {
        return errmsg_str(
            part.ln_no,
            &format!("Expected an i16 type; got `{}` instead.", part.next),
        );
    }

    if part.is_varname() {
        return Ok(get::var_fullname(&part.next));
    } else if is_binary_literal(&part) {
        match get_binary_literal_value(&part) {
            Some(value) => {
                return Ok(format!("#{}", value));
            }
            None => {
                return errmsg_str(
                    part.ln_no,
                    &format!("Failed to get i16 value of `{}`", part.next),
                );
            }
        };
    } else if is_hex_literal(&part) {
        match get_hex_literal_value(&part) {
            Some(value) => {
                return Ok(format!("#{}", value));
            }
            None => {
                return errmsg_str(
                    part.ln_no,
                    &format!("Failed to get i16 value of `{}`", part.next),
                );
            }
        };
    } else if is_iint_literal(&part) {
        match get_iint_literal_value_as_str(&part, "i16") {
            Some(value) => {
                return Ok(format!("#{}", value));
            }
            None => {
                return errmsg_str(
                    part.ln_no,
                    &format!("Failed to get i16 value of `{}`", part.next),
                );
            }
        };
    }

    return errmsg_str(
        part.ln_no,
        &format!("Failed to get i16 value of `{}`", part.next),
    );
}

pub fn is_type_i16ptr(part: &LinePart) -> bool {
    if part.is_varname() {
        let part_res = get::var_fullname(&part.next);
        //--------------------------------------------------------------------//
        // Extract the variable name                                          //
        //--------------------------------------------------------------------//
        let vartype: String;
        match outputs::get_vartype(&part_res) {
            Some(vtype) => {
                vartype = vtype;
            }
            None => {
                return false;
            }
        }
        if vartype == "i16:ptr" {
            return true;
        }
    }

    return false;
}

pub fn get_i16ptr_str(part: &LinePart) -> Option<String> {
    if !is_type_i16ptr(part) {
        return None;
    }

    if part.is_varname() {
        return Some(get::var_fullname(&part.next));
    }

    return None;
}

pub fn is_type_i24(part: &LinePart) -> bool {
    if part.is_varname() {
        let part_res = get::var_fullname(&part.next);
        //--------------------------------------------------------------------//
        // Extract the variable name                                          //
        //--------------------------------------------------------------------//
        let vartype: String;
        match outputs::get_vartype(&part_res) {
            Some(vtype) => {
                vartype = vtype;
            }
            None => {
                return false;
            }
        }
        if vartype == "i24" {
            return true;
        }
        return false;
    } else if is_binary_literal(&part) {
        let value = get_binary_literal_value(&part).unwrap();
        if value <= 8388607 {
            return true;
        } else {
            return false;
        }
    } else if is_hex_literal(&part) {
        let value = get_hex_literal_value(&part).unwrap();
        if value <= 8388607 {
            return true;
        } else {
            return false;
        }
    } else if is_iint_literal(&part) {
        let value = get_iint_literal_value(&part).unwrap();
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

pub fn get_i24_value_str(part: &LinePart) -> Result<String, VError> {
    if !is_type_i24(part) {
        return errmsg_str(
            part.ln_no,
            &format!("Expected an i24 type; got `{}` instead.", part.next),
        );
    }

    if part.is_varname() {
        return Ok(get::var_fullname(&part.next));
    } else if is_binary_literal(&part) {
        match get_binary_literal_value(&part) {
            Some(value) => {
                return Ok(format!("#{}", value));
            }
            None => {
                return errmsg_str(
                    part.ln_no,
                    &format!("Failed to get i24 value of `{}`", part.next),
                );
            }
        };
    } else if is_hex_literal(&part) {
        match get_hex_literal_value(&part) {
            Some(value) => {
                return Ok(format!("#{}", value));
            }
            None => {
                return errmsg_str(
                    part.ln_no,
                    &format!("Failed to get i24 value of `{}`", part.next),
                );
            }
        };
    } else if is_iint_literal(&part) {
        match get_iint_literal_value_as_str(&part, "i24") {
            Some(value) => {
                return Ok(format!("#{}", value));
            }
            None => {
                return errmsg_str(
                    part.ln_no,
                    &format!("Failed to get i24 value of `{}`", part.next),
                );
            }
        };
    }

    return errmsg_str(
        part.ln_no,
        &format!("Failed to get i24 value of `{}`", part.next),
    );
}

pub fn is_type_i24ptr(part: &LinePart) -> bool {
    if part.is_varname() {
        let part_res = get::var_fullname(&part.next);
        //--------------------------------------------------------------------//
        // Extract the variable name                                          //
        //--------------------------------------------------------------------//
        let vartype: String;
        match outputs::get_vartype(&part_res) {
            Some(vtype) => {
                vartype = vtype;
            }
            None => {
                return false;
            }
        }
        if vartype == "i24:ptr" {
            return true;
        }
    }

    return false;
}

pub fn get_i24ptr_str(part: &LinePart) -> Option<String> {
    if !is_type_i24ptr(part) {
        return None;
    }

    if part.is_varname() {
        return Some(get::var_fullname(&part.next));
    }

    return None;
}

pub fn is_type_u8ptr(part: &LinePart) -> bool {
    if part.is_varname() {
        let part_res = get::var_fullname(&part.next);
        //--------------------------------------------------------------------//
        // Extract the variable name                                          //
        //--------------------------------------------------------------------//
        let vartype: String;
        match outputs::get_vartype(&part_res) {
            Some(vtype) => {
                vartype = vtype;
            }
            None => {
                return false;
            }
        }
        if vartype == "u8:ptr" {
            return true;
        }
    }

    return false;
}

pub fn get_u8ptr_str(part: &LinePart) -> Option<String> {
    if !is_type_u8ptr(part) {
        return None;
    }

    if part.is_varname() {
        return Some(get::var_fullname(&part.next));
    }

    return None;
}

pub fn is_type_u8(part: &LinePart) -> bool {
    if part.is_varname() {
        let part_res = get::var_fullname(&part.next);
        //--------------------------------------------------------------------//
        // Extract the variable name                                          //
        //--------------------------------------------------------------------//
        let vartype: String;
        match outputs::get_vartype(&part_res) {
            Some(vtype) => {
                vartype = vtype;
            }
            None => {
                return false;
            }
        }
        if vartype == "u8" || vartype == "char" {
            return true;
        }
        return false;
    } else if is_binary_literal(&part) {
        let value = get_binary_literal_value(&part).unwrap();
        if value <= 255 {
            return true;
        } else {
            return false;
        }
    } else if is_hex_literal(&part) {
        let value = get_hex_literal_value(&part).unwrap();
        if value <= 255 {
            return true;
        } else {
            return false;
        }
    } else if is_uint_literal(&part) {
        let value = get_uint_literal_value(&part).unwrap();
        if value <= 255 {
            return true;
        } else {
            return false;
        }
    }

    return false;
}

pub fn get_u8_value_str(part: &LinePart) -> Result<String, VError> {
    if !is_type_u8(part) {
        return errmsg_str(
            part.ln_no,
            &format!("Expected a u8 type; got `{}` instead.", part.next),
        );
    }

    if part.is_varname() {
        return Ok(get::var_fullname(&part.next));
    } else if is_binary_literal(&part) {
        match get_binary_literal_value(&part) {
            Some(value) => {
                return Ok(format!("#{}", value));
            }
            None => {
                return errmsg_str(
                    part.ln_no,
                    &format!("Failed to get u8 value of `{}`", part.next),
                );
            }
        };
    } else if is_hex_literal(&part) {
        match get_hex_literal_value(&part) {
            Some(value) => {
                return Ok(format!("#{}", value));
            }
            None => {
                return errmsg_str(
                    part.ln_no,
                    &format!("Failed to get u8 value of `{}`", part.next),
                );
            }
        };
    } else if is_uint_literal(&part) {
        match get_uint_literal_value(&part) {
            Some(value) => {
                return Ok(format!("#{}", value));
            }
            None => {
                return errmsg_str(
                    part.ln_no,
                    &format!("Failed to get u8 value of `{}`", part.next),
                );
            }
        };
    }

    return errmsg_str(
        part.ln_no,
        &format!("Failed to get u8 value of `{}`", part.next),
    );
}

pub fn is_type_u16(part: &LinePart) -> bool {
    if part.is_varname() {
        let part_res = get::var_fullname(&part.next);
        //--------------------------------------------------------------------//
        // Extract the variable name                                          //
        //--------------------------------------------------------------------//
        let vartype: String;
        match outputs::get_vartype(&part_res) {
            Some(vtype) => {
                vartype = vtype;
            }
            None => {
                return false;
            }
        }
        if vartype == "u16" {
            return true;
        }
        return false;
    } else if is_binary_literal(&part) {
        let value = get_binary_literal_value(&part).unwrap();
        if value <= 0xFFFF {
            return true;
        } else {
            return false;
        }
    } else if is_hex_literal(&part) {
        let value = get_hex_literal_value(&part).unwrap();
        if value <= 0xFFFF {
            return true;
        } else {
            return false;
        }
    } else if is_uint_literal(&part) {
        let value = get_uint_literal_value(&part).unwrap();
        if value <= 0xFFFF {
            return true;
        } else {
            return false;
        }
    }

    return false;
}

pub fn get_u16_value_str(part: &LinePart) -> Result<String, VError> {
    if !is_type_u16(part) {
        return errmsg_str(
            part.ln_no,
            &format!("Expected a u16 type; got `{}` instead.", part.next),
        );
    }

    if part.is_varname() {
        return Ok(get::var_fullname(&part.next));
    } else if is_binary_literal(&part) {
        match get_binary_literal_value(&part) {
            Some(value) => {
                return Ok(format!("#{}", value));
            }
            None => {
                return errmsg_str(
                    part.ln_no,
                    &format!("Failed to get u16 value of `{}`", part.next),
                );
            }
        };
    } else if is_hex_literal(&part) {
        match get_hex_literal_value(&part) {
            Some(value) => {
                return Ok(format!("#{}", value));
            }
            None => {
                return errmsg_str(
                    part.ln_no,
                    &format!("Failed to get u16 value of `{}`", part.next),
                );
            }
        };
    } else if is_uint_literal(&part) {
        match get_uint_literal_value(&part) {
            Some(value) => {
                return Ok(format!("#{}", value));
            }
            None => {
                return errmsg_str(
                    part.ln_no,
                    &format!("Failed to get u16 value of `{}`", part.next),
                );
            }
        };
    }

    return errmsg_str(
        part.ln_no,
        &format!("Failed to get u16 value of `{}`", part.next),
    );
}

pub fn is_type_u16ptr(part: &LinePart) -> bool {
    if part.is_varname() {
        let part_res = get::var_fullname(&part.next);
        //--------------------------------------------------------------------//
        // Extract the variable name                                          //
        //--------------------------------------------------------------------//
        let vartype: String;
        match outputs::get_vartype(&part_res) {
            Some(vtype) => {
                vartype = vtype;
            }
            None => {
                return false;
            }
        }
        if vartype == "u16:ptr" {
            return true;
        }
    }

    return false;
}

pub fn get_u16ptr_str(part: &LinePart) -> Option<String> {
    if !is_type_u16ptr(part) {
        return None;
    }

    if part.is_varname() {
        return Some(get::var_fullname(&part.next));
    }

    return None;
}

pub fn is_type_u24(part: &LinePart) -> bool {
    if part.is_varname() {
        let part_res = get::var_fullname(&part.next);
        //--------------------------------------------------------------------//
        // Extract the variable name                                          //
        //--------------------------------------------------------------------//
        let vartype: String;
        match outputs::get_vartype(&part_res) {
            Some(vtype) => {
                vartype = vtype;
            }
            None => {
                return false;
            }
        }
        if vartype == "u24" {
            return true;
        }
        return false;
    } else if is_binary_literal(&part) {
        let value = get_binary_literal_value(&part).unwrap();
        if value <= 0xFFFFFF {
            return true;
        } else {
            return false;
        }
    } else if is_hex_literal(&part) {
        let value = get_hex_literal_value(&part).unwrap();
        if value <= 0xFFFFFF {
            return true;
        } else {
            return false;
        }
    } else if is_uint_literal(&part) {
        let value = get_uint_literal_value(&part).unwrap();
        if value <= 0xFFFFFF {
            return true;
        } else {
            return false;
        }
    }

    return false;
}

pub fn get_u24_value_str(part: &LinePart) -> Result<String, VError> {
    if !is_type_u24(part) {
        return errmsg_str(
            part.ln_no,
            &format!("Expected a u24 type; got `{}` instead.", part.next),
        );
    }

    if part.is_varname() {
        return Ok(get::var_fullname(&part.next));
    } else if is_binary_literal(&part) {
        match get_binary_literal_value(&part) {
            Some(value) => {
                return Ok(format!("#{}", value));
            }
            None => {
                return errmsg_str(
                    part.ln_no,
                    &format!("Failed to get u24 value of `{}`", part.next),
                );
            }
        };
    } else if is_hex_literal(&part) {
        match get_hex_literal_value(&part) {
            Some(value) => {
                return Ok(format!("#{}", value));
            }
            None => {
                return errmsg_str(
                    part.ln_no,
                    &format!("Failed to get u24 value of `{}`", part.next),
                );
            }
        };
    } else if is_uint_literal(&part) {
        match get_uint_literal_value(&part) {
            Some(value) => {
                return Ok(format!("#{}", value));
            }
            None => {
                return errmsg_str(
                    part.ln_no,
                    &format!("Failed to get u24 value of `{}`", part.next),
                );
            }
        };
    }

    return errmsg_str(
        part.ln_no,
        &format!("Failed to get u24 value of `{}`", part.next),
    );
}

pub fn is_type_u24ptr(part: &LinePart) -> bool {
    if part.is_varname() {
        let part_res = get::var_fullname(&part.next);
        //--------------------------------------------------------------------//
        // Extract the variable name                                          //
        //--------------------------------------------------------------------//
        let vartype: String;
        match outputs::get_vartype(&part_res) {
            Some(vtype) => {
                vartype = vtype;
            }
            None => {
                return false;
            }
        }
        if vartype == "u24:ptr" {
            return true;
        }
    }

    return false;
}

pub fn get_u24ptr_str(part: &LinePart) -> Option<String> {
    if !is_type_u24ptr(part) {
        return None;
    }

    if part.is_varname() {
        return Some(get::var_fullname(&part.next));
    }

    return None;
}

pub fn is_type_ptr(part: &LinePart) -> bool {
    if part.is_varname() {
        let part_res = get::var_fullname(&part.next);
        //--------------------------------------------------------------------//
        // Extract the variable name                                          //
        //--------------------------------------------------------------------//
        let vartype: String;
        match outputs::get_vartype(&part_res) {
            Some(vtype) => {
                vartype = vtype;
            }
            None => {
                return false;
            }
        }
        if vartype.ends_with(":ptr") {
            return true;
        }
    }

    return false;
}
