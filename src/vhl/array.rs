use crate::vhl::errmsg::errmsg;
use crate::vhl::errmsg::VError;
use crate::vhl::fn_args;
use crate::vhl::outputs;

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
    } else if vartype.starts_with("[]") {
        return true;
    }
    return false;
}

pub fn arg_is_slice(arg: &str) -> bool {
    let vartype: String;

    match outputs::get_vartype(&arg) {
        Some(vtype) => {
            vartype = vtype.clone();
        }
        None => return false,
    }

    if vartype.starts_with("slice,") {
        return true;
    }
    return false;
}

fn get_arraytype(arg: &str) -> String {
    match outputs::get_vartype(&arg) {
        Some(vtype) => {
            return vtype.clone();
        }
        None => {
            return "".to_string();
        }
    }
}

fn get_arraytype_part(ln_no: u64, arg: &str, desired: &str) -> Result<String, VError> {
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
            return Ok(array_size_str.clone());
        }
        "basetype" => {
            return Ok(base_type.clone());
        }
        "n_elem" => {
            return Ok(n_elem_str.clone());
        }
        _ => {
            _ = errmsg(
                ln_no,
                &format!("Unsupported desired part `{}` from arraytype.", &desired),
            );
            return Err(VError::Handled);
        }
    }
}

fn get_arraytype_size(ln_no: u64, arg: &str) -> Result<u8, VError> {
    let array_size: u8;
    let array_size_str: String;

    let vtype: String = outputs::get_vartype(arg).unwrap();
    if vtype.starts_with("[]") {
        return Ok(16);
    }

    array_size_str = get_arraytype_part(ln_no, arg, "size")?;

    match array_size_str.parse::<u8>() {
        Ok(uint) => {
            array_size = uint;
        }
        Err(_) => {
            _ = errmsg(ln_no, &format!("Invalid array size `{}`.", array_size_str));
            return Err(VError::Handled);
        }
    }

    return Ok(array_size);
}

pub fn get_arraytype_basetype(ln_no: u64, arg: &str) -> Result<String, VError> {
    let base_type: String;

    match outputs::get_vartype(arg) {
        Some(vtype) => {
            if vtype.starts_with("[]") {
                // this is a slice
                return Ok(vtype[2..].to_string());
            }
        }
        _ => {}
    }

    base_type = get_arraytype_part(ln_no, arg, "basetype")?;

    return Ok(base_type.clone());
}

fn get_arraytype_n_elem(ln_no: u64, arg: &str) -> Result<u64, VError> {
    let n_elem: u64;
    let n_elem_str: String;

    let vtype: String = outputs::get_vartype(arg).unwrap();
    if vtype.starts_with("[]") {
        return Ok(0xFFFF);
    }

    n_elem_str = get_arraytype_part(ln_no, arg, "n_elem")?;

    match n_elem_str.parse::<u64>() {
        Ok(uint) => {
            n_elem = uint;
        }
        Err(_) => {
            _ = errmsg(
                ln_no,
                &format!("Invalid number of array elements `{}`.", n_elem_str),
            );
            return Err(VError::Handled);
        }
    }

    return Ok(n_elem);
}

pub fn get_array_index_size(ln_no: u64, arg: &str) -> Result<String, VError> {
    let n_elem: u64;

    let vtype: String = outputs::get_vartype(arg).unwrap();
    if vtype.starts_with("[]") {
        return Ok("u16".to_string());
    }

    n_elem = get_arraytype_n_elem(ln_no, arg)?;

    if n_elem <= 0xFF {
        return Ok("u8".to_string());
    } else if n_elem <= 0xFFFF {
        return Ok("u16".to_string());
    } else {
        _ = errmsg(
            ln_no,
            &format!(
                "Number of array elements `{}` exceeds maximum supported (0xFFFF).",
                n_elem
            ),
        );
        return Err(VError::Handled);
    }
}

pub fn get_array_name(ln_no: u64, arg: &str) -> Result<String, VError> {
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
    if array_name.len() == 0 {
        _ = errmsg(
            ln_no,
            &format!("Unable to extract array_name from `{}`.", arg),
        );
        return Err(VError::Handled);
    }

    return Ok(array_name.clone());
}

pub fn get_array_index(_ln_no: u64, arg: &str) -> (String, bool) {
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
    return (elem_index_str.clone(), is_unsafe);
}

// this always sets `_temp_ptr` to point at the indexed value
pub fn get_reference(
    ln_no: u64,
    arg: &str,
    basetype: &str,
    unique: bool,
    as_unsafe: bool,
) -> Result<(String, bool), VError> {
    let array_elem: u64;
    let array_elem_i: i64;
    let array_size: u8;
    let array_name: String;
    let elem_index_str: String;
    let mut elem_index_res: String;
    let ind_is_unsafe: bool;
    let may_terminate: bool;
    let ptr_varname: String;
    let mut elem_index: Option<u64> = None;
    let mut elem_index_i: Option<i64> = None;
    let mut index_vartype: Option<String> = None;
    let unsafe_str: String;

    outputs::set_array_ptr_in_active_fn();

    //------------------------------------------------------------------------//
    // Get the array size, base type, and number of elements.                 //
    //------------------------------------------------------------------------//
    array_size = get_arraytype_size(ln_no, arg)?;
    array_elem = get_arraytype_n_elem(ln_no, arg)?;
    array_elem_i = match array_elem.try_into() {
        Ok(i) => i,
        Err(_) => {
            _ = errmsg(ln_no, &format!("Failed to convert array_elem to i64."));
            return Err(VError::Handled);
        }
    };

    //------------------------------------------------------------------------//
    // Get the array name and the desired element index.                      //
    //------------------------------------------------------------------------//
    array_name = get_array_name(ln_no, arg)?;
    let arrayname_res: String = fn_args::resolve_varname(&array_name);

    (elem_index_str, ind_is_unsafe) = get_array_index(ln_no, arg);
    elem_index_res = format!(".{elem_index_str}");

    match outputs::get_vartype(&elem_index_str) {
        Some(vtype) => {
            index_vartype = Some(vtype.to_string());
            if outputs::varname_is_fn_arg_in_active_fn(&elem_index_str) {
                elem_index_res = outputs::get_fn_arg_varname_in_active_fn(&elem_index_str);
            } else if outputs::varname_is_global_ref_in_active_fn(&elem_index_str) {
                if elem_index_str.contains("::") {
                    let mut gblk_name: String = "".to_string();
                    let mut gvar_name: String = "".to_string();

                    for (partind, partval) in elem_index_str.split("::").enumerate() {
                        match partind {
                            0 => gblk_name = partval.to_string(),
                            1 => gvar_name = partval.to_string(),
                            _ => {}
                        }
                    }
                    elem_index_res = format!("..{}.{}", gblk_name, gvar_name);
                }
            }
        }
        None => match elem_index_str.parse::<u64>() {
            Ok(v) => {
                elem_index = Some(v);
            }
            Err(_) => match elem_index_str.parse::<i64>() {
                Ok(v) => {
                    elem_index_i = Some(v);
                }
                Err(_) => {
                    _ = errmsg(
                        ln_no,
                        &format!("Failed to parse index value `{}`.", elem_index_str),
                    );
                    return Err(VError::Handled);
                }
            },
        },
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

    if index_vartype.is_some() {
        match index_vartype {
            Some(vtype) => {
                //------------------------------------------------------------//
                // The array is being indexed by a variable.                  //
                //------------------------------------------------------------//
                outputs::push_var_bind_event(&elem_index_str, ln_no, "use");

                let vtype_str = &vtype[..];
                match vtype_str {
                    "i8" => {
                        if !(array_size == 8 || array_size == 16) {
                            _ = errmsg(
                                ln_no,
                                &format!(
                                    "arr{} can only be indexed using u8/i8/i16 values, not `{}`.",
                                    array_size, vtype_str
                                ),
                            );
                            return Err(VError::Handled);
                        }
                        outputs::lines_main_push(&format!(
                            "    refi__arr{} .{} {} {}",
                            array_size, ptr_varname, arrayname_res, elem_index_res
                        ));
                    }
                    "i16" => {
                        if !(array_size == 8 || array_size == 16) {
                            _ = errmsg(
                                ln_no,
                                &format!(
                                    "arr{} can only be indexed using u8/i8/i16 values, not `{}`.",
                                    array_size, vtype_str
                                ),
                            );
                            return Err(VError::Handled);
                        }
                        outputs::lines_main_push(&format!(
                            "    refi__arr{} .{} {} {}",
                            array_size, ptr_varname, arrayname_res, elem_index_res
                        ));
                    }
                    "u8" => {
                        if array_size != 8 {
                            _ = errmsg(
                                ln_no,
                                &format!(
                                    "arr8 can only be indexed using u8/i8/i16 values, not `{}`.",
                                    vtype_str
                                ),
                            );
                            return Err(VError::Handled);
                        }
                        outputs::lines_main_push(&format!(
                            "    ref__arr8{} .{} {} {}",
                            unsafe_str, ptr_varname, arrayname_res, elem_index_res
                        ));
                    }
                    "u16" => {
                        if array_size != 16 {
                            _ = errmsg(
                                ln_no,
                                &format!(
                                    "arr16 can only be indexed using a u8/i8/i16 values, not `{}`.",
                                    vtype_str
                                ),
                            );
                            return Err(VError::Handled);
                        }
                        outputs::lines_main_push(&format!(
                            "    ref__arr16{} .{} {} {}",
                            unsafe_str, ptr_varname, arrayname_res, elem_index_res
                        ));
                    }
                    _ => {
                        _ = errmsg(
                            ln_no,
                            &format!(
                                "Vartype `{}` can not be used to index into array.",
                                vtype_str
                            ),
                        );
                        return Err(VError::Handled);
                    }
                }
            }
            None => {}
        }
    } else if elem_index.is_some() {
        let ind = elem_index.unwrap();
        //------------------------------------------------------------//
        // The array is being indexed by a number literal.            //
        //------------------------------------------------------------//
        match array_size {
            8 => {
                if ind > 0xFF {
                    _ = errmsg(
                        ln_no,
                        &format!("Value `{}` exceeds maximum possible array elements.", ind),
                    );
                    return Err(VError::Handled);
                } else if ind >= array_elem {
                    _ = errmsg(
                        ln_no,
                        &format!(
                            "Value `{}` exceeds allocated array elements of `{}`.",
                            ind, array_elem
                        ),
                    );
                    return Err(VError::Handled);
                } else {
                    outputs::lines_main_push(&format!(
                        "    ref__arr8{} .{} {} {}",
                        unsafe_str, ptr_varname, arrayname_res, ind
                    ));
                }
            }
            16 => {
                if ind > 0xFFFF {
                    _ = errmsg(
                        ln_no,
                        &format!("Value `{}` exceeds maximum possible array elements.", ind),
                    );
                    return Err(VError::Handled);
                } else if ind >= array_elem {
                    _ = errmsg(
                        ln_no,
                        &format!(
                            "Value `{}` exceeds allocated array elements of `{}`.",
                            ind, array_elem
                        ),
                    );
                    return Err(VError::Handled);
                } else {
                    outputs::lines_main_push(&format!(
                        "    ref__arr16{} .{} {} {}",
                        unsafe_str, ptr_varname, arrayname_res, ind
                    ));
                }
            }
            _ => {
                _ = errmsg(ln_no, &format!("Unsupported array size `{}`.", array_size));
                return Err(VError::Handled);
            }
        }
    } else if elem_index_i.is_some() {
        let ind = elem_index_i.unwrap();
        let ind_pos: i64 = -ind;
        match index_vartype {
            Some(vtype) => {
                //------------------------------------------------------------//
                // The array is being indexed by a variable.                  //
                //------------------------------------------------------------//
                outputs::push_var_bind_event(&elem_index_str, ln_no, "use");

                let vtype_str = &vtype[..];
                match vtype_str {
                    "i8" => {
                        if array_size != 8 {
                            _ = errmsg(
                                ln_no,
                                &format!(
                                    "arr8 can only be indexed using u8/i8/i16 values, not `{}`.",
                                    vtype_str
                                ),
                            );
                            return Err(VError::Handled);
                        }
                        outputs::lines_main_push(&format!(
                            "    refi__arr8{} .{} {} {}",
                            unsafe_str, ptr_varname, arrayname_res, elem_index_res
                        ));
                    }
                    "i16" => {
                        if array_size != 16 {
                            _ = errmsg(
                                ln_no,
                                &format!(
                                    "arr16 can only be indexed using u8/i8/i16 values, not `{}`.",
                                    vtype_str
                                ),
                            );
                            return Err(VError::Handled);
                        }
                        outputs::lines_main_push(&format!(
                            "    refi__arr16{} .{} {} {}",
                            unsafe_str, ptr_varname, arrayname_res, elem_index_res
                        ));
                    }
                    _ => {
                        _ = errmsg(
                            ln_no,
                            &format!(
                                "Vartype `{}` can not be used to index into array.",
                                vtype_str
                            ),
                        );
                        return Err(VError::Handled);
                    }
                }
            }
            None => {
                //------------------------------------------------------------//
                // The array is being indexed by a number literal.            //
                //------------------------------------------------------------//
                match array_size {
                    8 => {
                        if ind_pos > 0xFF {
                            _ = errmsg(
                                ln_no,
                                &format!(
                                    "Value `{}` exceeds maximum possible array elements.",
                                    ind
                                ),
                            );
                            return Err(VError::Handled);
                        } else if ind_pos > array_elem_i {
                            _ = errmsg(
                                ln_no,
                                &format!(
                                    "Value `{}` indexes beyond allocated array elements of `{}`.",
                                    ind, array_elem
                                ),
                            );
                            return Err(VError::Handled);
                        } else {
                            outputs::lines_main_push(&format!(
                                "    refi__arr8{} .{} {} {}",
                                unsafe_str, ptr_varname, arrayname_res, ind
                            ));
                        }
                    }
                    16 => {
                        if ind_pos > 0xFFFF {
                            _ = errmsg(
                                ln_no,
                                &format!(
                                    "Value `{}` exceeds maximum possible array elements.",
                                    ind
                                ),
                            );
                            return Err(VError::Handled);
                        } else if ind_pos > array_elem_i {
                            _ = errmsg(
                                ln_no,
                                &format!(
                                    "Value `{}` indexes beyond allocated array elements of `{}`.",
                                    ind, array_elem
                                ),
                            );
                            return Err(VError::Handled);
                        } else {
                            outputs::lines_main_push(&format!(
                                "    refi__arr16{} .{} {} {}",
                                unsafe_str, ptr_varname, arrayname_res, ind
                            ));
                        }
                    }
                    _ => {
                        _ = errmsg(ln_no, &format!("Unsupported array size `{}`.", array_size));
                        return Err(VError::Handled);
                    }
                }
            }
        }
    }

    if may_terminate {
        outputs::set_can_term_in_active_fn();
        outputs::set_on_fail_terminate(9);
        outputs::handle_terminate_on_fail(outputs::get_project_debug(), 9, "Index Out of Bounds");
    }

    return Ok((ptr_varname, may_terminate));
}

pub fn get_value(ln_no: u64, arg: &str) -> Result<String, VError> {
    let array_name: String;
    let base_type: String;
    let ret_name: String;

    array_name = get_array_name(ln_no, arg)?;
    base_type = get_arraytype_basetype(ln_no, arg)?;

    match &base_type[..] {
        "bool" => {
            outputs::mark_temptype_in_active_fn("var__bool _temp_bool");
            outputs::lines_main_push("    equals__bool_boolptr ._temp_bool ._temp_ptr");
            ret_name = "_temp_bool".to_string();
        }
        "char" => {
            outputs::mark_temptype_in_active_fn("var__char _temp_char");
            outputs::lines_main_push("    equals__char_charptr ._temp_char ._temp_ptr");
            ret_name = "_temp_char".to_string();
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
            _ = errmsg(
                ln_no,
                &format!(
                    "[TODO] array::get_value: Unsupported base type `{}` for array `{}`",
                    base_type, array_name
                ),
            );
            return Err(VError::Handled);
        }
    }

    return Ok(ret_name);
}

pub fn store_value(ln_no: u64, arg: &str, val: &str) -> Result<(), VError> {
    let array_name: String;
    let base_type: String;
    let as_unsafe: bool = false;

    array_name = get_array_name(ln_no, arg)?;
    base_type = get_arraytype_basetype(ln_no, arg)?;

    get_reference(ln_no, &arg, &base_type, false, as_unsafe)?;

    match &base_type[..] {
        "bool" => {
            outputs::lines_main_push(&format!("    equals__boolptr_bool ._temp_ptr {}", val));
        }
        "char" => {
            outputs::lines_main_push(&format!("    equals__charptr_bool ._temp_ptr {}", val));
        }
        "i8" => {
            outputs::lines_main_push(&format!("    equals__i8ptr_i8 ._temp_ptr {}", val));
        }
        "i16" => {
            outputs::lines_main_push(&format!("    equals__i16ptr_i16 ._temp_ptr {}", val));
        }
        "i24" => {
            outputs::lines_main_push(&format!("    equals__i24ptr_i24 ._temp_ptr {}", val));
        }
        "u8" => {
            outputs::lines_main_push(&format!("    equals__u8ptr_u8 ._temp_ptr {}", val));
        }
        "u16" => {
            outputs::lines_main_push(&format!("    equals__u16ptr_u16 ._temp_ptr {}", val));
        }
        "u24" => {
            outputs::lines_main_push(&format!("    equals__u24ptr_u24 ._temp_ptr {}", val));
        }
        _ => {
            _ = errmsg(
                ln_no,
                &format!(
                    "[TODO] array::store_value: Unsupported base type `{}` for array `{}`",
                    base_type, array_name
                ),
            );
            return Err(VError::Handled);
        }
    }
    return Ok(());
}
