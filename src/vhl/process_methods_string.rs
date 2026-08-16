use crate::vhl::check;
use crate::vhl::outputs;

use crate::vhl::errmsg::errmsg;
use crate::vhl::errmsg::VError;
use crate::vhl::evalpart;
use crate::vhl::fn_args;
use crate::vhl::line_part;
use crate::vhl::line_part::LinePart;
use crate::vhl::methods;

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

//----------------------------------------------------------------------------//
// cap - get string capacity                                                  //
//----------------------------------------------------------------------------//
fn as_cap(ln_no: u64, vtype: &str, varname: &str) -> Result<(), VError> {
    check::variable(ln_no, varname)?;

    let resolved_vname = fn_args::resolve_supplied_arg(ln_no, &varname, false)?;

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

    return Ok(());
}

// //----------------------------------------------------------------------------//
// // copy - copy the contents of one string into another                        //
// //----------------------------------------------------------------------------//
// fn as_copy(
//     ln_no: u64,
//     part: &LinePart,
//     line: &str,
//     vtype: &str,
//     methname: &str,
//     varname: &str,
// ) -> bool {
//     // if check::variable(ln_no, varname) {
//     //     return true;
//     // }
//     // if check::indexable_elems_are_mut(varname, ln_no) {
//     //     return true;
//     // }
//     // if check::set_bind_def(&varname, ln_no) {
//     //     return true;
//     // }

//     // let resolved_vname: String = match fn_args::resolve_supplied_arg(part.ln_no, &varname) {
//     //     Some(resolved) => resolved,
//     //     None => {
//     //         return errmsg(
//     //             part.ln_no,
//     //             &format!("Println: Unable to resolve `{}`.", varname),
//     //         );
//     //         return true;
//     //     }
//     // };

//     // let methargs: Vec<String> = match methods::get_method_args(&part) {
//     //     Some(ma) => ma,
//     //     None => {
//     //         return errmsg(
//     //             part.ln_no,
//     //             &format!("Unable to retrieve arguments for method `{vtype}.{methname}`."),
//     //         );
//     //         return true;
//     //     }
//     // };

//     // if methargs.len() != 1 {
//     //     return errmsg(
//     //         part.ln_no,
//     //         &format!(
//     //             "Method `string.copy()` expects exactly one argument; got {}.",
//     //             methargs.len()
//     //         ),
//     //     );
//     //     return true;
//     // }
//     // let metharg0: String = methargs[0].clone();
//     // let metharg: String = metharg0.clone();

//     // outputs::update_active_fn_stack(1, 1);

//     //     //------------------------------------------------------------------------//
//     //     // Create the evaluation operations (in order)                            //
//     //     //------------------------------------------------------------------------//
//     //     let stk_basename: String = "_stk_8".to_string();

//     //     let metharg_is_ref: bool = metharg.starts_with("@");
//     //     let metharg = match metharg_is_ref {
//     //         true => &metharg[1..],
//     //         false => &metharg,
//     //     };

//     //     if metharg.starts_with("'") && metharg.ends_with("'") {
//     //         // not a variable; don't do a variable check...
//     //     } else if check::variable(ln_no, &metharg) {
//     //         return true;
//     //     }

//     //     let metharg_type: Option<String> = evalpart::get_basetype(part.ln_no, &metharg, true);
//     //     let metharg_ptr_str = match evalpart::is_direct_deref(&metharg) {
//     //         true => "ptr".to_string(),
//     //         false => match metharg_type {
//     //             Some(ref arg_type) => {
//     //                 if arg_type.ends_with(":ptr") {
//     //                     "ptr".to_string()
//     //                 } else {
//     //                     "".to_string()
//     //                 }
//     //             }
//     //             None => "".to_string(),
//     //         },
//     //     };

//     //     let trimmed: String = line.trim().to_string();
//     //     outputs::lines_main_push(&format!("    # {}", trimmed));

//     // //     let mut dataset_lines: Vec<String> = vec![];

//     //     match metharg_type {
//     //         Some(ref vtype) => {
//     //             let resolved_arg: String;
//     //             if metharg_is_ref {
//     //                 // we are getting a pointer address instead of underlying value
//     //                 if !vtype.ends_with(":ptr") {
//     //                     return errmsg(
//     //                         part.ln_no,
//     //                         &format!("Unsupported reference of `{}` in method.", metharg0),
//     //                     );
//     //                     return true;
//     //                 }
//     //                 // resolved_arg = metharg.to_string();
//     //             // } else if vtype == "u8" || vtype == "u8:ptr" || vtype == "char" || vtype == "char:ptr" {
//     //             //     if vtype == "u8:ptr" || vtype == "char:ptr" {
//     //             //         resolved_arg = metharg.to_string();
//     //             //     } else {
//     //             //         match fn_args::get_u8_value_str(part.ln_no, metharg, true) {
//     //             //             Some(u8val) => {
//     //             //                 resolved_arg = u8val.clone();
//     //             //             }
//     //             //             None => {
//     //             //                 return errmsg(
//     //             //                     part.ln_no,
//     //             //                     &format!("Failed to get u8 value of `{}`.", metharg),
//     //             //                 );
//     //             //                 return true;
//     //             //             }
//     //             //         }
//     //             //     }

//     //             //     dataset_lines.push(format!(
//     //             //         "    equals__u8_u8{} .{}_0 .{}",
//     //             //         metharg_ptr_str, stk_basename, resolved_arg
//     //             //     ));
//     //             // } else {
//     //             //     return errmsg(
//     //             //         part.ln_no,
//     //             //         &format!("Unhandled vartype `{}` for `{}`.", vtype, &metharg),
//     //             //     );
//     //             //     return true;
//     //             // }
//     //         }
//     //         None => {
//     //             // if fn_args::is_type_char(part.ln_no, metharg, true) {
//     //             //     dataset_lines.push(format!(
//     //             //         "    equals__char_char .{}_0 {}",
//     //             //         stk_basename, metharg
//     //             //     ));
//     //             // } else {
//     //             //     return errmsg(
//     //             //         part.ln_no,
//     //             //         &format!("Unsupported variable/value `{}` in method call.", metharg),
//     //             //     );
//     //             //     return true;
//     //             // }
//     //         }
//     //     }

//     // //     if vtype.starts_with("str,8") {
//     // //         let cap_retval: String = "_str8__cap__ret_0".to_string();
//     // //         let len_retval: String = "_str8__len__ret_0".to_string();

//     // //         //--------------------------------------------------------------------//
//     // //         // Mark required local variables.                                     //
//     // //         //--------------------------------------------------------------------//
//     // //         outputs::set_cmpres_in_active_fn();
//     // //         outputs::set_error_in_active_fn();
//     // //         outputs::set_array_ptr_in_active_fn();
//     // //         outputs::mark_temptype_in_active_fn(&format!("var__u8 {}", cap_retval));
//     // //         outputs::mark_temptype_in_active_fn(&format!("var__u8 {}", len_retval));

//     // //         //--------------------------------------------------------------------//
//     // //         // Check if current string length is less than allocated.             //
//     // //         //--------------------------------------------------------------------//
//     // //         outputs::lines_main_push(&format!(
//     // //             "    get_alloc__str8 .{cap_retval} {resolved_vname}"
//     // //         ));
//     // //         outputs::lines_main_push(&format!(
//     // //             "    get_length__str8 .{len_retval} {resolved_vname}"
//     // //         ));

//     // //         outputs::lines_main_push(&format!(
//     // //             "    eval_lt__u8 ._cmpres .{len_retval} .{cap_retval}"
//     // //         ));
//     // //         outputs::lines_main_push("    if ._cmpres");

//     // //         for dataset_ln in dataset_lines {
//     // //             outputs::lines_main_push(&format!("    {dataset_ln}"));
//     // //         }

//     // //         outputs::lines_main_push(&format!(
//     // //             "        ref__str8__unsafe ._temp_ptr {resolved_vname} .{len_retval}"
//     // //         ));

//     // //         outputs::lines_main_push(&format!(
//     // //             "        equals__u8ptr_u8 ._temp_ptr .{stk_basename}_0"
//     // //         ));

//     // //         outputs::lines_main_push(&format!("        increment__u8 .{len_retval}"));
//     // //         outputs::lines_main_push(&format!(
//     // //             "        set_length__str8 {resolved_vname} .{len_retval}"
//     // //         ));
//     // //         outputs::lines_main_push(&format!("        equals__bool_bool ._error false"));
//     // //         outputs::lines_main_push("    else");
//     // //         outputs::lines_main_push(&format!("        equals__bool_bool ._error true"));
//     // //         outputs::lines_main_push("    endif");
//     // //         outputs::lines_main_push("");
//     // //         //
//     // //     } else if vtype.starts_with("str,16") || vtype == "str" || vtype == "slice,str" {
//     // //         let cap_retval: String = "_str16__cap__ret_0".to_string();
//     // //         let len_retval: String = "_str16__len__ret_0".to_string();

//     // //         //--------------------------------------------------------------------//
//     // //         // Mark required local variables.                                     //
//     // //         //--------------------------------------------------------------------//
//     // //         outputs::set_cmpres_in_active_fn();
//     // //         outputs::set_error_in_active_fn();
//     // //         outputs::set_array_ptr_in_active_fn();
//     // //         outputs::mark_temptype_in_active_fn(&format!("var__u16 {}", cap_retval));
//     // //         outputs::mark_temptype_in_active_fn(&format!("var__u16 {}", len_retval));

//     // //         //--------------------------------------------------------------------//
//     // //         // Check if current string length is less than allocated.             //
//     // //         //--------------------------------------------------------------------//
//     // //         outputs::lines_main_push(&format!(
//     // //             "    get_alloc__str16 .{cap_retval} {resolved_vname}"
//     // //         ));
//     // //         outputs::lines_main_push(&format!(
//     // //             "    get_length__str16 .{len_retval} {resolved_vname}"
//     // //         ));

//     // //         outputs::lines_main_push(&format!(
//     // //             "    eval_lt__u16 ._cmpres .{len_retval} .{cap_retval}"
//     // //         ));
//     // //         outputs::lines_main_push("    if ._cmpres");

//     // //         for dataset_ln in dataset_lines {
//     // //             outputs::lines_main_push(&format!("    {dataset_ln}"));
//     // //         }

//     // //         outputs::lines_main_push(&format!(
//     // //             "        ref__str16__unsafe ._temp_ptr {resolved_vname} .{len_retval}"
//     // //         ));

//     // //         outputs::lines_main_push(&format!(
//     // //             "        equals__u8ptr_u8 ._temp_ptr .{stk_basename}_0"
//     // //         ));

//     // //         outputs::lines_main_push(&format!("        increment__u16 .{len_retval}"));
//     // //         outputs::lines_main_push(&format!(
//     // //             "        set_length__str16 {resolved_vname} .{len_retval}"
//     // //         ));
//     // //         outputs::lines_main_push(&format!("        equals__bool_bool ._error false"));
//     // //         outputs::lines_main_push("    else");
//     // //         outputs::lines_main_push(&format!("        equals__bool_bool ._error true"));
//     // //         outputs::lines_main_push("    endif");
//     // //         outputs::lines_main_push("");
//     // //         //
//     // //     }

//     return false;
// }

//----------------------------------------------------------------------------//
// len - get string length                                                    //
//----------------------------------------------------------------------------//
fn as_len(ln_no: u64, vtype: &str, varname: &str) -> Result<(), VError> {
    check::variable(ln_no, varname)?;

    let resolved_vname = fn_args::resolve_supplied_arg(ln_no, &varname, false)?;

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

    return Ok(());
}

//----------------------------------------------------------------------------//
// pop - pop and return a char off the end of a string                        //
//----------------------------------------------------------------------------//
fn as_pop(ln_no: u64, line: &str, vtype: &str, varname: &str) -> Result<(), VError> {
    let meth_name: String;

    check::variable(ln_no, varname)?;
    check::indexable_elems_are_mut(varname, ln_no)?;
    check::set_bind_def(&varname, ln_no)?;

    let resolved_vname = fn_args::resolve_supplied_arg(ln_no, &varname, false)?;

    outputs::update_active_fn_stack(1, 1);

    //------------------------------------------------------------------------//
    // Mark required local variables.                                         //
    //------------------------------------------------------------------------//
    outputs::set_cmpres_in_active_fn();
    outputs::set_error_in_active_fn();
    outputs::set_array_ptr_in_active_fn();

    let trimmed: String = line.trim().to_string();
    outputs::lines_main_push(&format!("    # {}", trimmed));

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
            "        ref__str8__unsafe ._temp_ptr {resolved_vname} .{len_retval}"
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
            "        ref__str16__unsafe ._temp_ptr {resolved_vname} .{len_retval}"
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

    return Ok(());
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
) -> Result<(), VError> {
    check::variable(ln_no, varname)?;
    check::indexable_elems_are_mut(varname, ln_no)?;
    check::set_bind_def(&varname, ln_no)?;

    let resolved_vname = fn_args::resolve_supplied_arg(part.ln_no, &varname, false)?;

    let methargs = methods::get_method_args(&part)?;

    if methargs.len() != 1 {
        return errmsg(
            part.ln_no,
            &format!(
                "Method `{vtype}.{methname}()` expects exactly one argument; got {}.",
                methargs.len()
            ),
        );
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

    if metharg.starts_with("'") && metharg.ends_with("'") {
        // not a variable; don't do a variable check...
    } else {
        check::variable(ln_no, &metharg)?;
    }

    let metharg_type = evalpart::get_basetype(part.ln_no, &metharg, true, true);
    let metharg_ptr_str = match evalpart::is_direct_deref(&metharg) {
        true => "ptr".to_string(),
        false => match metharg_type {
            Ok(ref arg_type) => {
                if arg_type.ends_with(":ptr") {
                    "ptr".to_string()
                } else {
                    "".to_string()
                }
            }
            Err(_) => "".to_string(),
        },
    };

    let trimmed: String = line.trim().to_string();
    outputs::lines_main_push(&format!("    # {}", trimmed));

    let mut dataset_lines: Vec<String> = vec![];

    match metharg_type {
        Ok(ref vtype) => {
            let resolved_arg: String;
            if metharg_is_ref {
                // we are getting a pointer address instead of underlying value
                if !vtype.ends_with(":ptr") {
                    return errmsg(
                        part.ln_no,
                        &format!("Unsupported reference of `{}` in method.", metharg0),
                    );
                }
                // resolved_arg = metharg.to_string();
            } else if vtype == "u8" || vtype == "u8:ptr" || vtype == "char" || vtype == "char:ptr" {
                if vtype == "u8:ptr" || vtype == "char:ptr" {
                    resolved_arg = metharg.to_string();
                } else {
                    resolved_arg = fn_args::get_u8_value_str(part.ln_no, metharg, true)?;
                }

                dataset_lines.push(format!(
                    "    equals__u8_u8{} .{}_0 {}",
                    metharg_ptr_str, stk_basename, resolved_arg
                ));
            } else {
                return errmsg(
                    part.ln_no,
                    &format!("Unhandled vartype `{}` for `{}`.", vtype, &metharg),
                );
            }
        }
        Err(_) => {
            if fn_args::is_type_char(part.ln_no, metharg, true) {
                dataset_lines.push(format!(
                    "    equals__char_char .{}_0 {}",
                    stk_basename, metharg
                ));
            } else {
                return errmsg(
                    part.ln_no,
                    &format!("Unsupported variable/value `{}` in method call.", metharg),
                );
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
            "        ref__str8__unsafe ._temp_ptr {resolved_vname} .{len_retval}"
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
            "        ref__str16__unsafe ._temp_ptr {resolved_vname} .{len_retval}"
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

    return Ok(());
}

pub fn now(part: LinePart, line: &str) -> Result<(), VError> {
    let ln_no: u64 = part.ln_no;

    let methname = methods::get_method_name(&part, false)?;
    let varname = methods::get_variable_name(&part, false)?;
    let vtype: String = match outputs::get_vartype(&varname) {
        Some(typ) => typ.clone(),
        None => {
            return errmsg(
                part.ln_no,
                &format!("Unable to determine vartype of `{}`.", &varname),
            );
        }
    };

    // Check if this method is one that can fail
    let method_may_fail = methods::get_method_may_fail(&part)?;

    // Check for a valid line terminator. `;/?`
    let ln_term: String = match line_part::get_line_terminator(line) {
        Some(t) => t,
        None => {
            return errmsg(
                part.ln_no,
                &format!("Statements must end with a terminator; generally a `;`."),
            );
        }
    };
    if method_may_fail {
        if !ln_term.starts_with("?") {
            return errmsg(
                part.ln_no,
                &format!("This statement may-fail; must use a `?-type` terminator."),
            );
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
                return errmsg(
                    part.ln_no,
                    &format!("Unhandled may-fail terminator `{}`.", ln_term),
                );
            }
        }
    } else {
        if !ln_term.starts_with(";") {
            return errmsg(
                part.ln_no,
                &format!("This statement can't fail; must use a `;` terminator."),
            );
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
            return as_pop(ln_no, line, &vtype, &varname);
        }
        "push" => {
            return as_push(ln_no, &part, line, &vtype, &methname, &varname);
        }
        _ => {
            return errmsg(
                ln_no,
                &format!("Unsupported method `{}` for type string.", methname_str),
            );
        }
    }
}
