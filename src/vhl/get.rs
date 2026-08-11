use crate::vhl::array;
use crate::vhl::outputs;
use crate::vhl::type_strings;

use crate::vhl::errmsg::errmsg;

fn resolve_varname(supplied: &str) -> String {
    let resolved_arg: String;

    if outputs::varname_is_fn_arg_in_active_fn(supplied) {
        resolved_arg = format!(".{}", outputs::get_fn_arg_varname_in_active_fn(supplied));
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

pub fn indexable_base_type(ln_no: u64, arg: &str) -> Option<String> {
    let base_type: String;
    let indexed_name: String = get_indexed_name(arg);

    let indexed_type = match outputs::get_vartype(&indexed_name) {
        Some(itype) => itype,
        None => {
            println!("Unable to determine vartype of `{}`", indexed_name);
            return None;
        }
    };

    if indexed_type.starts_with("array,") {
        match array::get_arraytype_basetype(ln_no, arg) {
            Some(btype) => base_type = btype.clone(),
            None => {
                println!("Unable to determine basetype of `{}`", indexed_name);
                return None;
            }
        }
    } else if indexed_type == "slice,str" {
        base_type = "char".to_string();
    } else if indexed_type.starts_with("slice,") {
        base_type = indexed_type[6..].to_string();
    } else if indexed_type.starts_with("str,8") {
        base_type = "char".to_string();
    } else if indexed_type.starts_with("[]") {
        base_type = indexed_type[2..].to_string();
    } else {
        println!(
            "Unhandled vartype `{}` for getting basetype of `{}`",
            indexed_type, indexed_name
        );
        return None;
    }

    return Some(base_type);
}

// this always sets `_temp_ptr` to point at the indexed value
pub fn get_slice_reference(
    ln_no: u64,
    arg: &str,
    basetype: &str,
    unique: bool,
    as_unsafe: bool,
) -> Option<(String, bool)> {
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
                    errmsg(
                        ln_no,
                        &format!(
                            "Vartype `{}` can not be used to index into slice; must be `u16`.",
                            vtype
                        ),
                    );
                    return None;
                }
            }
        }
        None => {
            //----------------------------------------------------------------//
            // The slice is being indexed by a number literal.                //
            //----------------------------------------------------------------//
            if elem_index > 0xFFFF {
                errmsg(
                    ln_no,
                    &format!(
                        "Value `{}` exceeds maximum possible slice elements.",
                        elem_index
                    ),
                );
                return None;
            } else {
                outputs::lines_main_push(&format!(
                    "    ref__slice16{} .{} {} {}",
                    unsafe_tag, ptr_varname, slicename_res, elem_index
                ));
            }
        }
    }

    return Some((ptr_varname, may_terminate));
}

fn value_reference(ln_no: u64, arg: &str, unique: bool, as_unsafe: bool) -> Option<(String, bool)> {
    let indexed_name: String = get_indexed_name(arg);
    let base_type = match indexable_base_type(ln_no, arg) {
        Some(btype) => btype,
        None => return None,
    };
    let indexed_type = match outputs::get_vartype(&indexed_name) {
        Some(itype) => itype,
        None => {
            println!("Unable to determine vartype of `{}`", indexed_name);
            return None;
        }
    };

    if indexed_type.starts_with("array,") {
        return array::get_reference(ln_no, arg, &base_type, unique, as_unsafe);
    } else if indexed_type.starts_with("slice,") {
        return get_slice_reference(ln_no, arg, &base_type, unique, as_unsafe);
    } else if indexed_type.starts_with("str,") {
        return type_strings::get_reference(ln_no, arg, unique, as_unsafe);
    } else if indexed_type.starts_with("[]") {
        return array::get_reference(ln_no, arg, &base_type, unique, as_unsafe);
    } else {
        println!(
            "Unhandled vartype `{}` for reference of `{}`",
            indexed_type, indexed_name
        );
        return None;
    }
}

pub fn value_ptr(ln_no: u64, arg: &str, unique: bool, as_unsafe: bool) -> Option<String> {
    let indexed_name: String = get_indexed_name(arg);

    let base_type = match indexable_base_type(ln_no, arg) {
        Some(btype) => btype,
        None => return None,
    };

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
            println!(
                "Unable to get value pointer from `{}`; base type `{}` is unsupported.",
                indexed_name, base_type
            );
            return None;
        }
    }

    match value_reference(ln_no, &arg, unique, as_unsafe) {
        Some((uptr, _)) => return Some(uptr),
        None => return None,
    }
}

pub fn value(ln_no: u64, arg: &str) -> Option<String> {
    let ret_name: String;
    let as_unsafe: bool = false;

    let indexed_name: String = get_indexed_name(arg);

    if value_ptr(ln_no, arg, false, as_unsafe).is_none() {
        return None;
    }

    let base_type = match indexable_base_type(ln_no, arg) {
        Some(btype) => btype,
        None => return None,
    };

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
            println!(
                "Unable to get value pointer from `{}`; base type `{}` is unsupported.",
                indexed_name, base_type
            );
            return None;
        }
    }
    return Some(ret_name);
}

pub fn resolved_arg(ln_no: u64, arg: &str) -> Option<String> {
    let resolved_arg: String;

    if array::arg_is_array(&arg) {
        resolved_arg = match value(ln_no, &arg) {
            Some(res) => format!(".{res}"),
            None => return None,
        };
    } else if type_strings::arg_is_strings_index(&arg) {
        resolved_arg = match value(ln_no, &arg) {
            Some(res) => format!(".{res}"),
            None => return None,
        };
    } else if outputs::varname_is_fn_arg_in_active_fn(arg) {
        resolved_arg = format!(".{}", outputs::get_fn_arg_varname_in_active_fn(arg));
    } else if outputs::get_vartype(arg).is_some() {
        resolved_arg = format!(".{}", arg);
    } else {
        resolved_arg = arg.to_string();
    }

    return Some(resolved_arg);
}
