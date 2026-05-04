#![allow(static_mut_refs)]

use crate::vhl::outputs;

use crate::vhl::errmsg::errmsg;
use crate::vhl::errmsg::errmsg_nofile;
use crate::vhl::line_part::LinePart;

use crate::vhl::process_methods_array;
use crate::vhl::process_methods_file;


struct MethodProto {
    datatype:   String,
    meth_name:  String,
    ret_base:   String,
    req_args:   u8,
    arg_names:  Vec<String>,
    arg_types:  Vec<String>,
    arg_is_opt: Vec<bool>,
    ret_types:  Vec<String>,
    ret_args:   u8,
    may_fail:   bool,
}

fn new_method_proto(
    datatype:   &str, 
    meth_name:  &str, 
    ret_base:   &str,
    arg_names:  Vec<String>,
    arg_types:  Vec<String>,
    arg_is_opt: Vec<bool>,
    ret_types:  Vec<String>,
    may_fail:   bool,
) -> MethodProto {

    let mut n_req_args: u8 = 0;
    for is_opt in &arg_is_opt {
        if !is_opt {
            n_req_args += 1;
        }
    }

    let n_ret_args: u8 = ret_types.len().try_into().unwrap();

    return MethodProto{
        datatype   : datatype.to_string(),
        meth_name  : meth_name.to_string(),
        ret_base   : ret_base.to_string(),
        req_args   : n_req_args,
        arg_names  : arg_names.clone(),
        arg_types  : arg_types.clone(),
        arg_is_opt : arg_is_opt.clone(),
        ret_types  : ret_types.clone(),
        ret_args   : n_ret_args,
        may_fail   : may_fail,
    }
}

static mut PROTOTYPES: Vec<MethodProto> = Vec::new();
static mut METHOD_STAR_TYPES: Vec<String> = Vec::new();

fn clear_star_types() {
    unsafe {
        METHOD_STAR_TYPES = vec!();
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
    datatype:   &str, 
    meth_name:  &str, 
    ret_base:   &str,
    arg_names:  Vec<String>,
    arg_types:  Vec<String>,
    arg_is_opt: Vec<bool>,
    ret_types:  Vec<String>,
    may_fail:   bool,
) -> bool {

    if arg_names.len() != arg_types.len() {
        errmsg_nofile(&format!(
            "declare_prototype: Mismatch between # of arg names and types for `{}.{}`.",
            datatype, meth_name));
        return true;
    } else if arg_names.len() != arg_is_opt.len() {
        errmsg_nofile(&format!(
            "declare_prototype: Mismatch between # of arg names and optional for `{}.{}`.",
            datatype, meth_name));
        return true;
    }

    unsafe {
        PROTOTYPES.push(new_method_proto(
            datatype, 
            meth_name,
            ret_base,
            arg_names,
            arg_types,
            arg_is_opt,
            ret_types,
            may_fail));
    }
    return false;
}

pub fn get_variable_name(part: &LinePart) -> Option<String> {
    let varname: String;
    if part.next.contains(".") {
        let dot_ind:   usize = part.next.find('.').unwrap();
        varname = part.next[..dot_ind].to_string();

        return Some(varname);
    }
    return None;
}

pub fn get_method_name(part: &LinePart) -> Option<String> {
    let method_name: String;
    if part.next.contains(".") {
        let dot_ind:   usize = part.next.find('.').unwrap();
        let paren_ind: usize = part.next.find('(').unwrap();
        method_name = part.next[dot_ind+1..paren_ind].to_string();

        return Some(method_name);
    }
    return None;
}

pub fn get_method_may_fail(part: &LinePart) -> Option<bool> {
    let method_name: String = match get_method_name(&part) {
        Some(m) => m,
        None => {
            errmsg(part.ln_no, &format!(
                "Unable to get method name from method call."));
            return None;
        }
    };

    let vname: String = match get_variable_name(&part) {
        Some(v) => v,
        None => {
            errmsg(part.ln_no, &format!(
                "Unable to get variable name from method call."));
            return None;
        }
    };

    let vtype: String = match outputs::get_vartype(&vname) {
        Some(t) => t,
        None => {
            errmsg(part.ln_no, &format!(
                "Unable to get variable type from method call."));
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
            errmsg(part.ln_no, &format!(
                "Unable to get method name from method call."));
            return None;
        }
    };

    let vname: String = match get_variable_name(&part) {
        Some(v) => v,
        None => {
            errmsg(part.ln_no, &format!(
                "Unable to get variable name from method call."));
            return None;
        }
    };

    let vtype: String = match outputs::get_vartype(&vname) {
        Some(t) => t,
        None => {
            errmsg(part.ln_no, &format!(
                "Unable to get variable type from method call."));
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

            return Some(proto.ret_args);
        }
    }
    return None;
}

pub fn get_retvar_base_str(part: &LinePart) -> Option<String> {
    let method_name: String = match get_method_name(&part) {
        Some(m) => m,
        None => {
            errmsg(part.ln_no, &format!(
                "Unable to get method name from method call."));
            return None;
        }
    };

    let vname: String = match get_variable_name(&part) {
        Some(v) => v,
        None => {
            errmsg(part.ln_no, &format!(
                "Unable to get variable name from method call."));
            return None;
        }
    };

    let vtype: String = match outputs::get_vartype(&vname) {
        Some(t) => t,
        None => {
            errmsg(part.ln_no, &format!(
                "Unable to get variable type from method call."));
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

pub fn get_method_args(part: &LinePart) ->Option<Vec<String>> {
    let mut next: LinePart;
    let mut nextarg:  String = "".to_string();
    let mut rd_mode:  String = "methcall".to_string();
    let mut methargs: Vec<String> = vec!();

    for c in part.next.chars() {
        match &rd_mode[..] {
            "methcall" => {
                if c == '(' {
                    rd_mode = "expect_arg".to_string();
                    continue;
                }
            },
            "expect_arg" => {
                if c == ')' {
                    rd_mode = "done".to_string();
                    break;
                } else if c == ' ' {
                    continue
                } else if c == '\t' {
                    continue
                } else {
                    rd_mode = "in_arg".to_string();
                    nextarg.push(c);
                }
            },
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
            _ => {},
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
                        continue
                    } else if c == '\t' {
                        continue
                    } else {
                        rd_mode = "in_arg".to_string();
                        nextarg.push(c);
                    }
                },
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
                _ => {},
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

    return None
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

pub fn get_ret_type_by_pos(
    part: &LinePart,
    arg_pos: usize
) -> Option<String> {
    let method_name: String = match get_method_name(&part) {
        Some(m) => m,
        None => {
            errmsg(part.ln_no, &format!(
                "Unable to get method name from method call."));
            return None;
        }
    };

    let vname: String = match get_variable_name(&part) {
        Some(v) => v,
        None => {
            errmsg(part.ln_no, &format!(
                "Unable to get variable name from method call."));
            return None;
        }
    };

    let vtype: String = match outputs::get_vartype(&vname) {
        Some(t) => t,
        None => {
            errmsg(part.ln_no, &format!(
                "Unable to get variable type from method call."));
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

            return Some(proto.ret_types[arg_pos].clone());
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

pub fn process(
    part: &LinePart,
    line: &str
) -> bool {
    // Make sure variable-type returns are unset before processing methods.
    clear_star_types();

    let vname: String = match get_variable_name(&part) {
        Some(v) => v,
        None => {
            errmsg(part.ln_no, &format!(
                "Unable to get variable name from method call."));
            return true;
        }
    };

    let vtype: String = match outputs::get_vartype(&vname) {
        Some(t) => t,
        None => {
            errmsg(part.ln_no, &format!(
                "Unable to get variable type from method call."));
            return true;
        }
    };

    if vtype.starts_with("array,") {
        if process_methods_array::now(part.clone(), &line) {
            return true;
        }
    } else {
        match &vtype[..] {
            "file" => {
                if process_methods_file::now(part.clone(), &line) {
                    return true;
                }
            },
            _ => {
                errmsg(part.ln_no, &format!(
                    "Method calls not supported for type `{}`.",
                    vtype));
                return true;
            }
        }
    }
    return false;
}
