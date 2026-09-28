use crate::vhl::array;
use crate::vhl::outputs;
use crate::vhl::type_strings;

use crate::vhl::errmsg::errmsg;
use crate::vhl::errmsg::VError;

fn resolve_varname(supplied: &str) -> String {
    let resolved_arg: String;

    if outputs::varname_is_fn_arg_in_active_fn(supplied) {
        resolved_arg = format!(".{}", outputs::get_fn_arg_varname_in_active_fn(supplied));
    } else if outputs::varname_is_global_ref_in_active_fn(supplied) {
        let global_blk_name = outputs::get_global_blk_name_from_varname_in_active_fn(supplied);
        if supplied.contains("::") {
            let vname_parts: Vec<&str> = supplied.split("::").collect();
            let varname_only = vname_parts[1].to_string();
            resolved_arg = format!("..{}.{}", global_blk_name, varname_only);
        } else {
            resolved_arg = format!("..{}.{}", global_blk_name, supplied);
        }
    } else if outputs::get_vartype(supplied).is_some() {
        resolved_arg = format!(".{}", supplied);
    } else {
        resolved_arg = supplied.to_string();
    }

    return resolved_arg;
}

pub fn get_indexed_name(arg: &str) -> String {
    let mut indexed_name: String = "".to_string();

    //------------------------------------------------------------------------//
    // Get the indexable name.                                                //
    //------------------------------------------------------------------------//
    for c in arg.chars() {
        if c == '[' {
            break;
        } else {
            indexed_name.push(c);
        }
    }

    return indexed_name;
}

fn get_index_str(arg: &str) -> (String, bool) {
    let mut part: u8 = 0;
    let mut elem_index_str: String = "".to_string();
    let mut is_unsafe: bool = false;

    //------------------------------------------------------------------------//
    // Get the desired element index.                                         //
    //------------------------------------------------------------------------//
    for c in arg.chars() {
        match part {
            0 => {
                if c == '[' {
                    part += 1;
                    continue;
                }
            }
            1 => {
                if c == ']' {
                    break;
                } else {
                    elem_index_str.push(c);
                }
            }
            _ => {}
        }
    }

    if elem_index_str.starts_with("!!") {
        is_unsafe = true;
        elem_index_str = elem_index_str[2..].to_string();
    }

    return (elem_index_str.clone(), is_unsafe);
}

pub fn subbyte_no(epart: &str, ln_no: u64) -> Result<u8, VError> {
    if epart.ends_with("._b0") {
        return Ok(0);
    } else if epart.ends_with("._b1") {
        return Ok(1);
    } else if epart.ends_with("._b2") {
        return Ok(2);
    } else if epart.ends_with("._b3") {
        return Ok(3);
    } else {
        _ = errmsg(ln_no, &format!("Unsupported subbyte_no in `{}`", epart));
        return Err(VError::Handled);
    }
}

pub fn subbyte_varname(epart: &str) -> String {
    return epart[..epart.len() - 4].to_string();
}

pub fn indexable_base_type(ln_no: u64, arg: &str) -> Result<String, VError> {
    let base_type: String;
    let indexed_name: String = get_indexed_name(arg);

    let indexed_type = match outputs::get_vartype(&indexed_name) {
        Some(itype) => itype,
        None => {
            _ = errmsg(
                ln_no,
                &format!("Unable to determine vartype of `{}`", indexed_name),
            );
            return Err(VError::Handled);
        }
    };

    if indexed_type.starts_with("array,") {
        base_type = array::get_arraytype_basetype(ln_no, arg)?;
    } else if indexed_type == "slice,str" {
        base_type = "char".to_string();
    } else if indexed_type.starts_with("slice,") {
        base_type = indexed_type[6..].to_string();
    } else if indexed_type.starts_with("str,8") {
        base_type = "char".to_string();
    } else if indexed_type.starts_with("[]") {
        base_type = indexed_type[2..].to_string();
    } else {
        _ = errmsg(
            ln_no,
            &format!(
                "Unhandled vartype `{}` for getting basetype of `{}`",
                indexed_type, indexed_name
            ),
        );
        return Err(VError::Handled);
    }

    return Ok(base_type);
}

// this always sets `_temp_ptr` to point at the indexed value
pub fn get_slice_reference(
    ln_no: u64,
    arg: &str,
    basetype: &str,
    unique: bool,
    as_unsafe: bool,
) -> Result<(String, bool), VError> {
    let elem_index_str: String;
    let ind_is_unsafe: bool;
    let may_terminate: bool;
    let unsafe_tag: String;

    outputs::set_array_ptr_in_active_fn();

    let indexed_name: String = get_indexed_name(arg);
    let slicename_res: String = resolve_varname(&indexed_name);

    (elem_index_str, ind_is_unsafe) = get_index_str(arg);

    let index_vartype: Option<String> = match outputs::get_vartype(&elem_index_str) {
        Some(vtype) => Some(vtype),
        None => None,
    };

    let elem_index: u64 = match elem_index_str.parse::<u64>() {
        Ok(uint) => uint,
        Err(_) => 0,
    };

    let ptr_varname: String = match unique {
        true => outputs::get_unique_ptr_var(basetype).unwrap(),
        false => "_temp_ptr".to_string(),
    };

    if ind_is_unsafe || as_unsafe {
        may_terminate = false;
        unsafe_tag = "__unsafe".to_string();
    } else {
        may_terminate = true;
        unsafe_tag = "".to_string();
    }

    match index_vartype {
        Some(vtype) => {
            //----------------------------------------------------------------//
            // The slice is being indexed by a variable.                      //
            //----------------------------------------------------------------//
            match &vtype[..] {
                "u16" => {
                    outputs::lines_main_push(&format!(
                        "    ref__slice16{} .{} {} .{}",
                        unsafe_tag, ptr_varname, slicename_res, elem_index_str
                    ));
                }
                _ => {
                    _ = errmsg(
                        ln_no,
                        &format!(
                            "Vartype `{}` can not be used to index into slice; must be `u16`.",
                            vtype
                        ),
                    );
                    return Err(VError::Handled);
                }
            }
        }
        None => {
            //----------------------------------------------------------------//
            // The slice is being indexed by a number literal.                //
            //----------------------------------------------------------------//
            if elem_index > 0xFFFF {
                _ = errmsg(
                    ln_no,
                    &format!(
                        "Value `{}` exceeds maximum possible slice elements.",
                        elem_index
                    ),
                );
                return Err(VError::Handled);
            } else {
                outputs::lines_main_push(&format!(
                    "    ref__slice16{} .{} {} {}",
                    unsafe_tag, ptr_varname, slicename_res, elem_index
                ));
            }
        }
    }

    return Ok((ptr_varname, may_terminate));
}

fn value_reference(
    ln_no: u64,
    arg: &str,
    unique: bool,
    as_unsafe: bool,
) -> Result<(String, bool), VError> {
    let indexed_name: String = get_indexed_name(arg);
    let base_type = indexable_base_type(ln_no, arg)?;
    let indexed_type = match outputs::get_vartype(&indexed_name) {
        Some(itype) => itype,
        None => {
            _ = errmsg(
                ln_no,
                &format!("Unable to determine vartype of `{}`", indexed_name),
            );
            return Err(VError::Handled);
        }
    };

    if !as_unsafe {
        outputs::set_error_in_active_fn();
    }

    if indexed_type.starts_with("array,") {
        return array::get_reference(ln_no, arg, &base_type, unique, as_unsafe);
    } else if indexed_type.starts_with("slice,") {
        return get_slice_reference(ln_no, arg, &base_type, unique, as_unsafe);
    } else if indexed_type.starts_with("str,") {
        return type_strings::get_reference(ln_no, arg, unique, as_unsafe);
    } else if indexed_type.starts_with("[]") {
        return array::get_reference(ln_no, arg, &base_type, unique, as_unsafe);
    } else {
        _ = errmsg(
            ln_no,
            &format!(
                "Unhandled vartype `{}` for reference of `{}`",
                indexed_type, indexed_name,
            ),
        );
        return Err(VError::Handled);
    }
}

pub fn value_ptr(ln_no: u64, arg: &str, unique: bool, as_unsafe: bool) -> Result<String, VError> {
    let indexed_name: String = get_indexed_name(arg);

    let base_type = indexable_base_type(ln_no, arg)?;

    match &base_type[..] {
        "bool" => {}
        "char" => {}
        "u8" => {}
        "u16" => {}
        "u24" => {}
        "i8" => {}
        "i16" => {}
        "i24" => {}
        _ => {
            _ = errmsg(
                ln_no,
                &format!(
                    "Unable to get value pointer from `{}`; base type `{}` is unsupported.",
                    indexed_name, base_type
                ),
            );
            return Err(VError::Handled);
        }
    }

    let (uptr, _) = value_reference(ln_no, &arg, unique, as_unsafe)?;
    return Ok(uptr);
}

pub fn value(ln_no: u64, arg: &str) -> Result<String, VError> {
    let ret_name: String;
    let as_unsafe: bool = false;

    let indexed_name: String = get_indexed_name(arg);

    value_ptr(ln_no, arg, false, as_unsafe)?;

    let base_type = indexable_base_type(ln_no, arg)?;

    match &base_type[..] {
        "bool" => {
            outputs::mark_temptype_in_active_fn("var__bool _temp_bool");
            outputs::lines_main_push("    equals__bool_boolptr ._temp_bool ._temp_ptr");
            ret_name = "_temp_bool".to_string();
        }
        "char" => {
            outputs::mark_temptype_in_active_fn("var__char _temp_char");
            outputs::lines_main_push("    equals__u8_u8ptr ._temp_char ._temp_ptr");
            ret_name = "_temp_char".to_string();
        }
        "u8" => {
            outputs::mark_temptype_in_active_fn("var__u8 _temp_u8");
            outputs::lines_main_push("    equals__u8_u8ptr ._temp_u8 ._temp_ptr");
            ret_name = "_temp_u8".to_string();
        }
        "u16" => {
            outputs::mark_temptype_in_active_fn("var__u16 _temp_u16");
            outputs::lines_main_push("    equals__u16_u16ptr ._temp_u16 ._temp_ptr");
            ret_name = "_temp_u16".to_string();
        }
        "u24" => {
            outputs::mark_temptype_in_active_fn("var__u24 _temp_u24");
            outputs::lines_main_push("    equals__u24_u24ptr ._temp_u24 ._temp_ptr");
            ret_name = "_temp_u24".to_string();
        }
        "i8" => {
            outputs::mark_temptype_in_active_fn("var__i8 _temp_i8");
            outputs::lines_main_push("    equals__i8_i8ptr ._temp_i8 ._temp_ptr");
            ret_name = "_temp_i8".to_string();
        }
        "i16" => {
            outputs::mark_temptype_in_active_fn("var__i16 _temp_i16");
            outputs::lines_main_push("    equals__i16_i16ptr ._temp_i16 ._temp_ptr");
            ret_name = "_temp_i16".to_string();
        }
        "i24" => {
            outputs::mark_temptype_in_active_fn("var__i24 _temp_i24");
            outputs::lines_main_push("    equals__i24_i24ptr ._temp_i24 ._temp_ptr");
            ret_name = "_temp_i24".to_string();
        }
        _ => {
            _ = errmsg(
                ln_no,
                &format!(
                    "Unable to get value pointer from `{}`; base type `{}` is unsupported.",
                    indexed_name, base_type
                ),
            );
            return Err(VError::Handled);
        }
    }
    return Ok(ret_name);
}

pub fn resolved_arg(ln_no: u64, arg: &str) -> Result<String, VError> {
    let resolved_arg: String;

    if array::arg_is_array(&arg) {
        resolved_arg = format!(".{}", value(ln_no, &arg)?);
    } else if type_strings::arg_is_strings_index(&arg) {
        resolved_arg = format!(".{}", value(ln_no, &arg)?);
    } else if outputs::varname_is_fn_arg_in_active_fn(arg) {
        resolved_arg = format!(".{}", outputs::get_fn_arg_varname_in_active_fn(arg));
    } else {
        resolved_arg = resolve_varname(arg)
    }

    return Ok(resolved_arg);
}
