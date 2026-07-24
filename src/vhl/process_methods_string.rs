use crate::vhl::outputs;

use crate::vhl::array;
use crate::vhl::errmsg::errmsg;
use crate::vhl::evalpart;
use crate::vhl::fn_args;
use crate::vhl::line_part;
use crate::vhl::line_part::LinePart;
use crate::vhl::methods;
use crate::vhl::type_strings;

pub fn init() {
    // cap - get string capacity
    methods::declare_prototype(
        "^str,8",
        "cap",
        "_str8__cap",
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
        "^str,16",
        "cap",
        "_str16__cap",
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
        "str",
        "cap",
        "_str16__cap",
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
        "slice,str",
        "cap",
        "_str16__cap",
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

    // len - get string length
    methods::declare_prototype(
        "^str,8",
        "len",
        "_str8__len",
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
        "^str,16",
        "len",
        "_str16__len",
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
        "str",
        "len",
        "_str16__len",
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
        "slice,str",
        "len",
        "_str16__len",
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

    // pop - pop and return a char off the end of a string
    methods::declare_prototype(
        "^str,8",
        "pop",
        "_str8__pop",
        // may_fail
        true,
        // mut_req
        true,
        //
        //
        // meth_args
        vec![],
        // ret_vals
        vec![methods::new_proto_arg("", "char", false, false)],
    );
    methods::declare_prototype(
        "^str,16",
        "pop",
        "_str16__pop",
        // may_fail
        true,
        // mut_req
        true,
        //
        //
        // meth_args
        vec![],
        // ret_vals
        vec![methods::new_proto_arg("", "char", false, false)],
    );
    methods::declare_prototype(
        "str",
        "pop",
        "_str16__pop",
        // may_fail
        true,
        // mut_req
        true,
        //
        //
        // meth_args
        vec![],
        // ret_vals
        vec![methods::new_proto_arg("", "char", false, false)],
    );
    methods::declare_prototype(
        "slice,str",
        "pop",
        "_str16__pop",
        // may_fail
        true,
        // mut_req
        true,
        //
        //
        // meth_args
        vec![],
        // ret_vals
        vec![methods::new_proto_arg("", "char", false, false)],
    );

    // push - push a char to the end of a string
    methods::declare_prototype(
        "^str,8",
        "push",
        "_str8__push",
        // may_fail
        true,
        // mut_req
        true,
        //
        //
        // meth_args
        vec![methods::new_proto_arg("", "char", false, false)],
        // ret_vals
        vec![],
    );
    methods::declare_prototype(
        "^str,16",
        "push",
        "_str16__push",
        // may_fail
        true,
        // mut_req
        true,
        //
        //
        // meth_args
        vec![methods::new_proto_arg("", "char", false, false)],
        // ret_vals
        vec![],
    );
    methods::declare_prototype(
        "str",
        "push",
        "_str16__push",
        // may_fail
        true,
        // mut_req
        true,
        //
        //
        // meth_args
        vec![methods::new_proto_arg("", "char", false, false)],
        // ret_vals
        vec![],
    );
    methods::declare_prototype(
        "slice,str",
        "push",
        "_str16__push",
        // may_fail
        true,
        // mut_req
        true,
        //
        //
        // meth_args
        vec![methods::new_proto_arg("", "char", false, false)],
        // ret_vals
        vec![],
    );
}

fn check_variable(ln_no: u64, epart: &str) -> bool {
    match outputs::get_var_state(&epart) {
        Some(var_state) => {
            if var_state.maybe_def {
                errmsg(
                    ln_no,
                    &format!(
                        "Cannot use value of possibly undefined variable `{}`.",
                        epart
                    ),
                );
                return true;
            } else if !var_state.defined {
                errmsg(
                    ln_no,
                    &format!("Cannot use value of undefined variable `{}`.", epart),
                );
                return true;
            }
            // else; everything is okay; mark as used...
            outputs::push_var_bind_event(epart, ln_no, "use");
        }
        None => {}
    }
    return false;
}

fn resolve_supplied_arg(ln_no: u64, supplied: &str) -> Option<String> {
    let resolved_arg: String;

    if array::arg_is_array(&supplied) {
        match array::get_value(ln_no, &supplied) {
            Some(temp_var) => {
                resolved_arg = format!(".{}", temp_var);
            }
            None => return None,
        }
    } else if type_strings::arg_is_strings_index(&supplied) {
        match type_strings::get_value(ln_no, &supplied) {
            Some(temp_var) => {
                resolved_arg = format!(".{}", temp_var);
            }
            None => return None,
        }
    } else if outputs::varname_is_fn_arg_in_active_fn(supplied) {
        resolved_arg = format!(".{}", outputs::get_fn_arg_varname_in_active_fn(supplied));
    } else if outputs::get_vartype(supplied).is_some() {
        resolved_arg = format!(".{}", supplied);
    } else {
        resolved_arg = supplied.to_string();
    }

    return Some(resolved_arg);
}

//----------------------------------------------------------------------------//
// cap - get string capacity                                                  //
//----------------------------------------------------------------------------//
fn as_cap(ln_no: u64, vtype: &str, varname: &str) -> bool {
    if check_variable(ln_no, varname) {
        return true;
    }
    let resolved_vname: String = match resolve_supplied_arg(ln_no, &varname) {
        Some(resolved) => resolved,
        None => {
            errmsg(ln_no, &format!("Println: Unable to resolve `{}`.", varname));
            return true;
        }
    };

    if vtype.starts_with("str,8") {
        let retval: String = "_str8__cap__ret_0".to_string();
        outputs::mark_temptype_in_active_fn(&format!("var__u8 {}", retval));
        outputs::lines_main_push(&format!("    get_alloc__str8 .{retval} {resolved_vname}"));
        //
    } else if vtype.starts_with("str,16") || vtype == "str" || vtype == "slice,str" {
        let retval: String = "_str16__cap__ret_0".to_string();
        outputs::mark_temptype_in_active_fn(&format!("var__u16 {}", retval));
        outputs::lines_main_push(&format!("    get_alloc__str16 .{retval} {resolved_vname}"));
        //
    }

    return false;
}

//----------------------------------------------------------------------------//
// len - get string length                                                    //
//----------------------------------------------------------------------------//
fn as_len(ln_no: u64, vtype: &str, varname: &str) -> bool {
    if check_variable(ln_no, varname) {
        return true;
    }
    let resolved_vname: String = match resolve_supplied_arg(ln_no, &varname) {
        Some(resolved) => resolved,
        None => {
            errmsg(ln_no, &format!("Println: Unable to resolve `{}`.", varname));
            return true;
        }
    };

    if vtype.starts_with("str,8") {
        let retval: String = "_str8__len__ret_0".to_string();
        outputs::mark_temptype_in_active_fn(&format!("var__u8 {}", retval));
        outputs::lines_main_push(&format!("    get_length__str8 .{retval} {resolved_vname}"));
        //
    } else if vtype.starts_with("str,16") || vtype == "str" || vtype == "slice,str" {
        let retval: String = "_str16__len__ret_0".to_string();
        outputs::mark_temptype_in_active_fn(&format!("var__u16 {}", retval));
        outputs::lines_main_push(&format!("    get_length__str16 .{retval} {resolved_vname}"));
        //
    }

    return false;
}

//----------------------------------------------------------------------------//
// pop - pop and return a char off the end of a string                        //
//----------------------------------------------------------------------------//
fn as_pop(ln_no: u64, vtype: &str, varname: &str) -> bool {
    let meth_name: String;

    if check_variable(ln_no, varname) {
        return true;
    }
    let resolved_vname: String = match resolve_supplied_arg(ln_no, &varname) {
        Some(resolved) => resolved,
        None => {
            errmsg(ln_no, &format!("Println: Unable to resolve `{}`.", varname));
            return true;
        }
    };

    outputs::update_active_fn_stack(1, 1);

    //------------------------------------------------------------------------//
    // Mark required local variables.                                         //
    //------------------------------------------------------------------------//
    outputs::set_cmpres_in_active_fn();
    outputs::set_error_in_active_fn();
    outputs::set_array_ptr_in_active_fn();

    if vtype.starts_with("str,8") {
        meth_name = "str8__pop".to_string();
        let len_retval: String = "_str8__len__ret_0".to_string();

        //--------------------------------------------------------------------//
        // Mark required local variables.                                     //
        //--------------------------------------------------------------------//
        outputs::mark_temptype_in_active_fn(&format!("var__u8 {}", len_retval));

        //--------------------------------------------------------------------//
        // Check if current string length > 0.                                //
        //--------------------------------------------------------------------//
        outputs::lines_main_push(&format!(
            "    get_length__str8 .{len_retval} {resolved_vname}"
        ));

        outputs::lines_main_push(&format!("    eval_gt__u8 ._cmpres .{len_retval} 0"));
        outputs::lines_main_push("    if ._cmpres");

        outputs::lines_main_push(&format!("        decrement__u8 .{len_retval}"));
        outputs::lines_main_push(&format!(
            "        ref__str8 ._temp_ptr {resolved_vname} .{len_retval}"
        ));

        let retval: String = format!("_{meth_name}__ret_0");
        outputs::mark_temptype_in_active_fn(&format!("var__char {retval}"));

        outputs::lines_main_push(&format!("        equals__u8_u8ptr .{retval} ._temp_ptr"));
        outputs::lines_main_push(&format!("        equals__u8ptr_u8 ._temp_ptr 0"));
        outputs::lines_main_push(&format!(
            "        set_length__str8 {resolved_vname} .{len_retval}"
        ));
        outputs::lines_main_push(&format!("        equals__bool_bool ._error false"));
        outputs::lines_main_push("    else");
        outputs::lines_main_push(&format!("        equals__bool_bool ._error true"));
        outputs::lines_main_push("    endif");
        outputs::lines_main_push("");
        //
    } else if vtype.starts_with("str,16") || vtype == "str" || vtype == "slice,str" {
        meth_name = "str16__pop".to_string();
        let len_retval: String = "_str16__len__ret_0".to_string();

        //--------------------------------------------------------------------//
        // Mark required local variables.                                     //
        //--------------------------------------------------------------------//
        outputs::mark_temptype_in_active_fn(&format!("var__u16 {}", len_retval));

        //--------------------------------------------------------------------//
        // Check if current string length > 0.                                //
        //--------------------------------------------------------------------//
        outputs::lines_main_push(&format!(
            "    get_length__str16 .{len_retval} {resolved_vname}"
        ));

        outputs::lines_main_push(&format!("    eval_gt__u16 ._cmpres .{len_retval} 0"));
        outputs::lines_main_push("    if ._cmpres");

        outputs::lines_main_push(&format!("        decrement__u16 .{len_retval}"));
        outputs::lines_main_push(&format!(
            "        ref__str16 ._temp_ptr {resolved_vname} .{len_retval}"
        ));

        let retval: String = format!("_{meth_name}__ret_0");
        outputs::mark_temptype_in_active_fn(&format!("var__char {retval}"));

        outputs::lines_main_push(&format!("        equals__u8_u8ptr .{retval} ._temp_ptr"));
        outputs::lines_main_push(&format!("        equals__u8ptr_u8 ._temp_ptr 0"));

        outputs::lines_main_push(&format!(
            "        set_length__str16 {resolved_vname} .{len_retval}"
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
// push - push a char to the end of a string                                  //
//----------------------------------------------------------------------------//
fn as_push(
    ln_no: u64,
    part: &LinePart,
    line: &str,
    vtype: &str,
    methname: &str,
    varname: &str,
) -> bool {
    if check_variable(ln_no, varname) {
        return true;
    }
    let resolved_vname: String = match resolve_supplied_arg(part.ln_no, &varname) {
        Some(resolved) => resolved,
        None => {
            errmsg(
                part.ln_no,
                &format!("Println: Unable to resolve `{}`.", varname),
            );
            return true;
        }
    };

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
                "Method `string.push()` expects exactly one argument; got {}.",
                methargs.len()
            ),
        );
        return true;
    }
    let metharg0: String = methargs[0].clone();
    let metharg: String = metharg0.clone();

    outputs::update_active_fn_stack(1, 1);

    //------------------------------------------------------------------------//
    // Create the evaluation operations (in order)                            //
    //------------------------------------------------------------------------//
    let stk_basename: String = "_stk_8".to_string();

    let metharg_is_ref: bool = metharg.starts_with("@");
    let metharg = match metharg_is_ref {
        true => &metharg[1..],
        false => &metharg,
    };

    if check_variable(ln_no, &metharg) {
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
                // resolved_arg = metharg.to_string();
            } else if vtype == "u8" || vtype == "u8:ptr" || vtype == "char" || vtype == "char:ptr" {
                if vtype == "u8:ptr" || vtype == "char:ptr" {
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

                dataset_lines.push(format!(
                    "    equals__u8_u8{} .{}_0 .{}",
                    metharg_ptr_str, stk_basename, resolved_arg
                ));
            } else {
                errmsg(
                    part.ln_no,
                    &format!("Unhandled vartype `{}` for `{}`.", vtype, &metharg),
                );
                return true;
            }
        }
        None => {
            if fn_args::is_type_char(part.ln_no, metharg, true) {
                dataset_lines.push(format!(
                    "    equals__char_char .{}_0 {}",
                    stk_basename, metharg
                ));
            } else {
                errmsg(
                    part.ln_no,
                    &format!("Unsupported variable/value `{}` in method call.", metharg),
                );
                return true;
            }
        }
    }

    if vtype.starts_with("str,8") {
        let cap_retval: String = "_str8__cap__ret_0".to_string();
        let len_retval: String = "_str8__len__ret_0".to_string();

        //--------------------------------------------------------------------//
        // Mark required local variables.                                     //
        //--------------------------------------------------------------------//
        outputs::set_cmpres_in_active_fn();
        outputs::set_error_in_active_fn();
        outputs::set_array_ptr_in_active_fn();
        outputs::mark_temptype_in_active_fn(&format!("var__u8 {}", cap_retval));
        outputs::mark_temptype_in_active_fn(&format!("var__u8 {}", len_retval));

        //--------------------------------------------------------------------//
        // Check if current string length is less than allocated.             //
        //--------------------------------------------------------------------//
        outputs::lines_main_push(&format!(
            "    get_alloc__str8 .{cap_retval} {resolved_vname}"
        ));
        outputs::lines_main_push(&format!(
            "    get_length__str8 .{len_retval} {resolved_vname}"
        ));

        outputs::lines_main_push(&format!(
            "    eval_lt__u8 ._cmpres .{len_retval} .{cap_retval}"
        ));
        outputs::lines_main_push("    if ._cmpres");

        for dataset_ln in dataset_lines {
            outputs::lines_main_push(&format!("    {dataset_ln}"));
        }

        outputs::lines_main_push(&format!(
            "        ref__str8 ._temp_ptr {resolved_vname} .{len_retval}"
        ));

        outputs::lines_main_push(&format!(
            "        equals__u8ptr_u8 ._temp_ptr .{stk_basename}_0"
        ));

        outputs::lines_main_push(&format!("        increment__u8 .{len_retval}"));
        outputs::lines_main_push(&format!(
            "        set_length__str8 {resolved_vname} .{len_retval}"
        ));
        outputs::lines_main_push(&format!("        equals__bool_bool ._error false"));
        outputs::lines_main_push("    else");
        outputs::lines_main_push(&format!("        equals__bool_bool ._error true"));
        outputs::lines_main_push("    endif");
        outputs::lines_main_push("");
        //
    } else if vtype.starts_with("str,16") || vtype == "str" || vtype == "slice,str" {
        let cap_retval: String = "_str16__cap__ret_0".to_string();
        let len_retval: String = "_str16__len__ret_0".to_string();

        //--------------------------------------------------------------------//
        // Mark required local variables.                                     //
        //--------------------------------------------------------------------//
        outputs::set_cmpres_in_active_fn();
        outputs::set_error_in_active_fn();
        outputs::set_array_ptr_in_active_fn();
        outputs::mark_temptype_in_active_fn(&format!("var__u16 {}", cap_retval));
        outputs::mark_temptype_in_active_fn(&format!("var__u16 {}", len_retval));

        //--------------------------------------------------------------------//
        // Check if current string length is less than allocated.             //
        //--------------------------------------------------------------------//
        outputs::lines_main_push(&format!(
            "    get_alloc__str16 .{cap_retval} {resolved_vname}"
        ));
        outputs::lines_main_push(&format!(
            "    get_length__str16 .{len_retval} {resolved_vname}"
        ));

        outputs::lines_main_push(&format!(
            "    eval_lt__u16 ._cmpres .{len_retval} .{cap_retval}"
        ));
        outputs::lines_main_push("    if ._cmpres");

        for dataset_ln in dataset_lines {
            outputs::lines_main_push(&format!("    {dataset_ln}"));
        }

        outputs::lines_main_push(&format!(
            "        ref__str16 ._temp_ptr {resolved_vname} .{len_retval}"
        ));

        outputs::lines_main_push(&format!(
            "        equals__u8ptr_u8 ._temp_ptr .{stk_basename}_0"
        ));

        outputs::lines_main_push(&format!("        increment__u16 .{len_retval}"));
        outputs::lines_main_push(&format!(
            "        set_length__str16 {resolved_vname} .{len_retval}"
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

pub fn now(part: LinePart, line: &str) -> bool {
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
                println!(
                    "ln:{}; Unhandled may-fail terminator `{}`",
                    part.ln_no, ln_term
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
            return as_pop(ln_no, &vtype, &varname);
        }
        "push" => {
            return as_push(ln_no, &part, line, &vtype, &methname, &varname);
        }
        _ => {
            errmsg(
                ln_no,
                &format!("Unsupported method `{}` for type string.", methname_str),
            );
            return true;
        }
    }
}
