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

fn get_index_str(arg: &str) -> String {
    let mut part: u8 = 0;
    let mut elem_index_str: String = "".to_string();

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

    return elem_index_str.clone();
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
pub fn get_slice_reference(ln_no: u64, arg: &str, basetype: &str, unique: bool) -> Option<String> {
    outputs::set_array_ptr_in_active_fn();

    let indexed_name: String = get_indexed_name(arg);
    let slicename_res: String = resolve_varname(&indexed_name);

    let elem_index_str: String = get_index_str(arg);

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

    match index_vartype {
        Some(vtype) => {
            //----------------------------------------------------------------//
            // The slice is being indexed by a variable.                      //
            //----------------------------------------------------------------//
            match &vtype[..] {
                "u16" => {
                    outputs::lines_main_push(&format!(
                        "    ref__slice16 .{} {} .{}",
                        ptr_varname, slicename_res, elem_index_str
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
                    "    ref__slice16 .{} {} {}",
                    ptr_varname, slicename_res, elem_index
                ));
            }
        }
    }

    return Some(ptr_varname);
}

fn value_reference(ln_no: u64, arg: &str, unique: bool) -> Option<String> {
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
        return array::get_reference(ln_no, arg, &base_type, unique);
    } else if indexed_type.starts_with("slice,") {
        return get_slice_reference(ln_no, arg, &base_type, unique);
    } else if indexed_type.starts_with("str,") {
        return type_strings::get_reference(ln_no, arg, unique);
    } else if indexed_type.starts_with("[]") {
        return array::get_reference(ln_no, arg, &base_type, unique);
    } else {
        println!(
            "Unhandled vartype `{}` for reference of `{}`",
            indexed_type, indexed_name
        );
        return None;
    }
}

pub fn value_ptr(ln_no: u64, arg: &str) -> Option<String> {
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

    match value_reference(ln_no, &arg, true) {
        Some(uptr) => return Some(uptr),
        None => return None,
    }
}
