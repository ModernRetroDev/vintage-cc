use crate::vhl::outputs;

use crate::vhl::array;
use crate::vhl::fn_args;
use crate::vhl::process_eval_eq_rpn;
use crate::vhl::process_eval_eq_rpn::is_direct_deref;
use crate::vhl::errmsg::errmsg;
use crate::vhl::line_part;
use crate::vhl::line_part::LinePart;
use crate::vhl::methods;


pub fn init() {
    // len - get array length
    methods::declare_prototype("^array,8", "len", "_array8__len",
        // arg_names
        vec!(),
        // arg_types
        vec!(),
        // arg_is_opt
        vec!(),
        // ret_types
        vec!("u8".to_string()),
        // may_fail
        false,
    );
    methods::declare_prototype("^array,16", "len", "_array16__len",
        // arg_names
        vec!(),
        // arg_types
        vec!(),
        // arg_is_opt
        vec!(),
        // ret_types
        vec!("u16".to_string()),
        // may_fail
        false,
    );

    // cap - get array capacity
    methods::declare_prototype("^array,8", "cap", "_array8__cap",
        // arg_names
        vec!(),
        // arg_types
        vec!(),
        // arg_is_opt
        vec!(),
        // ret_types
        vec!("u8".to_string()),
        // may_fail
        false,
    );
    methods::declare_prototype("^array,16", "cap", "_array16__cap",
        // arg_names
        vec!(),
        // arg_types
        vec!(),
        // arg_is_opt
        vec!(),
        // ret_types
        vec!("u16".to_string()),
        // may_fail
        false,
    );

    methods::declare_prototype("^array,8", "push", "_array8__push",
        // arg_names
        vec!("val".to_string()),
        // arg_types
        vec!("*".to_string()),
        // arg_is_opt
        vec!(false),
        // ret_types
        vec!(),
        // may_fail
        true,
    );
    methods::declare_prototype("^array,16", "push", "_array16__push",
        // arg_names
        vec!("val".to_string()),
        // arg_types
        vec!("*".to_string()),
        // arg_is_opt
        vec!(false),
        // ret_types
        vec!(),
        // may_fail
        true,
    );
}

//----------------------------------------------------------------------------//
// len - get array length                                                     //
//----------------------------------------------------------------------------//
fn as_len(
    vtype: &str, 
    varname: &str) 
-> bool {
    if vtype.starts_with("array,8,") {
        let retval: String = "_array8__len__ret_0".to_string();
        outputs::mark_temptype_in_active_fn(
            &format!("var__u8 {}", retval));
        outputs::lines_main_push(
            &format!("    get_length__arr8 .{} .{}", retval, varname));
        //
    } else if vtype.starts_with("array,16,") {
        let retval: String = "_array16__len__ret_0".to_string();
        outputs::mark_temptype_in_active_fn(
            &format!("var__u16 {}", retval));
        outputs::lines_main_push(
            &format!("    get_length__arr16 .{} .{}", retval, varname));
        //
    }

    return false;
}

//----------------------------------------------------------------------------//
// cap - get array capacity                                                   //
//----------------------------------------------------------------------------//
fn as_cap(
    vtype: &str, 
    varname: &str) 
-> bool {
    if vtype.starts_with("array,8,") {
        let retval: String = "_array8__cap__ret_0".to_string();
        outputs::mark_temptype_in_active_fn(
            &format!("var__u8 {}", retval));
        outputs::lines_main_push(
            &format!("    get_alloc__arr8 .{} .{}", retval, varname));
        //
    } else if vtype.starts_with("array,16,") {
        let retval: String = "_array16__cap__ret_0".to_string();
        outputs::mark_temptype_in_active_fn(
            &format!("var__u16 {}", retval));
        outputs::lines_main_push(
            &format!("    get_alloc__arr16 .{} .{}", retval, varname));
        //
    }

    return false;
}

//----------------------------------------------------------------------------//
// push - push a value to the end of an array                                 //
//----------------------------------------------------------------------------//
fn as_push(
    part: &LinePart,
    line: &str,
    vtype: &str, 
    methname: &str,
    varname: &str) 
-> bool {
    let methargs: Vec<String> = match methods::get_method_args(&part) {
        Some(ma) => ma,
        None => {
            errmsg(part.ln_no, &format!(
                "Unable to retrieve arguments for method `{vtype}.{methname}`."));
            return true;
        }
    };

    if methargs.len() != 1 {
        errmsg(part.ln_no, &format!(
            "Method `array.push()` expects exactly one argument; got {}.",
                methargs.len()));
        return true;
    }
    let metharg0: String = methargs[0].clone();
    let metharg:  String = metharg0.clone();

    let basetype = match array::get_arraytype_basetype(part.ln_no, varname) {
        Some(bt) => bt,
        None => {
            errmsg(part.ln_no, &format!(
                "Unable to determine basetype of `{vtype}`."));
            return true;
        },
    };

    let req_elem_sz: u8 = match &basetype[..] {
        "u8"  => { 1 },
        "u16" => { 2 },
        "u24" => { 3 },
        "ptr" => { 2 },
        _     => {
            errmsg(part.ln_no, &format!(
                "Unsupported basetype `{}` for array.push() method.",
                basetype));
            return true;
        }
    };

    outputs::update_active_fn_stack(1, req_elem_sz);

    //------------------------------------------------------------------------//
    // Create the evaluation operations (in order)                            //
    //------------------------------------------------------------------------//
    let stk_basename: String = match req_elem_sz {
        1 => {
            "_stk_8".to_string()
        },
        2 => {
            "_stk_16".to_string()
        },
        3 => {
            "_stk_24".to_string()
        },
        _ => {
            errmsg(part.ln_no, &format!(
                "Stack elements of size `{}` not currently supported.",
                req_elem_sz));
            return true;
        }
    };

    let metharg_is_ref: bool = metharg.starts_with("@");
    let metharg = match metharg_is_ref {
        true => { &metharg[1..] },
        false => { &metharg },
    };
    let metharg_type: Option<String> = 
        process_eval_eq_rpn::get_evalpart_basetype(part.ln_no, &metharg);
    let metharg_ptr_str = match is_direct_deref(&metharg) {
        true  => { "ptr".to_string() },
        false => {
            match metharg_type {
                Some(ref arg_type) => {
                    if arg_type.ends_with(":ptr") {
                        "ptr".to_string()
                    } else {
                        "".to_string()
                    }
                },
                None => "".to_string(),
            }
        },
    };

    let trimmed: String = line.trim().to_string();
    outputs::lines_main_push(&format!("    # {}", trimmed));

    let mut dataset_lines: Vec<String> = vec!();

    match metharg_type {
        Some(ref vtype) => {
            let resolved_arg: String;
            if metharg_is_ref {
                // we are getting a pointer address instead of underlying value
                if !vtype.ends_with(":ptr") {
                    errmsg(part.ln_no, &format!(
                        "Unsupported reference of `{}` in method.", metharg0));
                    return true;
                }
                resolved_arg = metharg.to_string();

                if req_elem_sz == 2 {
                    dataset_lines.push(
                        format!("    equals__u16_ptr .{}_0 .{}", 
                            stk_basename, resolved_arg));
                } else if req_elem_sz == 3 {
                    dataset_lines.push(
                        format!("    equals__u24_ptr .{}_0 .{}", 
                            stk_basename, resolved_arg));
                } else {
                    errmsg(part.ln_no, &format!(
                        "Stack elements of size `{}` not currently supported (3).",
                        req_elem_sz));
                    return true;
                }

            } else if vtype == "u8" || vtype == "u8:ptr" || vtype == "char" {
                if vtype == "u8:ptr" {
                    resolved_arg = metharg.to_string();
                } else {
                    match fn_args::get_u8_value_str(part.ln_no, metharg, true) {
                        Some(u8val) => {
                            resolved_arg = u8val.clone();
                        },
                        None => {
                            errmsg(part.ln_no, &format!(
                                "Failed to get u8 value of `{}`.",
                                metharg));
                            return true;
                        }
                    }
                }

                if req_elem_sz == 1 {
                    dataset_lines.push(
                        format!("    equals__u8_u8{} .{}_0 .{}", 
                            metharg_ptr_str, stk_basename, resolved_arg));
                } else if req_elem_sz == 2 {
                    dataset_lines.push(
                        format!("    equals__u16_u8{} .{}_0 .{}", 
                            metharg_ptr_str, stk_basename, resolved_arg));
                } else if req_elem_sz == 3 {
                    dataset_lines.push(
                        format!("    equals__u24_u8{} .{}_0 .{}", 
                            metharg_ptr_str, stk_basename, resolved_arg));
                } else {
                    errmsg(part.ln_no, &format!(
                        "Stack elements of size `{}` not currently supported (2).",
                        req_elem_sz));
                    return true;
                }
            } else if vtype == "u16" || vtype == "u16:ptr" {
                if vtype == "u16:ptr" {
                    resolved_arg = metharg.to_string();
                } else {
                    match fn_args::get_u16_value_str(part.ln_no, metharg, true) {
                        Some(u16val) => {
                            resolved_arg = u16val.clone();
                        },
                        None => {
                            errmsg(part.ln_no, &format!(
                                "Failed to get u16 value of `{}`.",
                                metharg));
                            return true;
                        }
                    }
                }

                if req_elem_sz == 2 {
                    dataset_lines.push(
                        format!("    equals__u16_u16{} .{}_0 .{}", 
                            metharg_ptr_str, stk_basename, resolved_arg));
                } else if req_elem_sz == 3 {
                    dataset_lines.push(
                        format!("    equals__u24_u16{} .{}_0 .{}", 
                            metharg_ptr_str, stk_basename, resolved_arg));
                } else {
                    errmsg(part.ln_no, &format!(
                        "Stack elements of size `{}` not currently supported (3).",
                        req_elem_sz));
                    return true;
                }
            } else if vtype == "u24" || vtype == "u24:ptr" {
                if vtype == "u24:ptr" {
                    resolved_arg = metharg.to_string();
                } else {
                    match fn_args::get_u24_value_str(part.ln_no, metharg, true) {
                        Some(u24val) => {
                            resolved_arg = u24val.clone();
                        },
                        None => {
                            errmsg(part.ln_no, &format!(
                                "Failed to get u24 value of `{}`.",
                                metharg));
                            return true;
                        }
                    }
                }

                if req_elem_sz == 3 {
                    dataset_lines.push(
                        format!("    equals__u24_u24{} .{}_0 .{}", 
                            metharg_ptr_str, stk_basename, resolved_arg));
                } else {
                    errmsg(part.ln_no, &format!(
                        "Stack elements of size `{}` not currently supported (3).",
                        req_elem_sz));
                    return true;
                }
            } else {
                errmsg(part.ln_no, &format!(
                    "Unhandled vartype `{}` for `{}`.", vtype, &metharg));
                return true;
            }
        },
        None => {
            if fn_args::is_type_u8(part.ln_no, metharg, true) {
                if req_elem_sz == 1 {
                    dataset_lines.push(
                        format!("    equals__u8_u8 .{}_0 {}", 
                            stk_basename, metharg));
                } else if req_elem_sz == 2 {
                    dataset_lines.push(
                        format!("    equals__u16_u8 .{}_0 {}", 
                            stk_basename, metharg));
                } else if req_elem_sz == 3 {
                    dataset_lines.push(
                        format!("    equals__u24_u8 .{}_0 {}", 
                            stk_basename, metharg));
                } else {
                    errmsg(part.ln_no, &format!(
                        "Stack elements of size `{}` not currently supported (4).",
                        req_elem_sz));
                    return true;
                }
            } else if fn_args::is_type_u16(part.ln_no, metharg, true) {
                if req_elem_sz == 2 {
                    dataset_lines.push(
                        format!("    equals__u16_u16 .{}_0 {}", 
                            stk_basename, metharg));
                } else if req_elem_sz == 3 {
                    dataset_lines.push(
                        format!("    equals__u24_u16 .{}_0 {}", 
                            stk_basename, metharg));
                } else {
                    errmsg(part.ln_no, &format!(
                        "Stack elements of size `{}` not currently supported (3).",
                        req_elem_sz));
                    return true;
                }
            } else if fn_args::is_type_u24(part.ln_no, metharg, true) {
                if req_elem_sz == 3 {
                    dataset_lines.push(
                        format!("    equals__u24_u24 .{}_0 {}", 
                            stk_basename, metharg));
                } else {
                    errmsg(part.ln_no, &format!(
                        "Stack elements of size `{}` not currently supported (3).",
                        req_elem_sz));
                    return true;
                }
            } else {
                errmsg(part.ln_no, &format!(
                    "Unsupported variable/value `{}` in method call.",
                    metharg));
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
        outputs::set_array_ptr_in_active_fn();
        outputs::mark_temptype_in_active_fn(&format!(
            "var__u8 {}", cap_retval));
        outputs::mark_temptype_in_active_fn(&format!(
            "var__u8 {}", len_retval));
        outputs::mark_temptype_in_active_fn(&format!("var__bool _error"));

        //--------------------------------------------------------------------//
        // Check if current array length is less than allocated.              //
        //--------------------------------------------------------------------//
        outputs::lines_main_push(&format!(
            "    get_alloc__arr8 .{cap_retval} .{varname}"));
        outputs::lines_main_push(&format!(
            "    get_length__arr8 .{len_retval} .{varname}"));

        outputs::lines_main_push(&format!(
            "    eval_lt__u8 ._cmpres .{len_retval} .{cap_retval}"));
        outputs::lines_main_push(
            "    if ._cmpres");

        for dataset_ln in dataset_lines {
            outputs::lines_main_push(&format!("    {dataset_ln}"));
        }

        outputs::lines_main_push(&format!(
            "        ref__arr8 ._temp_ptr .{varname} .{len_retval}"));

        match &basetype[..] {
            "u8" => {
                outputs::lines_main_push(&format!(
                    "        equals__u8ptr_u8 ._temp_ptr .{stk_basename}_0"));
            },
            "u16" => {
                outputs::lines_main_push(&format!(
                    "        equals__u16ptr_u16 ._temp_ptr .{stk_basename}_0"));
            },
            "u24" => {
                outputs::lines_main_push(&format!(
                    "        equals__u24ptr_u24 ._temp_ptr .{stk_basename}_0"));
            },
            _ => {
                errmsg(part.ln_no, &format!(
                    "Unsupported array basetype `{}` for array16.push().",
                    basetype));
                return true;
            }
        }

        outputs::lines_main_push(&format!(
            "        increment__u8 .{len_retval}"));
        outputs::lines_main_push(&format!(
            "        set_length__arr8 .{varname} .{len_retval}"));
        outputs::lines_main_push(&format!(
            "        equals__bool_bool ._error false"));
        outputs::lines_main_push(
            "    else");
        outputs::lines_main_push(&format!(
            "        equals__bool_bool ._error true"));
        outputs::lines_main_push(
            "    endif");
        outputs::lines_main_push("");
        //
    } else if vtype.starts_with("array,16,") {
        let cap_retval: String = "_array16__cap__ret_0".to_string();
        let len_retval: String = "_array16__len__ret_0".to_string();

        //--------------------------------------------------------------------//
        // Mark required local variables.                                     //
        //--------------------------------------------------------------------//
        outputs::set_cmpres_in_active_fn();
        outputs::set_array_ptr_in_active_fn();
        outputs::mark_temptype_in_active_fn(&format!(
            "var__u16 {}", cap_retval));
        outputs::mark_temptype_in_active_fn(&format!(
            "var__u16 {}", len_retval));
        outputs::mark_temptype_in_active_fn(&format!("var__bool _error"));

        //--------------------------------------------------------------------//
        // Check if current array length is less than allocated.              //
        //--------------------------------------------------------------------//
        outputs::lines_main_push(&format!(
            "    get_alloc__arr16 .{cap_retval} .{varname}"));
        outputs::lines_main_push(&format!(
            "    get_length__arr16 .{len_retval} .{varname}"));

        outputs::lines_main_push(&format!(
            "    eval_lt__u16 ._cmpres .{len_retval} .{cap_retval}"));
        outputs::lines_main_push(
            "    if ._cmpres");

        for dataset_ln in dataset_lines {
            outputs::lines_main_push(&format!("    {dataset_ln}"));
        }

        outputs::lines_main_push(&format!(
            "        ref__arr16 ._temp_ptr .{varname} .{len_retval}"));

        match &basetype[..] {
            "u8" => {
                outputs::lines_main_push(&format!(
                    "        equals__u8ptr_u8 ._temp_ptr .{stk_basename}_0"));
            },
            "u16" => {
                outputs::lines_main_push(&format!(
                    "        equals__u16ptr_u16 ._temp_ptr .{stk_basename}_0"));
            },
            "u24" => {
                outputs::lines_main_push(&format!(
                    "        equals__u24ptr_u24 ._temp_ptr .{stk_basename}_0"));
            },
            _ => {
                errmsg(part.ln_no, &format!(
                    "Unsupported array basetype `{}` for array16.push().",
                    basetype));
                return true;
            }
        }

        outputs::lines_main_push(&format!(
            "        increment__u16 .{len_retval}"));
        outputs::lines_main_push(&format!(
            "        set_length__arr16 .{varname} .{len_retval}"));
        outputs::lines_main_push(&format!(
            "        equals__bool_bool ._error false"));
        outputs::lines_main_push(
            "    else");
        outputs::lines_main_push(&format!(
            "        equals__bool_bool ._error true"));
        outputs::lines_main_push(
            "    endif");
        outputs::lines_main_push("");
        //
    }

    return false;
}



pub fn now(part: LinePart, line: &str) -> bool {
    let methname: String = match methods::get_method_name(&part) {
        Some(m) => m,
        None    => {
            errmsg(part.ln_no, &format!(
                "Unable to get method name from method call."));
            return true;
        }
    };
    let varname: String = match methods::get_variable_name(&part) {
        Some(v) => v,
        None    => {
            errmsg(part.ln_no, &format!(
                "Unable to get variable name from method call."));
            return true;
        }
    };
    let vtype: String = match outputs::get_vartype(&varname) {
        Some(typ) => {
            typ.clone()
        },
        None => {
            errmsg(part.ln_no, &format!(
                "Unable to determine vartype of `{}`.", &varname));
            return true;
        }
    };

    // Check if this method is one that can fail
    let method_may_fail = match methods::get_method_may_fail(&part) {
        Some(may_fail) => {
            may_fail
        },
        None => {
            errmsg(part.ln_no, &format!(
                "Failed to determine `may-fail` status of Method `{}`.",
                methname));
            return true;
        },
    };

    // Check for a valid line terminator. `;/?`
    let ln_term: String = match line_part::get_line_terminator(line) {
        Some(t) => t,
        None    => {
            errmsg(part.ln_no, &format!(
                "Statements must end with a terminator; generally a `;`."));
            return true;
        }
    };
    if method_may_fail {
        if !ln_term.starts_with("?") {
            errmsg(part.ln_no, &format!(
                "Statements which may-fail must end with a `?-type` terminator."));
            return true;
        }
    } else {
        if !ln_term.starts_with(";") {
            errmsg(part.ln_no, &format!(
                "Statements which don't fail must end with a `;` terminator."));
            return true;
        }
    }

    let methname_str = &methname[..];
    match methname_str {
        "len" => {
            return as_len(&vtype, &varname);
        },
        "cap" => {
            return as_cap(&vtype, &varname);
        },
        "push" => {
            return as_push(&part, line, &vtype, &methname, &varname);
        },
        _ => {
            errmsg(part.ln_no, &format!(
                "Unsupported method `{}` for type array.", methname_str));
            return true;
        }
    }
}
