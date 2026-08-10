use crate::vhl::check;
use crate::vhl::outputs;

use crate::vhl::array;
use crate::vhl::errmsg::errmsg;
use crate::vhl::evalpart;
use crate::vhl::fn_args;
use crate::vhl::line_part;
use crate::vhl::line_part::LinePart;
use crate::vhl::methods;

pub fn init() {
    // cap - get array capacity
    methods::declare_prototype(
        "^array,8",
        "cap",
        "_array8__cap",
        // may_fail
        false,
        // mut_req
        false,
        //
        //
        // meth_args
        vec![],
        // ret_vals
        vec![methods::new_proto_arg("", "u8", false, false)],
    );
    methods::declare_prototype(
        "^array,16",
        "cap",
        "_array16__cap",
        // may_fail
        false,
        // mut_req
        false,
        //
        //
        // meth_args
        vec![],
        // ret_vals
        vec![methods::new_proto_arg("", "u16", false, false)],
    );
    methods::declare_prototype(
        "^[]",
        "cap",
        "_array16__cap",
        // may_fail
        false,
        // mut_req
        false,
        //
        //
        // meth_args
        vec![],
        // ret_vals
        vec![methods::new_proto_arg("", "u16", false, false)],
    );
    methods::declare_prototype(
        "^slice,",
        "cap",
        "_array16__cap",
        // may_fail
        false,
        // mut_req
        false,
        //
        //
        // meth_args
        vec![],
        // ret_vals
        vec![methods::new_proto_arg("", "u16", false, false)],
    );

    // len - get array length
    methods::declare_prototype(
        "^array,8",
        "len",
        "_array8__len",
        // may_fail
        false,
        // mut_req
        false,
        //
        //
        // meth_args
        vec![],
        // ret_vals
        vec![methods::new_proto_arg("", "u8", false, false)],
    );
    methods::declare_prototype(
        "^array,16",
        "len",
        "_array16__len",
        // may_fail
        false,
        // mut_req
        false,
        //
        //
        // meth_args
        vec![],
        // ret_vals
        vec![methods::new_proto_arg("", "u16", false, false)],
    );
    methods::declare_prototype(
        "^[]",
        "len",
        "_array16__len",
        // may_fail
        false,
        // mut_req
        false,
        //
        //
        // meth_args
        vec![],
        // ret_vals
        vec![methods::new_proto_arg("", "u16", false, false)],
    );
    methods::declare_prototype(
        "^slice,",
        "len",
        "_array16__len",
        // may_fail
        false,
        // mut_req
        false,
        //
        //
        // meth_args
        vec![],
        // ret_vals
        vec![methods::new_proto_arg("", "u16", false, false)],
    );

    // pop - pop and return a value off the end of an array
    methods::declare_prototype(
        "^array,8",
        "pop",
        "_array8__pop",
        // may_fail
        true,
        // mut_req
        true,
        //
        //
        // meth_args
        vec![],
        // ret_vals
        vec![methods::new_proto_arg("", "*", false, false)],
    );
    methods::declare_prototype(
        "^array,16",
        "pop",
        "_array16__pop",
        // may_fail
        true,
        // mut_req
        true,
        //
        //
        // meth_args
        vec![],
        // ret_vals
        vec![methods::new_proto_arg("", "*", false, false)],
    );
    methods::declare_prototype(
        "^[]",
        "pop",
        "_array16__pop",
        // may_fail
        true,
        // mut_req
        true,
        //
        //
        // meth_args
        vec![],
        // ret_vals
        vec![methods::new_proto_arg("", "*", false, false)],
    );
    methods::declare_prototype(
        "^slice,",
        "pop",
        "_array16__pop",
        // may_fail
        true,
        // mut_req
        true,
        //
        //
        // meth_args
        vec![],
        // ret_vals
        vec![methods::new_proto_arg("", "*", false, false)],
    );

    // push - push a value to the end of an array
    methods::declare_prototype(
        "^array,8",
        "push",
        "_array8__push",
        // may_fail
        true,
        // mut_req
        true,
        //
        //
        // meth_args
        vec![methods::new_proto_arg("", "*", false, false)],
        // ret_vals
        vec![],
    );
    methods::declare_prototype(
        "^array,16",
        "push",
        "_array16__push",
        // may_fail
        true,
        // mut_req
        true,
        //
        //
        // meth_args
        vec![methods::new_proto_arg("", "*", false, false)],
        // ret_vals
        vec![],
    );
    methods::declare_prototype(
        "^[]",
        "push",
        "_array16__push",
        // may_fail
        true,
        // mut_req
        true,
        //
        //
        // meth_args
        vec![methods::new_proto_arg("", "*", false, false)],
        // ret_vals
        vec![],
    );
    methods::declare_prototype(
        "^slice,",
        "push",
        "_array16__push",
        // may_fail
        true,
        // mut_req
        true,
        //
        //
        // meth_args
        vec![methods::new_proto_arg("", "*", false, false)],
        // ret_vals
        vec![],
    );
}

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

//----------------------------------------------------------------------------//
// cap - get array capacity                                                   //
//----------------------------------------------------------------------------//
fn as_cap(ln_no: u64, vtype: &str, varname: &str) -> bool {
    if check::variable(ln_no, varname) {
        return true;
    }
    let varname_res: String = resolve_varname(varname);

    if vtype.starts_with("array,8,") {
        let retval: String = "_array8__cap__ret_0".to_string();
        outputs::mark_temptype_in_active_fn(&format!("var__u8 {}", retval));
        outputs::lines_main_push(&format!("    get_alloc__arr8 .{} {}", retval, varname_res));
        //
    } else if vtype.starts_with("array,16,") || vtype.starts_with("[]") {
        let retval: String = "_array16__cap__ret_0".to_string();
        outputs::mark_temptype_in_active_fn(&format!("var__u16 {}", retval));
        outputs::lines_main_push(&format!("    get_alloc__arr16 .{} {}", retval, varname_res));
        //
    }

    return false;
}

//----------------------------------------------------------------------------//
// len - get array length                                                     //
//----------------------------------------------------------------------------//
fn as_len(ln_no: u64, vtype: &str, varname: &str) -> bool {
    if check::variable(ln_no, varname) {
        return true;
    }
    let varname_res: String = resolve_varname(varname);

    if vtype.starts_with("array,8,") {
        let retval: String = "_array8__len__ret_0".to_string();
        outputs::mark_temptype_in_active_fn(&format!("var__u8 {}", retval));
        outputs::lines_main_push(&format!("    get_length__arr8 .{} {}", retval, varname_res));
        //
    } else if vtype.starts_with("array,16,") || vtype.starts_with("[]") {
        let retval: String = "_array16__len__ret_0".to_string();
        outputs::mark_temptype_in_active_fn(&format!("var__u16 {}", retval));
        outputs::lines_main_push(&format!(
            "    get_length__arr16 .{} {}",
            retval, varname_res
        ));
        //
    }

    return false;
}

//----------------------------------------------------------------------------//
// pop - pop and return a value off the end of an array                       //
//----------------------------------------------------------------------------//
fn as_pop(
    ln_no: u64,
    part: &LinePart,
    line: &str,
    vtype: &str,
    varname: &str,
    suppress_echo: bool,
) -> bool {
    let meth_name: String;
    let mut basetype: String;

    if check::variable(ln_no, varname) {
        return true;
    }
    if check::indexable_elems_are_mut(varname, ln_no) {
        return true;
    }
    if check::set_bind_def(&varname, ln_no) {
        return true;
    }
    let varname_res: String = resolve_varname(varname);

    basetype = match array::get_arraytype_basetype(part.ln_no, varname) {
        Some(bt) => bt,
        None => {
            errmsg(
                part.ln_no,
                &format!("Unable to determine basetype of `{vtype}`."),
            );
            return true;
        }
    };
    if basetype == "" {
        if vtype.starts_with("[]") {
            basetype = vtype[2..].to_string();
        }
    }
    methods::push_star_type(&basetype);

    let req_elem_sz: u8 = match &basetype[..] {
        "u8" => 1,
        "u16" => 2,
        "u24" => 3,
        "ptr" => 2,
        _ => {
            errmsg(
                part.ln_no,
                &format!(
                    "Unsupported basetype `{}` for array.pop() method.",
                    basetype
                ),
            );
            return true;
        }
    };

    outputs::update_active_fn_stack(1, req_elem_sz);

    if !suppress_echo {
        let trimmed: String = line.trim().to_string();
        outputs::lines_main_push(&format!("    # {}", trimmed));
    }

    //------------------------------------------------------------------------//
    // Mark required local variables.                                         //
    //------------------------------------------------------------------------//
    outputs::set_cmpres_in_active_fn();
    outputs::set_error_in_active_fn();
    outputs::set_array_ptr_in_active_fn();

    if vtype.starts_with("array,8,") {
        meth_name = "array8__pop".to_string();
        let len_retval: String = "_array8__len__ret_0".to_string();

        //--------------------------------------------------------------------//
        // Mark required local variables.                                     //
        //--------------------------------------------------------------------//
        outputs::mark_temptype_in_active_fn(&format!("var__u8 {}", len_retval));

        //--------------------------------------------------------------------//
        // Check if current array length > 0.                                 //
        //--------------------------------------------------------------------//
        outputs::lines_main_push(&format!("    get_length__arr8 .{len_retval} {varname_res}"));

        outputs::lines_main_push(&format!("    eval_gt__u8 ._cmpres .{len_retval} 0"));
        outputs::lines_main_push("    if ._cmpres");

        outputs::lines_main_push(&format!("        decrement__u8 .{len_retval}"));
        outputs::lines_main_push(&format!(
            "        ref__arr8__unsafe ._temp_ptr {varname_res} .{len_retval}"
        ));

        let retval: String = format!("_{meth_name}__ret_0_{basetype}");
        outputs::mark_temptype_in_active_fn(&format!("var__{basetype} {retval}"));

        match &basetype[..] {
            "u8" => {
                outputs::lines_main_push(&format!("        equals__u8_u8ptr .{retval} ._temp_ptr"));
            }
            "u16" => {
                outputs::lines_main_push(&format!(
                    "        equals__u16_u16ptr .{retval} ._temp_ptr"
                ));
            }
            "u24" => {
                outputs::lines_main_push(&format!(
                    "        equals__u24_u24ptr .{retval} ._temp_ptr"
                ));
            }
            _ => {
                errmsg(
                    part.ln_no,
                    &format!(
                        "Unsupported array basetype `{}` for array8.pop().",
                        basetype
                    ),
                );
                return true;
            }
        }

        outputs::lines_main_push(&format!(
            "        set_length__arr8 {varname_res} .{len_retval}"
        ));
        outputs::lines_main_push(&format!("        equals__bool_bool ._error false"));
        outputs::lines_main_push("    else");
        outputs::lines_main_push(&format!("        equals__bool_bool ._error true"));
        outputs::lines_main_push("    endif");
        outputs::lines_main_push("");
        //
    } else if vtype.starts_with("array,16,") || vtype.starts_with("[]") {
        meth_name = "array16__pop".to_string();
        let len_retval: String = "_array16__len__ret_0".to_string();

        //--------------------------------------------------------------------//
        // Mark required local variables.                                     //
        //--------------------------------------------------------------------//
        outputs::mark_temptype_in_active_fn(&format!("var__u16 {}", len_retval));

        //--------------------------------------------------------------------//
        // Check if current array length > 0.                                 //
        //--------------------------------------------------------------------//
        outputs::lines_main_push(&format!(
            "    get_length__arr16 .{len_retval} {varname_res}"
        ));

        outputs::lines_main_push(&format!("    eval_gt__u16 ._cmpres .{len_retval} 0"));
        outputs::lines_main_push("    if ._cmpres");

        outputs::lines_main_push(&format!("        decrement__u16 .{len_retval}"));
        outputs::lines_main_push(&format!(
            "        ref__arr16__unsafe ._temp_ptr {varname_res} .{len_retval}"
        ));

        let retval: String = format!("_{meth_name}__ret_0_{basetype}");
        outputs::mark_temptype_in_active_fn(&format!("var__{basetype} {retval}"));

        match &basetype[..] {
            "u8" => {
                outputs::lines_main_push(&format!("        equals__u8_u8ptr .{retval} ._temp_ptr"));
            }
            "u16" => {
                outputs::lines_main_push(&format!(
                    "        equals__u16_u16ptr .{retval} ._temp_ptr"
                ));
            }
            "u24" => {
                outputs::lines_main_push(&format!(
                    "        equals__u24_u24ptr .{retval} ._temp_ptr"
                ));
            }
            _ => {
                errmsg(
                    part.ln_no,
                    &format!(
                        "Unsupported array basetype `{}` for array16.pop().",
                        basetype
                    ),
                );
                return true;
            }
        }

        outputs::lines_main_push(&format!(
            "        set_length__arr16 {varname_res} .{len_retval}"
        ));
        outputs::lines_main_push(&format!("        equals__bool_bool ._error false"));
        outputs::lines_main_push("    else");
        outputs::lines_main_push(&format!("        equals__bool_bool ._error true"));
        outputs::lines_main_push("    endif");
        outputs::lines_main_push("");
        //
    }

    return false;
}

//----------------------------------------------------------------------------//
// push - push a value to the end of an array                                 //
//----------------------------------------------------------------------------//
fn as_push(
    ln_no: u64,
    part: &LinePart,
    line: &str,
    vtype: &str,
    methname: &str,
    varname: &str,
) -> bool {
    let mut basetype: String;

    if check::variable(ln_no, varname) {
        return true;
    }
    if check::indexable_elems_are_mut(varname, ln_no) {
        return true;
    }
    if check::set_bind_def(&varname, ln_no) {
        return true;
    }
    let varname_res: String = resolve_varname(varname);

    let methargs: Vec<String> = match methods::get_method_args(&part) {
        Some(ma) => ma,
        None => {
            errmsg(
                part.ln_no,
                &format!("Unable to retrieve arguments for method `{vtype}.{methname}`."),
            );
            return true;
        }
    };

    if methargs.len() != 1 {
        errmsg(
            part.ln_no,
            &format!(
                "Method `array.push()` expects exactly one argument; got {}.",
                methargs.len()
            ),
        );
        return true;
    }
    let metharg0: String = methargs[0].clone();
    let metharg: String = metharg0.clone();

    basetype = match array::get_arraytype_basetype(part.ln_no, varname) {
        Some(bt) => bt,
        None => {
            errmsg(
                part.ln_no,
                &format!("Unable to determine basetype of `{vtype}`."),
            );
            return true;
        }
    };
    if basetype == "" {
        if vtype.starts_with("[]") {
            basetype = vtype[2..].to_string();
        }
    }

    let req_elem_sz: u8 = match &basetype[..] {
        "u8" => 1,
        "u16" => 2,
        "u24" => 3,
        "ptr" => 2,
        _ => {
            errmsg(
                part.ln_no,
                &format!(
                    "Unsupported basetype `{}` for array.push() method.",
                    basetype
                ),
            );
            return true;
        }
    };

    outputs::update_active_fn_stack(1, req_elem_sz);

    //------------------------------------------------------------------------//
    // Create the evaluation operations (in order)                            //
    //------------------------------------------------------------------------//
    let stk_basename: String = match req_elem_sz {
        1 => "_stk_8".to_string(),
        2 => "_stk_16".to_string(),
        3 => "_stk_24".to_string(),
        _ => {
            errmsg(
                part.ln_no,
                &format!(
                    "Stack elements of size `{}` not currently supported.",
                    req_elem_sz
                ),
            );
            return true;
        }
    };

    let metharg_is_ref: bool = metharg.starts_with("@");
    let metharg = match metharg_is_ref {
        true => &metharg[1..],
        false => &metharg,
    };

    if metharg.chars().nth(0).unwrap().is_digit(10) || metharg == "false" || metharg == "true" {
        // these are non variables; skip them
    } else if check::variable(ln_no, &metharg) {
        return true;
    }

    let metharg_type: Option<String> = evalpart::get_basetype(part.ln_no, &metharg, true);
    let metharg_ptr_str = match evalpart::is_direct_deref(&metharg) {
        true => "ptr".to_string(),
        false => match metharg_type {
            Some(ref arg_type) => {
                if arg_type.ends_with(":ptr") {
                    "ptr".to_string()
                } else {
                    "".to_string()
                }
            }
            None => "".to_string(),
        },
    };

    let trimmed: String = line.trim().to_string();
    outputs::lines_main_push(&format!("    # {}", trimmed));

    let mut dataset_lines: Vec<String> = vec![];

    match metharg_type {
        Some(ref vtype) => {
            let resolved_arg: String;
            if metharg_is_ref {
                // we are getting a pointer address instead of underlying value
                if !vtype.ends_with(":ptr") {
                    errmsg(
                        part.ln_no,
                        &format!("Unsupported reference of `{}` in method.", metharg0),
                    );
                    return true;
                }
                resolved_arg = metharg.to_string();

                if req_elem_sz == 2 {
                    dataset_lines.push(format!(
                        "    equals__u16_ptr .{}_0 .{}",
                        stk_basename, resolved_arg
                    ));
                } else if req_elem_sz == 3 {
                    dataset_lines.push(format!(
                        "    equals__u24_ptr .{}_0 .{}",
                        stk_basename, resolved_arg
                    ));
                } else {
                    errmsg(
                        part.ln_no,
                        &format!(
                            "Stack elements of size `{}` not currently supported (3).",
                            req_elem_sz
                        ),
                    );
                    return true;
                }
            } else if vtype == "u8" || vtype == "u8:ptr" || vtype == "char" {
                if vtype == "u8:ptr" {
                    resolved_arg = metharg.to_string();
                } else {
                    match fn_args::get_u8_value_str(part.ln_no, metharg, true) {
                        Some(u8val) => {
                            resolved_arg = u8val.clone();
                        }
                        None => {
                            errmsg(
                                part.ln_no,
                                &format!("Failed to get u8 value of `{}`.", metharg),
                            );
                            return true;
                        }
                    }
                }

                if req_elem_sz == 1 {
                    dataset_lines.push(format!(
                        "    equals__u8_u8{} .{}_0 .{}",
                        metharg_ptr_str, stk_basename, resolved_arg
                    ));
                } else if req_elem_sz == 2 {
                    dataset_lines.push(format!(
                        "    equals__u16_u8{} .{}_0 .{}",
                        metharg_ptr_str, stk_basename, resolved_arg
                    ));
                } else if req_elem_sz == 3 {
                    dataset_lines.push(format!(
                        "    equals__u24_u8{} .{}_0 .{}",
                        metharg_ptr_str, stk_basename, resolved_arg
                    ));
                } else {
                    errmsg(
                        part.ln_no,
                        &format!(
                            "Stack elements of size `{}` not currently supported (2).",
                            req_elem_sz
                        ),
                    );
                    return true;
                }
            } else if vtype == "u16" || vtype == "u16:ptr" {
                if vtype == "u16:ptr" {
                    resolved_arg = metharg.to_string();
                } else {
                    match fn_args::get_u16_value_str(part.ln_no, metharg, true) {
                        Some(u16val) => {
                            resolved_arg = u16val.clone();
                        }
                        None => {
                            errmsg(
                                part.ln_no,
                                &format!("Failed to get u16 value of `{}`.", metharg),
                            );
                            return true;
                        }
                    }
                }

                if req_elem_sz == 2 {
                    dataset_lines.push(format!(
                        "    equals__u16_u16{} .{}_0 .{}",
                        metharg_ptr_str, stk_basename, resolved_arg
                    ));
                } else if req_elem_sz == 3 {
                    dataset_lines.push(format!(
                        "    equals__u24_u16{} .{}_0 .{}",
                        metharg_ptr_str, stk_basename, resolved_arg
                    ));
                } else {
                    errmsg(
                        part.ln_no,
                        &format!(
                            "Stack elements of size `{}` not currently supported (3).",
                            req_elem_sz
                        ),
                    );
                    return true;
                }
            } else if vtype == "u24" || vtype == "u24:ptr" {
                if vtype == "u24:ptr" {
                    resolved_arg = metharg.to_string();
                } else {
                    match fn_args::get_u24_value_str(part.ln_no, metharg, true) {
                        Some(u24val) => {
                            resolved_arg = u24val.clone();
                        }
                        None => {
                            errmsg(
                                part.ln_no,
                                &format!("Failed to get u24 value of `{}`.", metharg),
                            );
                            return true;
                        }
                    }
                }

                if req_elem_sz == 3 {
                    dataset_lines.push(format!(
                        "    equals__u24_u24{} .{}_0 .{}",
                        metharg_ptr_str, stk_basename, resolved_arg
                    ));
                } else {
                    errmsg(
                        part.ln_no,
                        &format!(
                            "Stack elements of size `{}` not currently supported (3).",
                            req_elem_sz
                        ),
                    );
                    return true;
                }
            } else {
                errmsg(
                    part.ln_no,
                    &format!("Unhandled vartype `{}` for `{}`.", vtype, &metharg),
                );
                return true;
            }
        }
        None => {
            if fn_args::is_type_u8(part.ln_no, metharg, true) {
                if req_elem_sz == 1 {
                    dataset_lines
                        .push(format!("    equals__u8_u8 .{}_0 {}", stk_basename, metharg));
                } else if req_elem_sz == 2 {
                    dataset_lines.push(format!(
                        "    equals__u16_u8 .{}_0 {}",
                        stk_basename, metharg
                    ));
                } else if req_elem_sz == 3 {
                    dataset_lines.push(format!(
                        "    equals__u24_u8 .{}_0 {}",
                        stk_basename, metharg
                    ));
                } else {
                    errmsg(
                        part.ln_no,
                        &format!(
                            "Stack elements of size `{}` not currently supported (4).",
                            req_elem_sz
                        ),
                    );
                    return true;
                }
            } else if fn_args::is_type_u16(part.ln_no, metharg, true) {
                if req_elem_sz == 2 {
                    dataset_lines.push(format!(
                        "    equals__u16_u16 .{}_0 {}",
                        stk_basename, metharg
                    ));
                } else if req_elem_sz == 3 {
                    dataset_lines.push(format!(
                        "    equals__u24_u16 .{}_0 {}",
                        stk_basename, metharg
                    ));
                } else {
                    errmsg(
                        part.ln_no,
                        &format!(
                            "Stack elements of size `{}` not currently supported (3).",
                            req_elem_sz
                        ),
                    );
                    return true;
                }
            } else if fn_args::is_type_u24(part.ln_no, metharg, true) {
                if req_elem_sz == 3 {
                    dataset_lines.push(format!(
                        "    equals__u24_u24 .{}_0 {}",
                        stk_basename, metharg
                    ));
                } else {
                    errmsg(
                        part.ln_no,
                        &format!(
                            "Stack elements of size `{}` not currently supported (3).",
                            req_elem_sz
                        ),
                    );
                    return true;
                }
            } else {
                errmsg(
                    part.ln_no,
                    &format!("Unsupported variable/value `{}` in method call.", metharg),
                );
                return true;
            }
        }
    }

    if vtype.starts_with("array,8,") {
        let cap_retval: String = "_array8__cap__ret_0".to_string();
        let len_retval: String = "_array8__len__ret_0".to_string();

        //--------------------------------------------------------------------//
        // Mark required local variables.                                     //
        //--------------------------------------------------------------------//
        outputs::set_cmpres_in_active_fn();
        outputs::set_error_in_active_fn();
        outputs::set_array_ptr_in_active_fn();
        outputs::mark_temptype_in_active_fn(&format!("var__u8 {}", cap_retval));
        outputs::mark_temptype_in_active_fn(&format!("var__u8 {}", len_retval));

        //--------------------------------------------------------------------//
        // Check if current array length is less than allocated.              //
        //--------------------------------------------------------------------//
        outputs::lines_main_push(&format!("    get_alloc__arr8 .{cap_retval} {varname_res}"));
        outputs::lines_main_push(&format!("    get_length__arr8 .{len_retval} {varname_res}"));

        outputs::lines_main_push(&format!(
            "    eval_lt__u8 ._cmpres .{len_retval} .{cap_retval}"
        ));
        outputs::lines_main_push("    if ._cmpres");

        for dataset_ln in dataset_lines {
            outputs::lines_main_push(&format!("    {dataset_ln}"));
        }

        outputs::lines_main_push(&format!(
            "        ref__arr8__unsafe ._temp_ptr {varname_res} .{len_retval}"
        ));

        match &basetype[..] {
            "u8" => {
                outputs::lines_main_push(&format!(
                    "        equals__u8ptr_u8 ._temp_ptr .{stk_basename}_0"
                ));
            }
            "u16" => {
                outputs::lines_main_push(&format!(
                    "        equals__u16ptr_u16 ._temp_ptr .{stk_basename}_0"
                ));
            }
            "u24" => {
                outputs::lines_main_push(&format!(
                    "        equals__u24ptr_u24 ._temp_ptr .{stk_basename}_0"
                ));
            }
            _ => {
                errmsg(
                    part.ln_no,
                    &format!(
                        "Unsupported array basetype `{}` for array8.push().",
                        basetype
                    ),
                );
                return true;
            }
        }

        outputs::lines_main_push(&format!("        increment__u8 .{len_retval}"));
        outputs::lines_main_push(&format!(
            "        set_length__arr8 {varname_res} .{len_retval}"
        ));
        outputs::lines_main_push(&format!("        equals__bool_bool ._error false"));
        outputs::lines_main_push("    else");
        outputs::lines_main_push(&format!("        equals__bool_bool ._error true"));
        outputs::lines_main_push("    endif");
        outputs::lines_main_push("");
        //
    } else if vtype.starts_with("array,16,") || vtype.starts_with("[]") {
        let cap_retval: String = "_array16__cap__ret_0".to_string();
        let len_retval: String = "_array16__len__ret_0".to_string();

        //--------------------------------------------------------------------//
        // Mark required local variables.                                     //
        //--------------------------------------------------------------------//
        outputs::set_cmpres_in_active_fn();
        outputs::set_error_in_active_fn();
        outputs::set_array_ptr_in_active_fn();
        outputs::mark_temptype_in_active_fn(&format!("var__u16 {}", cap_retval));
        outputs::mark_temptype_in_active_fn(&format!("var__u16 {}", len_retval));

        //--------------------------------------------------------------------//
        // Check if current array length is less than allocated.              //
        //--------------------------------------------------------------------//
        outputs::lines_main_push(&format!("    get_alloc__arr16 .{cap_retval} {varname_res}"));
        outputs::lines_main_push(&format!(
            "    get_length__arr16 .{len_retval} {varname_res}"
        ));

        outputs::lines_main_push(&format!(
            "    eval_lt__u16 ._cmpres .{len_retval} .{cap_retval}"
        ));
        outputs::lines_main_push("    if ._cmpres");

        for dataset_ln in dataset_lines {
            outputs::lines_main_push(&format!("    {dataset_ln}"));
        }

        outputs::lines_main_push(&format!(
            "        ref__arr16__unsafe ._temp_ptr {varname_res} .{len_retval}"
        ));

        match &basetype[..] {
            "u8" => {
                outputs::lines_main_push(&format!(
                    "        equals__u8ptr_u8 ._temp_ptr .{stk_basename}_0"
                ));
            }
            "u16" => {
                outputs::lines_main_push(&format!(
                    "        equals__u16ptr_u16 ._temp_ptr .{stk_basename}_0"
                ));
            }
            "u24" => {
                outputs::lines_main_push(&format!(
                    "        equals__u24ptr_u24 ._temp_ptr .{stk_basename}_0"
                ));
            }
            _ => {
                errmsg(
                    part.ln_no,
                    &format!(
                        "Unsupported array basetype `{}` for array16.push().",
                        basetype
                    ),
                );
                return true;
            }
        }

        outputs::lines_main_push(&format!("        increment__u16 .{len_retval}"));
        outputs::lines_main_push(&format!(
            "        set_length__arr16 {varname_res} .{len_retval}"
        ));
        outputs::lines_main_push(&format!("        equals__bool_bool ._error false"));
        outputs::lines_main_push("    else");
        outputs::lines_main_push(&format!("        equals__bool_bool ._error true"));
        outputs::lines_main_push("    endif");
        outputs::lines_main_push("");
        //
    }

    return false;
}

pub fn now(part: LinePart, line: &str, suppress_echo: bool) -> bool {
    let ln_no: u64 = part.ln_no;

    let methname: String = match methods::get_method_name(&part) {
        Some(m) => m,
        None => {
            errmsg(
                part.ln_no,
                &format!("Unable to get method name from method call."),
            );
            return true;
        }
    };
    let varname: String = match methods::get_variable_name(&part) {
        Some(v) => v,
        None => {
            errmsg(
                part.ln_no,
                &format!("Unable to get variable name from method call."),
            );
            return true;
        }
    };
    let vtype: String = match outputs::get_vartype(&varname) {
        Some(typ) => typ.clone(),
        None => {
            errmsg(
                part.ln_no,
                &format!("Unable to determine vartype of `{}`.", &varname),
            );
            return true;
        }
    };

    // Check if this method is one that can fail
    let method_may_fail = match methods::get_method_may_fail(&part) {
        Some(may_fail) => may_fail,
        None => {
            errmsg(
                part.ln_no,
                &format!(
                    "Failed to determine `may-fail` status of Method `{}`.",
                    methname
                ),
            );
            return true;
        }
    };

    // Check for a valid line terminator. `;/?`
    let ln_term: String = match line_part::get_line_terminator(line) {
        Some(t) => t,
        None => {
            errmsg(
                part.ln_no,
                &format!("Statements must end with a terminator; generally a `;`."),
            );
            return true;
        }
    };
    if method_may_fail {
        if !ln_term.starts_with("?") {
            errmsg(
                part.ln_no,
                &format!("This statement may-fail; must use a `?-type` terminator."),
            );
            return true;
        }
        match &ln_term[..] {
            "?" => {}
            "?^" => {}
            "?!" | "?!,1" => {
                outputs::set_on_fail_terminate(1);
            }
            "?!,2" => {
                outputs::set_on_fail_terminate(2);
            }
            "?!,3" => {
                outputs::set_on_fail_terminate(3);
            }
            "?!,4" => {
                outputs::set_on_fail_terminate(4);
            }
            "?!,5" => {
                outputs::set_on_fail_terminate(5);
            }
            "?!,6" => {
                outputs::set_on_fail_terminate(6);
            }
            "?!,7" => {
                outputs::set_on_fail_terminate(7);
            }
            "?!,8" => {
                outputs::set_on_fail_terminate(8);
            }
            "?!,9" => {
                outputs::set_on_fail_terminate(9);
            }
            _ => {
                errmsg(
                    part.ln_no,
                    &format!("Unhandled may-fail terminator `{}`.", ln_term),
                );
                return true;
            }
        }
    } else {
        if !ln_term.starts_with(";") {
            errmsg(
                part.ln_no,
                &format!("This statement can't fail; must use a `;` terminator."),
            );
            return true;
        }
    }

    let methname_str = &methname[..];
    match methname_str {
        "cap" => {
            return as_cap(ln_no, &vtype, &varname);
        }
        "len" => {
            return as_len(ln_no, &vtype, &varname);
        }
        "pop" => {
            return as_pop(ln_no, &part, line, &vtype, &varname, suppress_echo);
        }
        "push" => {
            return as_push(ln_no, &part, line, &vtype, &methname, &varname);
        }
        _ => {
            errmsg(
                ln_no,
                &format!("Unsupported method `{}` for type array.", methname_str),
            );
            return true;
        }
    }
}
