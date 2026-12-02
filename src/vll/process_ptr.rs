use crate::vll::outputs;

use crate::vll::line_part::LinePart;

use crate::vll::errmsg::errmsg;
use crate::vll::errmsg::VError;

fn as_type_bool(part: LinePart) -> Result<(), VError> {
    let globname: String;
    let varname = part.get_next().next;
    let mut u16_bytes: Vec<u8> = Vec::new();

    globname = format!("ptr__{}__{}", outputs::get_active_fn(), varname);

    u16_bytes.push(0);
    u16_bytes.push(0);

    outputs::set_var_index(&globname);
    outputs::varnames_append(&globname);
    outputs::vartypes_append("bool:ptr");
    outputs::varvalues_append(u16_bytes);

    return Ok(());
}

fn as_type_char(part: LinePart) -> Result<(), VError> {
    let globname: String;
    let varname = part.get_next().next;
    let mut u16_bytes: Vec<u8> = Vec::new();

    globname = format!("ptr__{}__{}", outputs::get_active_fn(), varname);

    u16_bytes.push(0);
    u16_bytes.push(0);

    outputs::set_var_index(&globname);
    outputs::varnames_append(&globname);
    outputs::vartypes_append("char:ptr");
    outputs::varvalues_append(u16_bytes);

    return Ok(());
}

fn as_type_i8(part: LinePart) -> Result<(), VError> {
    let globname: String;
    let varname = part.get_next().next;
    let mut ptr_bytes: Vec<u8> = Vec::new();

    globname = format!("ptr__{}__{}", outputs::get_active_fn(), varname);

    ptr_bytes.push(0);
    ptr_bytes.push(0);

    outputs::set_var_index(&globname);
    outputs::varnames_append(&globname);
    outputs::vartypes_append("i8:ptr");
    outputs::varvalues_append(ptr_bytes);

    return Ok(());
}

fn as_type_i16(part: LinePart) -> Result<(), VError> {
    let globname: String;
    let varname = part.get_next().next;
    let mut ptr_bytes: Vec<u8> = Vec::new();

    globname = format!("ptr__{}__{}", outputs::get_active_fn(), varname);

    ptr_bytes.push(0);
    ptr_bytes.push(0);

    outputs::set_var_index(&globname);
    outputs::varnames_append(&globname);
    outputs::vartypes_append("i16:ptr");
    outputs::varvalues_append(ptr_bytes);

    return Ok(());
}

fn as_type_i24(part: LinePart) -> Result<(), VError> {
    let globname: String;
    let varname = part.get_next().next;
    let mut ptr_bytes: Vec<u8> = Vec::new();

    globname = format!("ptr__{}__{}", outputs::get_active_fn(), varname);

    ptr_bytes.push(0);
    ptr_bytes.push(0);

    outputs::set_var_index(&globname);
    outputs::varnames_append(&globname);
    outputs::vartypes_append("i24:ptr");
    outputs::varvalues_append(ptr_bytes);

    return Ok(());
}

fn as_type_u8(part: LinePart) -> Result<(), VError> {
    let globname: String;
    let varname = part.get_next().next;
    let mut u16_bytes: Vec<u8> = Vec::new();

    globname = format!("ptr__{}__{}", outputs::get_active_fn(), varname);

    u16_bytes.push(0);
    u16_bytes.push(0);

    outputs::set_var_index(&globname);
    outputs::varnames_append(&globname);
    outputs::vartypes_append("u8:ptr");
    outputs::varvalues_append(u16_bytes);

    return Ok(());
}

fn as_type_u16(part: LinePart) -> Result<(), VError> {
    let globname: String;
    let varname = part.get_next().next;
    let mut u16_bytes: Vec<u8> = Vec::new();

    globname = format!("ptr__{}__{}", outputs::get_active_fn(), varname);

    u16_bytes.push(0);
    u16_bytes.push(0);

    outputs::set_var_index(&globname);
    outputs::varnames_append(&globname);
    outputs::vartypes_append("u16:ptr");
    outputs::varvalues_append(u16_bytes);

    return Ok(());
}

fn as_type_u24(part: LinePart) -> Result<(), VError> {
    let globname: String;
    let varname = part.get_next().next;
    let mut u24_bytes: Vec<u8> = Vec::new();

    globname = format!("ptr__{}__{}", outputs::get_active_fn(), varname);

    u24_bytes.push(0);
    u24_bytes.push(0);

    outputs::set_var_index(&globname);
    outputs::varnames_append(&globname);
    outputs::vartypes_append("u24:ptr");
    outputs::varvalues_append(u24_bytes);

    return Ok(());
}

fn as_type_file(part: LinePart) -> Result<(), VError> {
    let globname: String;
    let varname = part.get_next().next;
    let mut u16_bytes: Vec<u8> = Vec::new();

    globname = format!("ptr__{}__{}", outputs::get_active_fn(), varname);

    u16_bytes.push(0);
    u16_bytes.push(0);

    outputs::set_var_index(&globname);
    outputs::varnames_append(&globname);
    outputs::vartypes_append("file:ptr");
    outputs::varvalues_append(u16_bytes);

    return Ok(());
}

fn as_type_str(part: LinePart) -> Result<(), VError> {
    let globname: String;
    let varname = part.get_next().next;
    let mut u16_bytes: Vec<u8> = Vec::new();

    globname = format!("ptr__{}__{}", outputs::get_active_fn(), varname);

    u16_bytes.push(0);
    u16_bytes.push(0);

    outputs::set_var_index(&globname);
    outputs::varnames_append(&globname);
    outputs::vartypes_append("str:ptr");
    outputs::varvalues_append(u16_bytes);

    return Ok(());
}

fn as_type_str8(part: LinePart) -> Result<(), VError> {
    let globname: String;
    let varname = part.get_next().next;
    let mut u16_bytes: Vec<u8> = Vec::new();

    globname = format!("ptr__{}__{}", outputs::get_active_fn(), varname);

    u16_bytes.push(0);
    u16_bytes.push(0);

    outputs::set_var_index(&globname);
    outputs::varnames_append(&globname);
    outputs::vartypes_append("str8:ptr");
    outputs::varvalues_append(u16_bytes);

    return Ok(());
}

fn as_type_arr16(part: LinePart) -> Result<(), VError> {
    let basetype: String;
    let globname: String;
    let vartype: String;
    let varname = part.get_next().next;
    let mut u16_bytes: Vec<u8> = Vec::new();

    globname = format!("ptr__{}__{}", outputs::get_active_fn(), varname);
    basetype = part.next[12..].to_string();
    vartype = format!("array:{basetype}:ptr");

    u16_bytes.push(0);
    u16_bytes.push(0);

    outputs::set_var_index(&globname);
    outputs::varnames_append(&globname);
    outputs::vartypes_append(&vartype);
    outputs::varvalues_append(u16_bytes);

    return Ok(());
}

pub fn now(part: LinePart) -> Result<(), VError> {
    let active_fn: String;

    active_fn = outputs::get_active_fn();
    if active_fn.len() == 0 {
        return errmsg(part.ln_no, "var set outside of function.");
    }

    if part.next.starts_with("ptr__arr16__") {
        return as_type_arr16(part);
    } else if part.next == "ptr__bool" {
        return as_type_bool(part);
    } else if part.next == "ptr__char" {
        return as_type_char(part);
    } else if part.next == "ptr__i8" {
        return as_type_i8(part);
    } else if part.next == "ptr__i16" {
        return as_type_i16(part);
    } else if part.next == "ptr__i24" {
        return as_type_i24(part);
    } else if part.next == "ptr__u8" {
        return as_type_u8(part);
    } else if part.next == "ptr__u16" {
        return as_type_u16(part);
    } else if part.next == "ptr__u24" {
        return as_type_u24(part);
    } else if part.next == "ptr__str" {
        return as_type_str(part);
    } else if part.next == "ptr__str8" {
        return as_type_str8(part);
    } else if part.next == "ptr__file" {
        return as_type_file(part);
    } else {
        return errmsg(
            part.ln_no,
            &format!("Unhandled builtin function variant `{}`.", part.next),
        );
    }
}
