#![allow(static_mut_refs)]

use crate::vhl::outputs;

use crate::vhl::errmsg::errmsg;
use crate::vhl::errmsg::VError;
use crate::vhl::line_part;
use crate::vhl::line_part::LinePart;

use crate::vhl::process_eval_eq_rpn::get_lhs_vars;
use crate::vhl::process_methods_array;
use crate::vhl::process_methods_file;
use crate::vhl::process_methods_string;

#[derive(Clone)]
pub struct ProtoArg {
    _ArgName: String,
    ArgType: String,
    _ArgIsMut: bool,
    ArgIsOpt: bool,
    ArgIsDirect: bool,
}

pub fn new_proto_arg(
    aname: &str,
    atype: &str,
    is_mut: bool,
    is_opt: bool,
    is_direct: bool,
) -> ProtoArg {
    return ProtoArg {
        _ArgName: aname.to_string(),
        ArgType: atype.to_string(),
        _ArgIsMut: is_mut,
        ArgIsOpt: is_opt,
        ArgIsDirect: is_direct,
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

pub fn get_variable_name(part: &LinePart, no_err: bool) -> Result<String, VError> {
    let varname: String;
    if part.next.contains(".") {
        let dot_ind: usize = part.next.find('.').unwrap();
        varname = part.next[..dot_ind].to_string();

        return Ok(varname);
    }
    if !no_err {
        _ = errmsg(
            part.ln_no,
            &format!("Unable to get variable name from method call."),
        );
    }
    return Err(VError::Handled);
}

pub fn get_method_name(part: &LinePart, no_err: bool) -> Result<String, VError> {
    let method_name: String;
    if part.next.contains(".") {
        let dot_ind: usize = part.next.find('.').unwrap();

        let paren_ind: usize = match part.next.find('(') {
            Some(ind) => ind,
            None => {
                if !no_err {
                    _ = errmsg(
                        part.ln_no,
                        &format!("Unable to get method name from method call."),
                    );
                }
                return Err(VError::Handled);
            }
        };
        method_name = part.next[dot_ind + 1..paren_ind].to_string();

        return Ok(method_name);
    }
    if !no_err {
        _ = errmsg(
            part.ln_no,
            &format!("Unable to get method name from method call."),
        );
    }
    return Err(VError::Handled);
}

pub fn get_method_may_fail(part: &LinePart) -> Result<bool, VError> {
    let method_name = get_method_name(&part, false)?;
    let vname = get_variable_name(&part, false)?;

    let vtype: String = match outputs::get_vartype(&vname) {
        Some(t) => t,
        None => {
            _ = errmsg(
                part.ln_no,
                &format!("Unable to get variable type from method call."),
            );
            return Err(VError::Handled);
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

            return Ok(proto.may_fail);
        }
    }
    _ = errmsg(
        part.ln_no,
        &format!("Unable to determine if method `{}` can fail.", part.next),
    );
    return Err(VError::Handled);
}

pub fn get_method_mut_required(part: &LinePart) -> Result<bool, VError> {
    let method_name = get_method_name(&part, false)?;
    let vname = get_variable_name(&part, false)?;

    let vtype: String = match outputs::get_vartype(&vname) {
        Some(t) => t,
        None => {
            _ = errmsg(
                part.ln_no,
                &format!("Unable to get variable type from method call."),
            );
            return Err(VError::Handled);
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

            return Ok(proto.mut_req);
        }
    }
    _ = errmsg(
        part.ln_no,
        &format!(
            "Unable to determine if method `{}` requires mut.",
            part.next
        ),
    );
    return Err(VError::Handled);
}

pub fn linepart_is_method(part: &LinePart, no_err: bool) -> bool {
    if get_variable_name(part, no_err).is_err() {
        return false;
    }
    if get_method_name(part, no_err).is_err() {
        return false;
    }
    if !part.next.contains('(') {
        return false;
    }
    return true;
}

pub fn get_required_rets_count(part: &LinePart) -> Result<u8, VError> {
    let method_name = get_method_name(&part, false)?;
    let vname = get_variable_name(&part, false)?;

    let vtype: String = match outputs::get_vartype(&vname) {
        Some(t) => t,
        None => {
            _ = errmsg(
                part.ln_no,
                &format!("Unable to get variable type from method call."),
            );
            return Err(VError::Handled);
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

            return Ok(proto.ret_vals.len().try_into().unwrap());
        }
    }
    _ = errmsg(
        part.ln_no,
        &format!("Unable to get return variable count from method call."),
    );
    return Err(VError::Handled);
}

pub fn get_retvar_base_str(part: &LinePart) -> Result<String, VError> {
    let method_name = get_method_name(&part, false)?;
    let vname = get_variable_name(&part, false)?;

    let vtype: String = match outputs::get_vartype(&vname) {
        Some(t) => t,
        None => {
            _ = errmsg(
                part.ln_no,
                &format!("Unable to get variable type from method call."),
            );
            return Err(VError::Handled);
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

            return Ok(proto.ret_base.clone());
        }
    }
    _ = errmsg(
        part.ln_no,
        &format!("Unable to get return variable from method call."),
    );
    return Err(VError::Handled);
}

pub fn get_method_args(part: &LinePart) -> Result<Vec<String>, VError> {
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

    next = part.get_next()?;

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
        next = next.get_next()?;
    }

    if nextarg.len() > 0 {
        methargs.push(nextarg);
    }
    if methargs.len() > 0 {
        return Ok(methargs);
    }

    _ = errmsg(
        part.ln_no,
        &format!("Unable to retrieve arguments for method."),
    );
    return Err(VError::Handled);
}

pub fn get_ret_is_direct_by_pos(part: &LinePart, arg_pos: usize) -> Result<bool, VError> {
    let method_name = get_method_name(&part, false)?;
    let vname = get_variable_name(&part, false)?;

    let vtype: String = match outputs::get_vartype(&vname) {
        Some(t) => t,
        None => {
            _ = errmsg(
                part.ln_no,
                &format!("Unable to get variable type from method call."),
            );
            return Err(VError::Handled);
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

            return Ok(proto.ret_vals[arg_pos].ArgIsDirect);
        }
    }
    _ = errmsg(
        part.ln_no,
        &format!(
            "Unable to determine `is_direct` status for position {}.",
            arg_pos
        ),
    );
    return Err(VError::Handled);
}

pub fn get_ret_type_by_pos(part: &LinePart, arg_pos: usize) -> Result<String, VError> {
    let method_name = get_method_name(&part, false)?;
    let vname = get_variable_name(&part, false)?;

    let vtype: String = match outputs::get_vartype(&vname) {
        Some(t) => t,
        None => {
            _ = errmsg(
                part.ln_no,
                &format!("Unable to get variable type from method call."),
            );
            return Err(VError::Handled);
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

            return Ok(proto.ret_vals[arg_pos].ArgType.clone());
        }
    }
    _ = errmsg(
        part.ln_no,
        &format!("Unable to determine return type for position {}.", arg_pos),
    );
    return Err(VError::Handled);
}

fn perform_checks(part: &LinePart, line: &str) -> Result<(), VError> {
    let vname = get_variable_name(&part, false)?;
    let meth_name = get_method_name(part, false)?;

    //------------------------------------------------------------------------//
    // Check if a mutable variable is required and subsequently provided.     //
    //------------------------------------------------------------------------//
    let var_is_mut: bool = match outputs::get_var_is_mut(&vname) {
        Some(ismut) => ismut,
        None => {
            return errmsg(
                part.ln_no,
                &format!("Unable to determine if variable is mut for method call."),
            );
        }
    };
    let mut_req = get_method_mut_required(part)?;
    if mut_req {
        if var_is_mut {
            outputs::push_var_bind_event(&vname, part.ln_no, "def");
        } else {
            return errmsg(
                part.ln_no,
                &format!(
                    "Method `{}` requires a mutable variable, but `{}` is not mutable.",
                    meth_name, vname
                ),
            );
        }
    }

    //------------------------------------------------------------------------//
    // Check if this function is one that can fail and the line terminator.   //
    //------------------------------------------------------------------------//
    let active_fn: String = outputs::get_active_fn();

    let meth_may_fail = get_method_may_fail(part)?;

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
    if meth_may_fail {
        if !ln_term.starts_with("?") {
            return errmsg(
                part.ln_no,
                &format!("This statement may-fail; must use a `?-type` terminator."),
            );
        }
        match &ln_term[..] {
            "?" => {}
            "?^" => {
                if active_fn == "main" {
                    return errmsg(
                        part.ln_no,
                        &format!("Throw-error terminator `?^` not allowed within main function."),
                    );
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

    return Ok(());
}

pub fn process(part: &LinePart, line: &str, suppress_echo: bool) -> Result<(), VError> {
    // Make sure variable-type returns are unset before processing methods.
    clear_star_types();

    let vname = get_variable_name(&part, false)?;

    let vtype: String = match outputs::get_vartype(&vname) {
        Some(t) => t,
        None => {
            return errmsg(
                part.ln_no,
                &format!("Unable to get variable type from method call."),
            );
        }
    };

    perform_checks(part, line)?;

    let lhs_vars = get_lhs_vars(line, part.ln_no, true);

    //------------------------------------------------------------------------//
    // Pass off method processing to the appropriate source module.           //
    //------------------------------------------------------------------------//
    if vtype.starts_with("str,") || vtype == "str" || vtype == "slice,str" {
        process_methods_string::now(part.clone(), &line, lhs_vars)?;
    } else if vtype.starts_with("array,") || vtype.starts_with("[]") || vtype.starts_with("slice,")
    {
        process_methods_array::now(part.clone(), &line, lhs_vars, suppress_echo)?;
    } else {
        match &vtype[..] {
            "file" => {
                process_methods_file::now(part.clone(), &line, lhs_vars)?;
            }
            _ => {
                return errmsg(
                    part.ln_no,
                    &format!("Method calls not supported for type `{}`.", vtype),
                );
            }
        }
    }
    return Ok(());
}
