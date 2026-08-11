use crate::vhl::errmsg::errmsg;
use crate::vhl::outputs;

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

pub fn arg_is_array(arg: &str) -> bool {
    let vartype: String;

    match outputs::get_vartype(&arg) {
        Some(vtype) => {
            vartype = vtype.clone();
        }
        None => return false,
    }

    if vartype.starts_with("array,") {
        return true;
    }
    return false;
}

fn get_arraytype(arg: &str) -> String {
    let vartype: String;

    vartype = outputs::get_vartype(&arg).unwrap();

    return vartype.clone();
}

fn get_arraytype_part(ln_no: u64, arg: &str, desired: &str) -> Option<String> {
    let vartype: String;
    let mut part: u8 = 0;
    let mut n_elem_str: String = "".to_string();
    let mut array_size_str: String = "".to_string();
    let mut base_type: String = "".to_string();
    let mut uint_str: String = "".to_string();

    vartype = get_arraytype(arg);

    //------------------------------------------------------------------------//
    // Get the array size, base type, and number of elements.                 //
    //------------------------------------------------------------------------//
    for c in vartype.chars() {
        match part {
            0 => {
                if c == ',' {
                    part += 1;
                    continue;
                }
            }
            1 => {
                if c == ',' {
                    part += 1;

                    array_size_str = uint_str.clone();
                    // uint_str = "".to_string();
                    continue;
                } else {
                    uint_str.push(c);
                }
            }
            2 => {
                if c == ',' {
                    part += 1;
                    continue;
                } else {
                    base_type.push(c);
                }
            }
            3 => {
                if c == ',' {
                    break;
                } else {
                    n_elem_str.push(c);
                }
            }
            _ => {}
        }
    }

    match desired {
        "size" => {
            return Some(array_size_str.clone());
        }
        "basetype" => {
            return Some(base_type.clone());
        }
        "n_elem" => {
            return Some(n_elem_str.clone());
        }
        _ => {
            errmsg(
                ln_no,
                &format!("Unsupported desired part `{}` from arraytype.", &desired),
            );
            return None;
        }
    }
}

fn get_arraytype_size(ln_no: u64, arg: &str) -> Option<u8> {
    let array_size: u8;
    let array_size_str: String;

    let vtype: String = outputs::get_vartype(arg).unwrap();
    if vtype.starts_with("[]") {
        return Some(16);
    }

    match get_arraytype_part(ln_no, arg, "size") {
        Some(asize) => {
            array_size_str = asize.clone();
        }
        None => {
            return None;
        }
    }

    match array_size_str.parse::<u8>() {
        Ok(uint) => {
            array_size = uint;
        }
        Err(_) => {
            errmsg(ln_no, &format!("Invalid array size `{}`.", array_size_str));
            return None;
        }
    }

    return Some(array_size);
}

pub fn get_arraytype_basetype(ln_no: u64, arg: &str) -> Option<String> {
    let base_type: String;

    match get_arraytype_part(ln_no, arg, "basetype") {
        Some(btype) => {
            base_type = btype.clone();
        }
        None => {
            return None;
        }
    }

    return Some(base_type.clone());
}

fn get_arraytype_n_elem(ln_no: u64, arg: &str) -> Option<u64> {
    let n_elem: u64;
    let n_elem_str: String;

    let vtype: String = outputs::get_vartype(arg).unwrap();
    if vtype.starts_with("[]") {
        return Some(0xFFFF);
    }

    match get_arraytype_part(ln_no, arg, "n_elem") {
        Some(nelem) => {
            n_elem_str = nelem.clone();
        }
        None => {
            return None;
        }
    }

    match n_elem_str.parse::<u64>() {
        Ok(uint) => {
            n_elem = uint;
        }
        Err(_) => {
            errmsg(
                ln_no,
                &format!("Invalid number of array elements `{}`.", n_elem_str),
            );
            return None;
        }
    }

    return Some(n_elem);
}

pub fn get_array_index_size(ln_no: u64, arg: &str) -> Option<String> {
    let n_elem: u64;

    let vtype: String = outputs::get_vartype(arg).unwrap();
    if vtype.starts_with("[]") {
        return Some("u16".to_string());
    }

    match get_arraytype_n_elem(ln_no, arg) {
        Some(nelem) => {
            n_elem = nelem.clone();
        }
        None => {
            return None;
        }
    }

    if n_elem <= 0xFF {
        return Some("u8".to_string());
    } else if n_elem <= 0xFFFF {
        return Some("u16".to_string());
    } else {
        return None;
    }
}

pub fn get_array_name(_ln_no: u64, arg: &str) -> Option<String> {
    let mut part: u8 = 0;
    let mut array_name: String = "".to_string();
    let mut elem_index_str: String = "".to_string();

    //------------------------------------------------------------------------//
    // Get the array name and the desired element index.                      //
    //------------------------------------------------------------------------//
    for c in arg.chars() {
        match part {
            0 => {
                if c == '[' {
                    part += 1;
                    continue;
                } else {
                    array_name.push(c);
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

    return Some(array_name.clone());
}

fn get_array_index(_ln_no: u64, arg: &str) -> Option<(String, bool)> {
    let mut part: u8 = 0;
    let mut array_name: String = "".to_string();
    let mut elem_index_str: String = "".to_string();
    let mut is_unsafe: bool = false;

    //------------------------------------------------------------------------//
    // Get the array name and the desired element index.                      //
    //------------------------------------------------------------------------//
    for c in arg.chars() {
        match part {
            0 => {
                if c == '[' {
                    part += 1;
                    continue;
                } else {
                    array_name.push(c);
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

    return Some((elem_index_str.clone(), is_unsafe));
}

// this always sets `_temp_ptr` to point at the indexed value
pub fn get_reference(
    ln_no: u64,
    arg: &str,
    basetype: &str,
    unique: bool,
    as_unsafe: bool,
) -> Option<(String, bool)> {
    let array_elem: u64;
    let array_size: u8;
    let array_name: String;
    let elem_index_str: String;
    let ind_is_unsafe: bool;
    let may_terminate: bool;
    let ptr_varname: String;
    let mut elem_index: u64 = 0;
    let mut index_vartype: Option<String> = None;
    let unsafe_str: String;

    outputs::set_array_ptr_in_active_fn();

    //------------------------------------------------------------------------//
    // Get the array size, base type, and number of elements.                 //
    //------------------------------------------------------------------------//
    match get_arraytype_size(ln_no, arg) {
        Some(asize) => array_size = asize,
        None => return None,
    }
    match get_arraytype_n_elem(ln_no, arg) {
        Some(nelem) => array_elem = nelem,
        None => return None,
    }

    //------------------------------------------------------------------------//
    // Get the array name and the desired element index.                      //
    //------------------------------------------------------------------------//
    match get_array_name(ln_no, arg) {
        Some(aname) => array_name = aname,
        None => return None,
    }
    let arrayname_res: String = resolve_varname(&array_name);

    match get_array_index(ln_no, arg) {
        Some((index, is_unsafe)) => {
            elem_index_str = index;
            ind_is_unsafe = is_unsafe;
        }
        None => return None,
    }

    match outputs::get_vartype(&elem_index_str) {
        Some(vtype) => {
            index_vartype = Some(vtype.to_string());
        }
        None => {}
    }

    match elem_index_str.parse::<u64>() {
        Ok(uint) => {
            elem_index = uint;
        }
        Err(_) => {}
    }

    ptr_varname = match unique {
        true => outputs::get_unique_ptr_var(basetype).unwrap(),
        false => "_temp_ptr".to_string(),
    };

    if ind_is_unsafe || as_unsafe {
        may_terminate = false;
        unsafe_str = "__unsafe".to_string();
    } else {
        may_terminate = true;
        unsafe_str = "".to_string();
    }

    match index_vartype {
        Some(vtype) => {
            //----------------------------------------------------------------//
            // The array is being indexed by a variable.                      //
            //----------------------------------------------------------------//
            let vtype_str = &vtype[..];
            match vtype_str {
                "u8" => {
                    if array_size != 8 {
                        errmsg(
                            ln_no,
                            &format!(
                                "arr8 can only be indexed using a u8 value, not `{}`.",
                                vtype_str
                            ),
                        );
                        return None;
                    }
                    outputs::lines_main_push(&format!(
                        "    ref__arr8{} .{} {} .{}",
                        unsafe_str, ptr_varname, arrayname_res, elem_index_str
                    ));
                }
                "u16" => {
                    if array_size != 16 {
                        errmsg(
                            ln_no,
                            &format!(
                                "arr16 can only be indexed using a u16 value, not `{}`.",
                                vtype_str
                            ),
                        );
                        return None;
                    }
                    outputs::lines_main_push(&format!(
                        "    ref__arr16{} .{} {} .{}",
                        unsafe_str, ptr_varname, arrayname_res, elem_index_str
                    ));
                }
                _ => {
                    errmsg(
                        ln_no,
                        &format!(
                            "Vartype `{}` can not be used to index into array.",
                            vtype_str
                        ),
                    );
                    return None;
                }
            }
        }
        None => {
            //----------------------------------------------------------------//
            // The array is being indexed by a number literal.                //
            //----------------------------------------------------------------//
            match array_size {
                8 => {
                    if elem_index > 0xFF {
                        errmsg(
                            ln_no,
                            &format!(
                                "Value `{}` exceeds maximum possible array elements.",
                                elem_index
                            ),
                        );
                        return None;
                    } else if elem_index >= array_elem {
                        errmsg(
                            ln_no,
                            &format!(
                                "Value `{}` exceeds allocated array elements of `{}`.",
                                elem_index, array_elem
                            ),
                        );
                        return None;
                    } else {
                        outputs::lines_main_push(&format!(
                            "    ref__arr8{} .{} {} {}",
                            unsafe_str, ptr_varname, arrayname_res, elem_index
                        ));
                    }
                }
                16 => {
                    if elem_index > 0xFFFF {
                        errmsg(
                            ln_no,
                            &format!(
                                "Value `{}` exceeds maximum possible array elements.",
                                elem_index
                            ),
                        );
                        return None;
                    } else if elem_index >= array_elem {
                        errmsg(
                            ln_no,
                            &format!(
                                "Value `{}` exceeds allocated array elements of `{}`.",
                                elem_index, array_elem
                            ),
                        );
                        return None;
                    } else {
                        outputs::lines_main_push(&format!(
                            "    ref__arr16{} .{} {} {}",
                            unsafe_str, ptr_varname, arrayname_res, elem_index
                        ));
                    }
                }
                _ => {
                    errmsg(ln_no, &format!("Unsupported array size `{}`.", array_size));
                    return None;
                }
            }
        }
    }
    if may_terminate {
        outputs::set_can_term_in_active_fn();
        outputs::set_on_fail_terminate(9);
        outputs::handle_terminate_on_fail(true, 9, "Index Out of Bounds");
    }

    return Some((ptr_varname, may_terminate));
}

pub fn get_value(ln_no: u64, arg: &str) -> Option<String> {
    let array_name: String;
    let base_type: String;
    let ret_name: String;

    match get_array_name(ln_no, arg) {
        Some(aname) => array_name = aname,
        None => return None,
    }
    match get_arraytype_basetype(ln_no, arg) {
        Some(btype) => base_type = btype.clone(),
        None => return None,
    }

    match &base_type[..] {
        "bool" => {
            outputs::mark_temptype_in_active_fn("var__bool _temp_bool");
            outputs::lines_main_push("    equals__bool_boolptr ._temp_bool ._temp_ptr");
            ret_name = "_temp_bool".to_string();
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
        _ => {
            println!(
                "[TODO] array::get_value: Unsupported base type `{}` for array `{}`",
                base_type, array_name
            );
            return None;
        }
    }

    return Some(ret_name);
}

pub fn store_value(ln_no: u64, arg: &str, val: &str) -> bool {
    let array_name: String;
    let base_type: String;
    let as_unsafe: bool = false;

    match get_array_name(ln_no, arg) {
        Some(aname) => array_name = aname,
        None => return true,
    }
    match get_arraytype_basetype(ln_no, arg) {
        Some(btype) => base_type = btype.clone(),
        None => return true,
    }

    if get_reference(ln_no, &arg, &base_type, false, as_unsafe).is_none() {
        return true;
    }

    match &base_type[..] {
        "bool" => {
            outputs::lines_main_push(&format!("    equals__boolptr_bool ._temp_ptr {}", val));
            return false;
        }
        "u8" => {
            outputs::lines_main_push(&format!("    equals__u8ptr_u8 ._temp_ptr {}", val));
            return false;
        }
        "u16" => {
            outputs::lines_main_push(&format!("    equals__u16ptr_u16 ._temp_ptr {}", val));
            return false;
        }
        "u24" => {
            outputs::lines_main_push(&format!("    equals__u24ptr_u24 ._temp_ptr {}", val));
            return false;
        }
        _ => {
            println!(
                "[TODO] array::store_value: Unsupported base type `{}` for array `{}`",
                base_type, array_name
            );
            return true;
        }
    }
}
