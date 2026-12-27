use crate::vll::get;
use crate::vll::outputs;

use crate::vll::errmsg::errmsg;
use crate::vll::line_part::LinePart;

pub fn resolve_str8(part: LinePart) -> Option<(String, String, LinePart)> {
    let resolved: String;
    let value_str: String;
    let mut str_bytes: Vec<u8> = Vec::new();
    let rem_part: LinePart;

    match part.get_next_str() {
        Some(next_part) => {
            rem_part = next_part.get_next();
            value_str = next_part.next;
        }
        None => {
            _ = errmsg(part.ln_no, "Malformed string.");
            return None;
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
    return Some((resolved, value_str, rem_part));
}

pub fn resolve_str16(part: LinePart) -> Option<(String, String, LinePart)> {
    let resolved: String;
    let value_str: String;
    let mut str_bytes: Vec<u8> = Vec::new();
    let rem_part: LinePart;

    match part.get_next_str() {
        Some(next_part) => {
            rem_part = next_part.get_next();
            value_str = next_part.next;
        }
        None => {
            _ = errmsg(part.ln_no, "Malformed string.");
            return None;
        }
    }

    let stop = value_str.len() - 1;
    let str_data = &value_str[1..stop];
    for byte in str_data.bytes() {
        str_bytes.push(byte);
    }

    // Check if it is possible to de-duplicate a string literal.
    match outputs::get_str16_literal_varname(&str_bytes) {
        Some(res) => resolved = res,
        None => {
            resolved = get::unique_str16_varname();

            outputs::set_var_index(&resolved);
            outputs::varnames_append(&resolved);
            outputs::vartypes_append("str16");

            outputs::varvalues_append(str_bytes);
        }
    };
    return Some((resolved, value_str, rem_part));
}
