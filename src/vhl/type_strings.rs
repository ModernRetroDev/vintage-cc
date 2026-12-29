use crate::vhl::errmsg::VError;
use crate::vhl::fn_args;
use crate::vhl::get;
use crate::vhl::outputs;

use crate::vhl::errmsg::errmsg;

pub fn arg_is_strings_index(arg: &str) -> bool {
    let mut varname: String = "".to_string();
    let mut indexpart: String = "".to_string();
    let mut part: u8 = 0;

    //------------------------------------------------------------------------//
    // Get the array size and number of elements.                             //
    //------------------------------------------------------------------------//
    for c in arg.chars() {
        match part {
            0 => {
                if c == '[' {
                    part += 1;
                    continue;
                } else {
                    varname.push(c);
                }
            }
            1 => {
                if c == ']' {
                    break;
                } else if c == ' ' || c == '\t' {
                    continue;
                } else {
                    indexpart.push(c);
                }
            }
            _ => {}
        }
    }

    match outputs::get_vartype(&arg) {
        Some(vtype) => {
            if !(vtype.starts_with("str,8") || vtype.starts_with("str,16")) {
                return false;
            }
        }
        None => return false,
    }

    if indexpart.len() != 0 {
        return true;
    }
    return false;
}

// Returns name of ptr to use for referencing. If unique == false, `_temp_ptr`
// will be used; otherwise a unique pointer name will be returned.
pub fn get_reference(
    ln_no: u64,
    arg: &str,
    unique: bool,
    as_unsafe: bool,
) -> Result<(String, bool), VError> {
    let elem_index_str: String;
    let ind_is_unsafe: bool;
    let may_terminate: bool;
    let unsafe_str: String;
    let mut elem_index_res: String;
    let mut elem_index: Option<u64> = None;
    let mut elem_index_i: Option<i64> = None;
    let mut index_vartype: Option<String> = None;

    outputs::set_array_ptr_in_active_fn();

    let indexed_name: String = get::get_indexed_name(arg);
    let str_name_res: String = fn_args::resolve_varname(&indexed_name);

    (elem_index_str, ind_is_unsafe) = get::get_index_str(arg);
    elem_index_res = format!(".{elem_index_str}");

    let ptr_varname: String = match unique {
        true => outputs::get_unique_ptr_var("char").unwrap(),
        false => "_temp_ptr".to_string(),
    };

    if ind_is_unsafe || as_unsafe {
        may_terminate = false;
        unsafe_str = "__unsafe".to_string();
    } else {
        may_terminate = true;
        unsafe_str = "".to_string();
    }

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

    if index_vartype.is_some() {
        match index_vartype {
            Some(vtype) => {
                //------------------------------------------------------------//
                // The string is being indexed by a variable.                 //
                //------------------------------------------------------------//
                outputs::push_var_bind_event(&elem_index_str, ln_no, "use");

                let vtype_str = &vtype[..];
                match vtype_str {
                    "i8" | "i16" => {
                        outputs::lines_main_push(&format!(
                            "    refi__str16 .{} {} {}",
                            ptr_varname, str_name_res, elem_index_res
                        ));
                    }
                    "u8" => {
                        outputs::lines_main_push(&format!(
                            "    ref__str8{} .{} {} {}",
                            unsafe_str, ptr_varname, str_name_res, elem_index_res
                        ));
                    }
                    "u16" => {
                        outputs::lines_main_push(&format!(
                            "    ref__str16{} .{} {} {}",
                            unsafe_str, ptr_varname, str_name_res, elem_index_res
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
        // The string is being indexed by a number literal.           //
        //------------------------------------------------------------//
        if ind > 0xFFFF {
            _ = errmsg(
                ln_no,
                &format!("Value `{}` exceeds maximum possible string elements.", ind),
            );
            return Err(VError::Handled);
        } else {
            outputs::lines_main_push(&format!(
                "    ref__str16{} .{} {} {}",
                unsafe_str, ptr_varname, str_name_res, ind
            ));
        }
    } else if elem_index_i.is_some() {
        let ind = elem_index_i.unwrap();
        let ind_pos: i64 = -ind;
        match index_vartype {
            Some(vtype) => {
                //------------------------------------------------------------//
                // The string is being indexed by a variable.                 //
                //------------------------------------------------------------//
                outputs::push_var_bind_event(&elem_index_str, ln_no, "use");

                let vtype_str = &vtype[..];
                match vtype_str {
                    "i8" | "i16" => {
                        outputs::lines_main_push(&format!(
                            "    refi__str8 .{} {} {}",
                            ptr_varname, str_name_res, elem_index_res
                        ));
                    }
                    _ => {
                        _ = errmsg(
                            ln_no,
                            &format!(
                                "Vartype `{}` can not be used to index into slice.",
                                vtype_str
                            ),
                        );
                        return Err(VError::Handled);
                    }
                }
            }
            None => {
                //------------------------------------------------------------//
                // The string is being indexed by a number literal.           //
                //------------------------------------------------------------//
                if ind_pos > 0xFFFF {
                    _ = errmsg(
                        ln_no,
                        &format!("Value `{}` exceeds maximum possible slice elements.", ind),
                    );
                    return Err(VError::Handled);
                } else {
                    outputs::lines_main_push(&format!(
                        "    refi__str16 .{} {} {}",
                        ptr_varname, str_name_res, ind
                    ));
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
    let as_unsafe: bool = false;

    get_reference(ln_no, &arg, false, as_unsafe)?;

    outputs::mark_temptype_in_active_fn("var__char _temp_char");
    outputs::lines_main_push("    equals__u8_u8ptr ._temp_char ._temp_ptr");
    return Ok("_temp_char".to_string());
}

pub fn store_value(ln_no: u64, arg: &str, val: &str) -> Result<(), VError> {
    let as_unsafe: bool = false;

    get_reference(ln_no, &arg, false, as_unsafe)?;

    outputs::lines_main_push(&format!("    equals__u8ptr_u8 ._temp_ptr {}", val));
    return Ok(());
}
