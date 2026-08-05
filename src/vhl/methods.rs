#![allow(static_mut_refs)]

use crate::vhl::outputs;

use crate::vhl::errmsg::errmsg;
use crate::vhl::line_part;
use crate::vhl::line_part::LinePart;

use crate::vhl::process_methods_array;
use crate::vhl::process_methods_file;
use crate::vhl::process_methods_string;

#[derive(Clone)]
pub struct ProtoArg {
    _ArgName: String,
    ArgType: String,
    _ArgIsMut: bool,
    ArgIsOpt: bool,
}

pub fn new_proto_arg(aname: &str, atype: &str, is_mut: bool, is_opt: bool) -> ProtoArg {
    return ProtoArg {
        _ArgName: aname.to_string(),
        ArgType: atype.to_string(),
        _ArgIsMut: is_mut,
        ArgIsOpt: is_opt,
    };
}

struct MethodProto {
    datatype: String,  // datatype having the method
    meth_name: String, // name of the method
    ret_base: String,  // basename for return value
    may_fail: bool,    // method may fail?
    mut_req: bool,     // method requires mutable datatype
    //
    _req_args: u8,             // number of required arguments
    _meth_args: Vec<ProtoArg>, // method arguments
    ret_vals: Vec<ProtoArg>,   // method return values
}

fn new_method_proto(
    datatype: &str,
    meth_name: &str,
    ret_base: &str,
    may_fail: bool,
    mut_req: bool,
    //
    meth_args: Vec<ProtoArg>,
    ret_vals: Vec<ProtoArg>,
) -> MethodProto {
    let mut n_req_args: u8 = 0;
    for meth_arg in &meth_args {
        if !meth_arg.ArgIsOpt {
            n_req_args += 1;
        }
    }

    return MethodProto {
        datatype: datatype.to_string(),
        meth_name: meth_name.to_string(),
        ret_base: ret_base.to_string(),
        may_fail: may_fail,
        mut_req: mut_req,
        //
        _req_args: n_req_args,
        _meth_args: meth_args.clone(),
        ret_vals: ret_vals.clone(),
    };
}

static mut PROTOTYPES: Vec<MethodProto> = Vec::new();
static mut METHOD_STAR_TYPES: Vec<String> = Vec::new();

fn clear_star_types() {
    unsafe {
        METHOD_STAR_TYPES = vec![];
    }
}

pub fn push_star_type(stype: &str) {
    unsafe {
        METHOD_STAR_TYPES.push(stype.to_string());
    }
}

pub fn get_star_type_by_pos(pos: usize) -> Option<String> {
    unsafe {
        if METHOD_STAR_TYPES.len() <= pos {
            return None;
        } else {
            return Some(METHOD_STAR_TYPES[pos].clone());
        }
    }
}

pub fn declare_prototype(
    datatype: &str,
    meth_name: &str,
    ret_base: &str,
    may_fail: bool,
    mut_req: bool,
    //
    meth_args: Vec<ProtoArg>,
    ret_vals: Vec<ProtoArg>,
) -> bool {
    unsafe {
        PROTOTYPES.push(new_method_proto(
            datatype, meth_name, ret_base, may_fail, mut_req, //
            meth_args, ret_vals,
        ));
    }
    return false;
}

pub fn get_variable_name(part: &LinePart) -> Option<String> {
    let varname: String;
    if part.next.contains(".") {
        let dot_ind: usize = part.next.find('.').unwrap();
        varname = part.next[..dot_ind].to_string();

        return Some(varname);
    }
    return None;
}

pub fn get_method_name(part: &LinePart) -> Option<String> {
    let method_name: String;
    if part.next.contains(".") {
        let dot_ind: usize = part.next.find('.').unwrap();
        let paren_ind: usize = part.next.find('(').unwrap();
        method_name = part.next[dot_ind + 1..paren_ind].to_string();

        return Some(method_name);
    }
    return None;
}

pub fn get_method_may_fail(part: &LinePart) -> Option<bool> {
    let method_name: String = match get_method_name(&part) {
        Some(m) => m,
        None => {
            errmsg(
                part.ln_no,
                &format!("Unable to get method name from method call."),
            );
            return None;
        }
    };

    let vname: String = match get_variable_name(&part) {
        Some(v) => v,
        None => {
            errmsg(
                part.ln_no,
                &format!("Unable to get variable name from method call."),
            );
            return None;
        }
    };

    let vtype: String = match outputs::get_vartype(&vname) {
        Some(t) => t,
        None => {
            errmsg(
                part.ln_no,
                &format!("Unable to get variable type from method call."),
            );
            return None;
        }
    };

    unsafe {
        for proto in PROTOTYPES.iter() {
            if proto.datatype.starts_with("^") {
                let typestart: String = proto.datatype[1..].to_string();

                if !vtype.starts_with(&typestart) {
                    continue;
                }
            } else if proto.datatype != vtype {
                continue;
            }
            if proto.meth_name != method_name {
                continue;
            }

            return Some(proto.may_fail);
        }
    }
    return None;
}

pub fn get_method_mut_required(part: &LinePart) -> Option<bool> {
    let method_name: String = match get_method_name(&part) {
        Some(m) => m,
        None => {
            errmsg(
                part.ln_no,
                &format!("Unable to get method name from method call."),
            );
            return None;
        }
    };

    let vname: String = match get_variable_name(&part) {
        Some(v) => v,
        None => {
            errmsg(
                part.ln_no,
                &format!("Unable to get variable name from method call."),
            );
            return None;
        }
    };

    let vtype: String = match outputs::get_vartype(&vname) {
        Some(t) => t,
        None => {
            errmsg(
                part.ln_no,
                &format!("Unable to get variable type from method call."),
            );
            return None;
        }
    };

    unsafe {
        for proto in PROTOTYPES.iter() {
            if proto.datatype.starts_with("^") {
                let typestart: String = proto.datatype[1..].to_string();

                if !vtype.starts_with(&typestart) {
                    continue;
                }
            } else if proto.datatype != vtype {
                continue;
            }
            if proto.meth_name != method_name {
                continue;
            }

            return Some(proto.mut_req);
        }
    }
    return None;
}

pub fn linepart_is_method(part: &LinePart) -> bool {
    if get_variable_name(part).is_none() {
        return false;
    }
    if get_method_name(part).is_none() {
        return false;
    }
    return true;
}

// pub fn get_required_arg_count(part: &LinePart) -> Option<u8> {
//     let method_name: String = match get_method_name(&part) {
//         Some(m) => m,
//         None => {
//             errmsg(part.ln_no, &format!(
//                 "Unable to get method name from method call."));
//             return None;
//         }
//     };

//     let vname: String = match get_variable_name(&part) {
//         Some(v) => v,
//         None => {
//             errmsg(part.ln_no, &format!(
//                 "Unable to get variable name from method call."));
//             return None;
//         }
//     };

//     let vtype: String = match outputs::get_vartype(&vname) {
//         Some(t) => t,
//         None => {
//             errmsg(part.ln_no, &format!(
//                 "Unable to get variable type from method call."));
//             return None;
//         }
//     };

//     unsafe {
//         for proto in PROTOTYPES.iter() {
//             if proto.datatype.starts_with("^") {
//                 let typestart: String = proto.datatype[1..].to_string();

//                 if !vtype.starts_with(&typestart) {
//                     continue;
//                 }
//             } else if proto.datatype != vtype {
//                 continue;
//             }
//             if proto.meth_name != method_name {
//                 continue;
//             }

//             return Some(proto.req_args);
//         }
//     }
//     return None;
// }

pub fn get_required_rets_count(part: &LinePart) -> Option<u8> {
    let method_name: String = match get_method_name(&part) {
        Some(m) => m,
        None => {
            errmsg(
                part.ln_no,
                &format!("Unable to get method name from method call."),
            );
            return None;
        }
    };

    let vname: String = match get_variable_name(&part) {
        Some(v) => v,
        None => {
            errmsg(
                part.ln_no,
                &format!("Unable to get variable name from method call."),
            );
            return None;
        }
    };

    let vtype: String = match outputs::get_vartype(&vname) {
        Some(t) => t,
        None => {
            errmsg(
                part.ln_no,
                &format!("Unable to get variable type from method call."),
            );
            return None;
        }
    };

    unsafe {
        for proto in PROTOTYPES.iter() {
            if proto.datatype.starts_with("^") {
                let typestart: String = proto.datatype[1..].to_string();

                if !vtype.starts_with(&typestart) {
                    continue;
                }
            } else if proto.datatype != vtype {
                continue;
            }
            if proto.meth_name != method_name {
                continue;
            }

            return Some(proto.ret_vals.len().try_into().unwrap());
        }
    }
    return None;
}

pub fn get_retvar_base_str(part: &LinePart) -> Option<String> {
    let method_name: String = match get_method_name(&part) {
        Some(m) => m,
        None => {
            errmsg(
                part.ln_no,
                &format!("Unable to get method name from method call."),
            );
            return None;
        }
    };

    let vname: String = match get_variable_name(&part) {
        Some(v) => v,
        None => {
            errmsg(
                part.ln_no,
                &format!("Unable to get variable name from method call."),
            );
            return None;
        }
    };

    let vtype: String = match outputs::get_vartype(&vname) {
        Some(t) => t,
        None => {
            errmsg(
                part.ln_no,
                &format!("Unable to get variable type from method call."),
            );
            return None;
        }
    };

    unsafe {
        for proto in PROTOTYPES.iter() {
            if proto.datatype.starts_with("^") {
                let typestart: String = proto.datatype[1..].to_string();

                if !vtype.starts_with(&typestart) {
                    continue;
                }
            } else if proto.datatype != vtype {
                continue;
            }
            if proto.meth_name != method_name {
                continue;
            }

            return Some(proto.ret_base.clone());
        }
    }
    return None;
}

pub fn get_method_args(part: &LinePart) -> Option<Vec<String>> {
    let mut next: LinePart;
    let mut nextarg: String = "".to_string();
    let mut rd_mode: String = "methcall".to_string();
    let mut methargs: Vec<String> = vec![];

    for c in part.next.chars() {
        match &rd_mode[..] {
            "methcall" => {
                if c == '(' {
                    rd_mode = "expect_arg".to_string();
                    continue;
                }
            }
            "expect_arg" => {
                if c == ')' {
                    rd_mode = "done".to_string();
                    break;
                } else if c == ' ' {
                    continue;
                } else if c == '\t' {
                    continue;
                } else {
                    rd_mode = "in_arg".to_string();
                    nextarg.push(c);
                }
            }
            "in_arg" => {
                if c == ')' {
                    rd_mode = "done".to_string();
                    break;
                } else if c == ',' {
                    rd_mode = "expect_arg".to_string();
                    methargs.push(nextarg);
                    nextarg = "".to_string();
                    continue;
                } else {
                    nextarg.push(c);
                }
            }
            _ => {}
        }
    }

    next = part.get_next();

    while rd_mode != "done" {
        for c in next.next.chars() {
            match &rd_mode[..] {
                "expect_arg" => {
                    if c == ')' {
                        rd_mode = "done".to_string();
                        break;
                    } else if c == ' ' {
                        continue;
                    } else if c == '\t' {
                        continue;
                    } else {
                        rd_mode = "in_arg".to_string();
                        nextarg.push(c);
                    }
                }
                "in_arg" => {
                    if c == ')' {
                        rd_mode = "done".to_string();
                        break;
                    } else if c == ',' {
                        rd_mode = "expect_arg".to_string();
                        methargs.push(nextarg);
                        nextarg = "".to_string();
                        continue;
                    } else {
                        nextarg.push(c);
                    }
                }
                _ => {}
            }
        }
        next = next.get_next();
    }

    if nextarg.len() > 0 {
        methargs.push(nextarg);
    }
    if methargs.len() > 0 {
        return Some(methargs);
    }

    return None;
}

// pub fn get_fn_arg_type_by_pos(
//     part: &LinePart,
//     arg_pos: usize
// ) -> Option<String> {
//     let method_name: String = match get_method_name(&part) {
//         Some(m) => m,
//         None => {
//             errmsg(part.ln_no, &format!(
//                 "Unable to get method name from method call."));
//             return None;
//         }
//     };

//     let vname: String = match get_variable_name(&part) {
//         Some(v) => v,
//         None => {
//             errmsg(part.ln_no, &format!(
//                 "Unable to get variable name from method call."));
//             return None;
//         }
//     };

//     let vtype: String = match outputs::get_vartype(&vname) {
//         Some(t) => t,
//         None => {
//             errmsg(part.ln_no, &format!(
//                 "Unable to get variable type from method call."));
//             return None;
//         }
//     };

//     unsafe {
//         for proto in PROTOTYPES.iter() {
//             if proto.datatype.starts_with("^") {
//                 let typestart: String = proto.datatype[1..].to_string();

//                 if !vtype.starts_with(&typestart) {
//                     continue;
//                 }
//             } else if proto.datatype != vtype {
//                 continue;
//             }
//             if proto.meth_name != method_name {
//                 continue;
//             }

//             return Some(proto.arg_types[arg_pos].clone());
//         }
//     }
//     return None;
// }

pub fn get_ret_type_by_pos(part: &LinePart, arg_pos: usize) -> Option<String> {
    let method_name: String = match get_method_name(&part) {
        Some(m) => m,
        None => {
            errmsg(
                part.ln_no,
                &format!("Unable to get method name from method call."),
            );
            return None;
        }
    };

    let vname: String = match get_variable_name(&part) {
        Some(v) => v,
        None => {
            errmsg(
                part.ln_no,
                &format!("Unable to get variable name from method call."),
            );
            return None;
        }
    };

    let vtype: String = match outputs::get_vartype(&vname) {
        Some(t) => t,
        None => {
            errmsg(
                part.ln_no,
                &format!("Unable to get variable type from method call."),
            );
            return None;
        }
    };

    unsafe {
        for proto in PROTOTYPES.iter() {
            if proto.datatype.starts_with("^") {
                let typestart: String = proto.datatype[1..].to_string();

                if !vtype.starts_with(&typestart) {
                    continue;
                }
            } else if proto.datatype != vtype {
                continue;
            }
            if proto.meth_name != method_name {
                continue;
            }

            return Some(proto.ret_vals[arg_pos].ArgType.clone());
        }
    }
    return None;
}

// pub fn get_fn_arg_type_by_name(
//     datatype: &str,
//     method_name: &str,
//     arg_name: &str
// ) -> Option<String> {

//     unsafe {
//         for proto in PROTOTYPES.iter() {
//             if proto.datatype != datatype {
//                 continue;
//             }
//             if proto.meth_name != method_name {
//                 continue;
//             }

//             let mut arg_ind: usize = 0;
//             for this_arg in proto.arg_names.iter() {
//                 if this_arg == arg_name {
//                     return Some(proto.arg_names[arg_ind].clone());
//                 }

//                 arg_ind += 1;
//             }
//         }
//     }
//     return None;
// }

// pub fn get_fn_arg_varname_by_pos(
//     datatype: &str,
//     method_name: &str,
//     arg_pos: usize
// ) -> Option<String> {

//     unsafe {
//         for proto in PROTOTYPES.iter() {
//             if proto.datatype != datatype {
//                 continue;
//             }
//             if proto.meth_name != method_name {
//                 continue;
//             }

//             return Some(proto.arg_names[arg_pos].clone());
//         }
//     }
//     return None;
// }

fn perform_checks(part: &LinePart, line: &str) -> bool {
    let vname: String = match get_variable_name(&part) {
        Some(v) => v,
        None => {
            errmsg(
                part.ln_no,
                &format!("Unable to get variable name from method call."),
            );
            return true;
        }
    };

    let meth_name: String = match get_method_name(part) {
        Some(name) => name,
        None => {
            errmsg(
                part.ln_no,
                &format!("Unable to determine method name for method call."),
            );
            return true;
        }
    };

    //------------------------------------------------------------------------//
    // Check if a mutable variable is required and subsequently provided.     //
    //------------------------------------------------------------------------//
    let var_is_mut: bool = match outputs::get_var_is_mut(&vname) {
        Some(ismut) => ismut,
        None => {
            errmsg(
                part.ln_no,
                &format!("Unable to determine if variable is mut for method call."),
            );
            return true;
        }
    };
    let mut_req: bool = match get_method_mut_required(part) {
        Some(req) => req,
        None => {
            errmsg(
                part.ln_no,
                &format!("Unable to determine if mut required for method call."),
            );
            return true;
        }
    };
    if mut_req {
        if var_is_mut {
            outputs::push_var_bind_event(&vname, part.ln_no, "def");
        } else {
            errmsg(
                part.ln_no,
                &format!(
                    "Method `{}` requires a mutable variable, but `{}` is not mutable.",
                    meth_name, vname
                ),
            );
            return true;
        }
    }

    //------------------------------------------------------------------------//
    // Check if this function is one that can fail and the line terminator.   //
    //------------------------------------------------------------------------//
    let active_fn: String = outputs::get_active_fn();

    let meth_may_fail = match get_method_may_fail(part) {
        Some(may_fail) => may_fail,
        None => {
            errmsg(
                part.ln_no,
                &format!(
                    "Unable to determine `may-fail` status of method `{}`.",
                    meth_name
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
    if meth_may_fail {
        if !ln_term.starts_with("?") {
            errmsg(
                part.ln_no,
                &format!("This statement may-fail; must use a `?-type` terminator."),
            );
            return true;
        }
        match &ln_term[..] {
            "?" => {}
            "?^" => {
                if active_fn == "main" {
                    errmsg(
                        part.ln_no,
                        &format!("Throw-error terminator `?^` not allowed within main function."),
                    );
                    return true;
                }
            }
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

    return false;
}

pub fn process(part: &LinePart, line: &str, suppress_echo: bool) -> bool {
    // Make sure variable-type returns are unset before processing methods.
    clear_star_types();

    let vname: String = match get_variable_name(&part) {
        Some(v) => v,
        None => {
            errmsg(
                part.ln_no,
                &format!("Unable to get variable name from method call."),
            );
            return true;
        }
    };

    let vtype: String = match outputs::get_vartype(&vname) {
        Some(t) => t,
        None => {
            errmsg(
                part.ln_no,
                &format!("Unable to get variable type from method call."),
            );
            return true;
        }
    };

    if perform_checks(part, line) {
        return true;
    }

    //------------------------------------------------------------------------//
    // Pass off method processing to the appropriate source module.           //
    //------------------------------------------------------------------------//
    if vtype.starts_with("str,") || vtype == "str" || vtype == "slice,str" {
        if process_methods_string::now(part.clone(), &line) {
            return true;
        }
    } else if vtype.starts_with("array,") || vtype.starts_with("[]") || vtype.starts_with("slice,")
    {
        if process_methods_array::now(part.clone(), &line, suppress_echo) {
            return true;
        }
    } else {
        match &vtype[..] {
            "file" => {
                if process_methods_file::now(part.clone(), &line) {
                    return true;
                }
            }
            _ => {
                errmsg(
                    part.ln_no,
                    &format!("Method calls not supported for type `{}`.", vtype),
                );
                return true;
            }
        }
    }
    return false;
}
