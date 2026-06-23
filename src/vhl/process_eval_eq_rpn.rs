use crate::vhl::array;
use crate::vhl::fn_args;
use crate::vhl::methods;
use crate::vhl::outputs;
use crate::vhl::process_fn_call;

use crate::vhl::binding::BindingState;
use crate::vhl::errmsg::errmsg;
use crate::vhl::line_part;
use crate::vhl::line_part::LinePart;


fn eval_part_is_op(part: &str) -> bool {
    match part {
        "+"  => { return true },
        "-"  => { return true },
        "|"  => { return true },
        "&"  => { return true },
        "<<" => { return true },
        ">>" => { return true },
        _ => { return false }
    }
}

fn eval_part_is_fn_call(part: &LinePart) -> bool {
    if process_fn_call::is_simple_fn_call(part) {
        return true;
    } else if process_fn_call::is_fn_call_with_args(part) {
        return true;
    } else {
        return false;
    }
}

fn eval_part_is_method(part: &LinePart) -> bool {
    if part.is_method() {
        return true;
    } else {
        return false;
    }
}

pub fn is_direct_deref(epart: &str) -> bool {
    return epart.contains("@:");
}

pub fn check_evalpart(ln_no: u64, epart: &str) -> bool {
    let varname: String; 

    if array::arg_is_array(epart) {
        varname = match array::get_array_name(ln_no, epart) {
            Some(vname) => vname,
            None => {
                errmsg(ln_no, &format!(
                    "Unable to isolate array name from `{}`.", 
                    epart));
                return true;
            }
        }
    } else if epart.contains("@:") {
        return false;
    } else {
        if epart.starts_with("@") {
            varname = epart[1..].to_string();
        } else {
            varname = epart.to_string();
        }
    }

    outputs::push_var_bind_event(
        &varname, 
        ln_no,
        "use",
    );

    match outputs::get_var_state(&varname) {
        Some(var_state) => {
            if var_state.maybe_def {
                errmsg(ln_no, &format!(
                    "Cannot use value of possibly undefined variable `{}`.", 
                    varname));
                return true;
            } else if !var_state.defined {
                errmsg(ln_no, &format!(
                    "Cannot use value of undefined variable `{}`.", varname));
                return true;
            }
            // else; everything is okay; mark as used...
            outputs::push_var_bind_event(
                &varname, 
                ln_no,
                "use",
            );
        },
        None => {},
    }

    return false;
}

pub fn get_evalpart_basetype(ln_no: u64, epart: &str) -> Option<String> {
    if array::arg_is_array(epart) {
        match array::get_arraytype_basetype(ln_no, epart) {
            Some(btype) => {
                return Some(btype);
            },
            None => {
                return None;
            },
        }
    } else if epart.contains("@:") {
        match epart.find("@:") {
            Some(stop_ind) => {
                return Some(epart[..stop_ind].to_string());
            },
            None => {
                return None;
            }
        }
    } else {
        match outputs::get_vartype(epart) {
            Some(vtype) => {
                return Some(vtype);
            },
            None => {
                return None;
            },
        }
    }
}

fn eval_is_increment(part: LinePart) -> bool {
    // Look for `1 +;` on the RHS of a `x =`
    let     varname:          String;
    let mut eval_parts:       Vec<String>  = Vec::new();
    let mut next:             LinePart;

    varname = part.next.clone();

    next = part.get_next();

    loop {
        next = next.get_next();
        if next.next == "" {
            break;
        }
        let trimmed: String;
        if next.next.ends_with(";") {
            let stop_len = next.next.len() -1;
            trimmed = next.next[..stop_len].to_string();
        } else {
            trimmed = next.next.clone();
        }

        eval_parts.push(trimmed.clone());
    }

    if eval_parts.len() == 3 {
        if eval_parts[0] != varname {
            return false;
        }
        if eval_parts[1] != "1"{
            return false;
        }
        if eval_parts[2] != "+"{
            return false;
        }
        return true;
    }
    return false;
}

fn eval_is_decrement(part: LinePart) -> bool {
    // Look for `1 -;` on the RHS of a `x =`
    let     varname:    String;
    let mut eval_parts: Vec<String>  = Vec::new();
    let mut next:       LinePart;

    varname = part.next.clone();

    next = part.get_next();

    loop {
        next = next.get_next();
        if next.next == "" {
            break;
        }
        let trimmed: String;
        if next.next.ends_with(";") {
            let stop_len = next.next.len() -1;
            trimmed = next.next[..stop_len].to_string();
        } else {
            trimmed = next.next.clone();
        }

        eval_parts.push(trimmed.clone());
    }

    if eval_parts.len() == 3 {
        if eval_parts[0] != varname {
            return false;
        }
        if eval_parts[1] != "1"{
            return false;
        }
        if eval_parts[2] != "-"{
            return false;
        }
        return true;
    }
    return false;
}


fn get_lhs_vars(line: &str, ln_no: u64) -> Option<Vec<String>> {
    let mut lhs_vars: Vec<String> = Vec::new();

    let mut var_ind:  u8     = 0;
    let mut multi:    bool   = false;
    let mut first:    bool   = true;
    let mut next_var: String = "".to_string();
    let mut capture:  String = "var".to_string();

    let trimmed = line.trim();

    for c in trimmed.chars() {
        if first {
            if c == ' ' || c == '\t' {
                continue;
            }
            // else
            first = false;
        }

        if capture == "var" {
            if c == ' ' || c == '\t' {
                if next_var == "" {
                    // leading whitespace
                    continue;
                } else if multi {
                    errmsg(ln_no, &format!(
                        "EVAL: Multi-return values must be separated by a `,` between each value."));
                    return None;
                } else {
                    lhs_vars.push(next_var.clone());
                    capture = "equals".to_string();
                    first   = true;
                    continue;
                }
            } else if c == '(' {
                if next_var == "" && var_ind == 0 {
                    multi = true;
                    continue
                } else {
                    errmsg(ln_no, &format!(
                        "EVAL: For multi-return values; the `(` must occur first."));
                    return None;
                }
            } else if c == ',' {
                if !multi {
                    errmsg(ln_no, &format!(
                        "EVAL: Unexpected comma; multi-return vars start with a `(`."));
                    return None;
                } else if next_var == "" {
                    errmsg(ln_no, &format!(
                        "EVAL: Empty/blank return var provided."));
                    return None;
                } else {
                    // this should be a fine return value
                    lhs_vars.push(next_var.clone());
                    var_ind += 1;
                    next_var = "".to_string();
                    first         = true;
                }
            } else if c == ')' {
                if !multi {
                    errmsg(ln_no, &format!(
                        "EVAL: Unexpected `)`; only used for multi-return vars."));
                    return None;
                } else if next_var == "" {
                    errmsg(ln_no, &format!(
                        "EVAL: Empty/blank argument type provided."));
                    return None;
                } else {
                    // the final type of a multi-return evaluation
                    lhs_vars.push(next_var.clone());
                    capture = "equals".to_string();
                    first   = true;
                    continue;
                }
            } else {
                next_var.push(c);
            }
        } else if capture == "equals" {
            if c != '=' {
                errmsg(ln_no, &format!(
                    "EVAL: Expected `=`; got `{}`.", c));
                return None;
            }
            break;
        }
    }

    return Some(lhs_vars);
}

fn as_fn_call_return(part: &LinePart, line: &str) -> bool {
    let mut next: LinePart;
    let     ln_no: u64 = part.ln_no;

    let lhs_vars = match get_lhs_vars(line, part.ln_no) {
        Some(vars) => { vars },
        None => { return true }
    };
    let req_rets = lhs_vars.len();

    next = part.get_next();
    loop {
        let mut is_lhs_var: bool = false;
        for lhsvar in &lhs_vars {
            let next_str = &next.next;
            if next_str.find(lhsvar).is_some() {
                is_lhs_var = true;
                break;
            }
        }
        if is_lhs_var {
            next = next.get_next();
            continue;
        }

        match &next.next[..] {
            "=" => {},
            _   => {
                errmsg(part.ln_no, &format!(
                    "Eval RPN with fn returns only supports `=`, not `{}`.",
                    next.next));
                return true;
            }
        }
        break;
    }

    let trimmed: String = line.trim().to_string();
    outputs::lines_main_push(&format!("    # {}", trimmed));

    next = next.get_next();
    if process_fn_call::is_simple_fn_call(&next) {
        if process_fn_call::as_simple_fn_call(&next, line, false) {
            return true;
        }
    } else if process_fn_call::is_fn_call_with_args(&next) {
        if process_fn_call::as_fn_call_with_args(line, part.ln_no, true, false) {
           return true;
        }
    } else {
        errmsg(part.ln_no, &format!(
            "EVAL: Unsupported type of function call."));
        return true;
    }

    let mut fn_name: String = next.next.to_string();
    match fn_name.find("(") {
        Some(index) => {
            let stop = index;
            fn_name = (fn_name[..stop]).to_string();
        },
        None => {
            println!("Skipping!!!");
            return true;
        }
    }

    // Make sure that there are enough return values on the LHS
    match outputs::get_required_fn_rets_count(&fn_name) {
        Some(provided_rets_count) => {
            if req_rets != provided_rets_count.into() {
                errmsg(part.ln_no, &format!(
                    "EVAL: Expecting {} return value(s); function `{}` returns {}.",
                    req_rets, fn_name, provided_rets_count));
                return true;
            }
        },
        None => {
            errmsg(part.ln_no, &format!(
                "EVAL: Failed to determine return vars for Function `{}`.",
                fn_name));
            return true;
        }
    }

    let mut retvar_pos: usize = 0;
    while retvar_pos < req_rets.into() {

        // get the name type and size of the variable on the left hand side
        let lhsvar_name: String = lhs_vars[retvar_pos].clone();
        let lhsvar_type: String = outputs::get_vartype(&lhsvar_name).unwrap();

        let req_elem_sz: u8 = match &lhsvar_type[..] {
            "char" => { 1 },
            "u8"   => { 1 },
            "u16"  => { 2 },
            "u24"  => { 3 },
            "ptr"  => { 2 },
            _      => {
                errmsg(part.ln_no, &format!(
                    "EVAL: Unsupported vartype `{}` in LHS of return.",
                    lhsvar_type));
                return true;
            }
        };
        let var_is_mut: bool = outputs::get_var_is_mut(&lhsvar_name).unwrap();
        let var_state: BindingState = outputs::get_var_state(&lhsvar_name).unwrap();
        if var_state.defined && !var_is_mut {
            errmsg(part.ln_no, &format!(
                "Cannot reassign the value of immutable variable `{}`.",
                lhsvar_name));
            return true;
        }

        outputs::push_var_bind_event(&lhsvar_name, ln_no, "def");

        // get the types of the return values from the function
        let ret_type = outputs::get_fn_ret_type_by_pos(
            &fn_name, retvar_pos).unwrap();

        if ret_type == "u8" || ret_type == "u8:ptr" || ret_type == "char" {
            // if ret_type == "u8:ptr" {
            //     resolved_arg = epart.clone();
            // } else {
            //     match fn_args::get_u8_value_str(part.ln_no, &epart, true) {
            //         Some(u8val) => {
            //             resolved_arg = u8val.clone();
            //         },
            //         None => {
            //             println!("ERROR: ln:{} Failed to get u8 value of `{}`",
            //                 part.ln_no, epart);
            //             return true;
            //         }
            //     }
            // }

            if req_elem_sz == 1 {
                outputs::lines_main_push(
                    &format!("    equals__u8_u8 .{} .{}._ret_{}", 
                        lhsvar_name, fn_name, retvar_pos));
            } else if req_elem_sz == 2 {
                outputs::lines_main_push(
                    &format!("    equals__u16_u8 .{} .{}._ret_{}", 
                        lhsvar_name, fn_name, retvar_pos));
            } else if req_elem_sz == 3 {
                outputs::lines_main_push(
                    &format!("    equals__u24_u8 .{} .{}._ret_{}", 
                        lhsvar_name, fn_name, retvar_pos));
            } else {
                errmsg(part.ln_no, &format!(
                    "EVAL of element size `{}` not currently supported.",
                    req_elem_sz));
                return true;
            }
        } else if ret_type == "u16" || ret_type == "u16:ptr" {
            // if ret_type == "u16:ptr" {
            //     resolved_arg = epart.clone();
            // } else {
            //     match fn_args::get_u16_value_str(part.ln_no, &epart, true) {
            //         Some(u16val) => {
            //             resolved_arg = u16val.clone();
            //         },
            //         None => {
            //             println!("ERROR: ln:{} Failed to get u16 value of `{}`",
            //                 part.ln_no, epart);
            //             return true;
            //         }
            //     }
            // }

            if req_elem_sz == 2 {
                outputs::lines_main_push(
                    &format!("    equals__u16_u16 .{} .{}._ret_{}", 
                        lhsvar_name, fn_name, retvar_pos));
            } else if req_elem_sz == 3 {
                outputs::lines_main_push(
                    &format!("    equals__u24_u16 .{} .{}._ret_{}", 
                        lhsvar_name, fn_name, retvar_pos));
            } else {
                errmsg(part.ln_no, &format!(
                    "EVAL of element size `{}` not currently supported.",
                    req_elem_sz));
                return true;
            }
        } else if ret_type == "u24" || ret_type == "u24:ptr" {
            // if ret_type == "u24:ptr" {
            //     resolved_arg = epart.clone();
            // } else {
            //     match fn_args::get_u24_value_str(part.ln_no, &epart, true) {
            //         Some(u24val) => {
            //             resolved_arg = u24val.clone();
            //         },
            //         None => {
            //             println!("ERROR: ln:{} Failed to get u24 value of `{}`",
            //                 part.ln_no, epart);
            //             return true;
            //         }
            //     }
            // }

            if req_elem_sz == 3 {
                outputs::lines_main_push(
                    &format!("    equals__u24_u24 .{} .{}._ret_{}", 
                        lhsvar_name, fn_name, retvar_pos));
            } else {
                errmsg(part.ln_no, &format!(
                    "EVAL of element size `{}` not currently supported.",
                    req_elem_sz));
                return true;
            }
        } else {
            errmsg(part.ln_no, &format!(
                "Unhandled vartype `{}` for return value {}.",
                ret_type, retvar_pos));
            return true;
        }
        retvar_pos += 1;
    }

    outputs::lines_main_push("");

    return false;
}

fn as_method_return(part: &LinePart, line: &str) -> bool {
    let mut next:        LinePart;
    let     method_part: LinePart;
    let     ln_no:       u64 = part.ln_no;

    let lhs_vars = match get_lhs_vars(line, part.ln_no) {
        Some(vars) => { vars },
        None => { return true }
    };
    let req_rets = lhs_vars.len();

    next = part.get_next();
    loop {
        let mut is_lhs_var: bool = false;
        for lhsvar in &lhs_vars {
            let next_str = &next.next;
            if next_str.find(lhsvar).is_some() {
                is_lhs_var = true;
                break;
            }
        }
        if is_lhs_var {
            next = next.get_next();
            continue;
        }

        match &next.next[..] {
            "=" => {},
            _   => {
                errmsg(part.ln_no, &format!(
                    "Eval RPN with fn returns only supports `=`, not `{}`.",
                    next.next));
                return true;
            }
        }
        break;
    }

    let trimmed: String = line.trim().to_string();
    outputs::lines_main_push(&format!("    # {}", trimmed));

    method_part = next.get_next();
    let suppress_echo: bool = true;
    if methods::process(&method_part, line, suppress_echo) {
        return true;
    }

    let method_name: String = match methods::get_method_name(&method_part) {
        Some(m) => m,
        None => {
            errmsg(method_part.ln_no, &format!(
                "Unable to get method name from method call."));
            return true;
        }
    };
    let retval_base: String = match methods::get_retvar_base_str(&method_part) {
        Some(b) => b,
        None => {
            errmsg(method_part.ln_no, &format!(
                "Unable to get method retval_basename from method call."));
            return true;
        }
    };

    // Make sure that there are enough return values on the LHS
    match methods::get_required_rets_count(&method_part) {
        Some(provided_rets_count) => {
            if req_rets != provided_rets_count.into() {
                errmsg(method_part.ln_no, &format!(
                    "EVAL: Expecting {} return value(s); method `{}` returns {}.",
                    req_rets, method_name, provided_rets_count));
                return true;
            }
        },
        None => {
            errmsg(method_part.ln_no, &format!(
                "EVAL: Failed to determine return vars for Method `{}`.",
                method_name));
            return true;
        }
    }

    let mut retvar_pos: usize = 0;
    let mut startype_pos: usize = 0;
    while retvar_pos < req_rets.into() {

        // get the name type and size of the variable on the left hand side
        let lhsvar_name: String = lhs_vars[retvar_pos].clone();
        let lhsvar_type: String = outputs::get_vartype(&lhsvar_name).unwrap();

        let req_elem_sz: u8 = match &lhsvar_type[..] {
            "char" => { 1 },
            "u8"   => { 1 },
            "u16"  => { 2 },
            "u24"  => { 3 },
            "ptr"  => { 2 },
            _      => {
                errmsg(part.ln_no, &format!(
                    "EVAL: Unsupported vartype `{}` in LHS of return.",
                    lhsvar_type));
                return true;
            }
        };

        // get the types of the return values from the function
        let mut ret_type = methods::get_ret_type_by_pos(
            &method_part, retvar_pos).unwrap();

        let mut stype_suffix: String = "".to_string();
        if ret_type == "*" {
            match methods::get_star_type_by_pos(startype_pos) {
                Some(stype) => {
                    ret_type = stype.clone();
                    stype_suffix = format!("_{stype}");
                    startype_pos += 1;
                },
                None => {
                    errmsg(part.ln_no, &format!(
                        "EVAL: Not enough `*` types loaded into methods STAR_TYPES."));
                    return true;
                }
            }
        }

        let var_is_mut: bool = outputs::get_var_is_mut(&lhsvar_name).unwrap();
        let var_state: BindingState = outputs::get_var_state(&lhsvar_name).unwrap();
        if var_state.defined && !var_is_mut {
            errmsg(part.ln_no, &format!(
                "Cannot reassign the value of immutable variable `{}`.",
                lhsvar_name));
            return true;
        }

        outputs::push_var_bind_event(&lhsvar_name, ln_no, "def");

        // let resolved_arg: String;
        if ret_type == "u8" || ret_type == "u8:ptr" || ret_type == "char" {
            // if ret_type == "u8:ptr" {
            //     resolved_arg = epart.clone();
            // } else {
            //     match fn_args::get_u8_value_str(part.ln_no, &epart, true) {
            //         Some(u8val) => {
            //             resolved_arg = u8val.clone();
            //         },
            //         None => {
            //             println!("ERROR: ln:{} Failed to get u8 value of `{}`",
            //                 part.ln_no, epart);
            //             return true;
            //         }
            //     }
            // }

            if req_elem_sz == 1 {
                outputs::lines_main_push(
                    &format!("    equals__u8_u8 .{} .{}__ret_{}{}", 
                        lhsvar_name, retval_base, retvar_pos, stype_suffix));
            } else if req_elem_sz == 2 {
                outputs::lines_main_push(
                    &format!("    equals__u16_u8 .{} .{}__ret_{}{}", 
                        lhsvar_name, retval_base, retvar_pos, stype_suffix));
            } else if req_elem_sz == 3 {
                outputs::lines_main_push(
                    &format!("    equals__u24_u8 .{} .{}__ret_{}{}", 
                        lhsvar_name, retval_base, retvar_pos, stype_suffix));
            } else {
                errmsg(part.ln_no, &format!(
                    "EVAL of element size `{}` not currently supported.",
                    req_elem_sz));
                return true;
            }
        } else if ret_type == "u16" || ret_type == "u16:ptr" {
            // if ret_type == "u16:ptr" {
            //     resolved_arg = epart.clone();
            // } else {
            //     match fn_args::get_u16_value_str(part.ln_no, &epart, true) {
            //         Some(u16val) => {
            //             resolved_arg = u16val.clone();
            //         },
            //         None => {
            //             println!("ERROR: ln:{} Failed to get u16 value of `{}`",
            //                 part.ln_no, epart);
            //             return true;
            //         }
            //     }
            // }

            if req_elem_sz == 2 {
                outputs::lines_main_push(
                    &format!("    equals__u16_u16 .{} .{}__ret_{}{}", 
                        lhsvar_name, retval_base, retvar_pos, stype_suffix));
            } else if req_elem_sz == 3 {
                outputs::lines_main_push(
                    &format!("    equals__u24_u16 .{} .{}__ret_{}{}", 
                        lhsvar_name, retval_base, retvar_pos, stype_suffix));
            } else {
                errmsg(part.ln_no, &format!(
                    "EVAL of element size `{}` not currently supported.",
                    req_elem_sz));
                return true;
            }
        } else if ret_type == "u24" || ret_type == "u24:ptr" {
            // if ret_type == "u24:ptr" {
            //     resolved_arg = epart.clone();
            // } else {
            //     match fn_args::get_u24_value_str(part.ln_no, &epart, true) {
            //         Some(u24val) => {
            //             resolved_arg = u24val.clone();
            //         },
            //         None => {
            //             println!("ERROR: ln:{} Failed to get u24 value of `{}`",
            //                 part.ln_no, epart);
            //             return true;
            //         }
            //     }
            // }

            if req_elem_sz == 3 {
                outputs::lines_main_push(
                    &format!("    equals__u24_u24 .{} .{}__ret_{}{}", 
                        lhsvar_name, retval_base, retvar_pos, stype_suffix));
            } else {
                errmsg(part.ln_no, &format!(
                    "EVAL of element size `{}` not currently supported.",
                    req_elem_sz));
                return true;
            }
        } else {
            errmsg(part.ln_no, &format!(
                "Unhandled vartype `{}` for return value {}.",
                ret_type, retvar_pos));
            return true;
        }
        retvar_pos += 1;
    }

    outputs::lines_main_push("");

    return false;
}

fn as_int_eval_eq(part: LinePart, line: &str) -> bool {
    let     ln_no:         u64 = part.ln_no;
    let     varname:       String;
    let     varname0:      String; // may include leading `@`
    let     var_is_ref:    bool;
    let     var_is_deref:  bool;
    let mut sugar:         Option<String> = None;
    let mut next:          LinePart;
    let mut eval_parts:    Vec<String>  = Vec::new();
    let mut trailing_eval: Option<String> = None;
    let mut cur_stk_sz:    u8 = 0;
    let mut req_stk_sz:    u8 = 0;
    let mut req_elem_sz:   u8;
    let mut deref_btype:   String = "".to_string();

    varname0 = part.next.clone();
    if part.next.starts_with("@") {
        var_is_ref = true;
        varname = part.next[1..].to_string();
    } else {
        var_is_ref = false;
        varname = part.next.clone();
    }

    if is_direct_deref(&varname) {
        var_is_deref = true;
    } else if outputs::get_vartype(&varname).is_none() {
        errmsg(part.ln_no, &format!(
            "EVAL: Unable to save evaluated value to undeclared variable `{}`.",
            varname));
        return true;
    } else {
        var_is_deref = false;
    }

    // Check for a valid line terminator. `;/?`
    let ln_term: String = match line_part::get_line_terminator(line) {
        Some(t) => t,
        None    => {
            errmsg(part.ln_no, &format!(
                "Statements must end with a terminator; generally a `;`.[3]"));
            return true;
        }
    };

    next = part.get_next();
    match &next.next[..] {
        "="   => {},
        "+="  => { sugar = Some("+=".to_string()) },
        "-="  => { sugar = Some("-=".to_string()) },
        //
        "|="  |
        "&="  |
        "<<=" |
        ">>=" => {
            errmsg(ln_no, &format!(
                "Syntactic sugar operation `{}` cannot be used with signed integers.",
                next.next));
            return true;
        },
        _    => {
            errmsg(part.ln_no, &format!(
                "Eval RPN must have `=` follow a variable name, not `{}`.",
                next.next));
            return true;
        }
    }

    //------------------------------------------------------------------------//
    // Check for faster implementations: increment, decrement, `+=`, or `-=`. //
    //------------------------------------------------------------------------//
    if eval_is_increment(part.clone()) {
        if check_evalpart(part.ln_no, &varname) {
            return true;
        }
        // mark_evalpart_var_used(part.ln_no, &varname);

        let epart_type: Option<String> = 
            get_evalpart_basetype(part.ln_no, &varname);

        match epart_type {
            Some(vtype) => {
                match &vtype[..] {
                    "i8" => {
                        if array::arg_is_array(&varname) {
                            println!("TODO: EVAL_EQ: increment array value!!!");
                        } else {
                            outputs::lines_main_push(&format!("    # {} {}", varname0, part.rem));
                            outputs::lines_main_push(&format!("    increment__i8 .{}", varname));
                            return false;
                        }
                    },
                    "i16" => {
                        if array::arg_is_array(&varname) {
                            println!("TODO: EVAL_EQ: increment array value!!!");
                        } else {
                            outputs::lines_main_push(&format!("    # {} {}", varname0, part.rem));
                            outputs::lines_main_push(&format!("    increment__i16 .{}", varname));
                            return false;
                        }
                    },
                    "i24" => {
                        if array::arg_is_array(&varname) {
                            println!("TODO: EVAL_EQ: increment array value!!!");
                        } else {
                            outputs::lines_main_push(&format!("    # {} {}", varname0, part.rem));
                            outputs::lines_main_push(&format!("    increment__i24 .{}", varname));
                            return false;
                        }
                    },
                    _ => {
                        errmsg(part.ln_no, &format!(
                            "EVAL: Increment not supported for type `{}`.",
                            vtype));
                        return true;
                    }
                }
            },
            None => {},
        }
    }
    if eval_is_decrement(part.clone()) {
        if check_evalpart(part.ln_no, &varname) {
            return true;
        }

        let epart_type: Option<String> = 
            get_evalpart_basetype(part.ln_no, &varname);

        match epart_type {
            Some(vtype) => {
                match &vtype[..] {
                    "i8" => {
                        if array::arg_is_array(&varname) {
                            println!("TODO: EVAL_EQ: decrement array value!!!");
                        } else {
                            outputs::lines_main_push(&format!("    # {} {}", varname0, part.rem));
                            outputs::lines_main_push(&format!("    decrement__i8 .{}", varname));
                            return false;
                        }
                    },
                    "i16" => {
                        if array::arg_is_array(&varname) {
                            println!("TODO: EVAL_EQ: decrement array value!!!");
                        } else {
                            outputs::lines_main_push(&format!("    # {} {}", varname0, part.rem));
                            outputs::lines_main_push(&format!("    decrement__i16 .{}", varname));
                            return false;
                        }
                    },
                    "i24" => {
                        if array::arg_is_array(&varname) {
                            println!("TODO: EVAL_EQ: decrement array value!!!");
                        } else {
                            outputs::lines_main_push(&format!("    # {} {}", varname0, part.rem));
                            outputs::lines_main_push(&format!("    decrement__i24 .{}", varname));
                            return false;
                        }
                    },
                    _ => {
                        errmsg(part.ln_no, &format!(
                            "EVAL: Decrement not supported for type `{}`.",
                            vtype));
                        return true;
                    }
                }
            },
            None => {},
        }
    }

    match sugar {
        Some(op) => {
            eval_parts.push(varname0.clone());
            match &op[..] {
                "+=" => {
                    trailing_eval = Some("+".to_string());
                },
                "-=" => {
                    trailing_eval = Some("-".to_string());
                },
                _ => {},
            }
        },
        None => {},
    }

    //------------------------------------------------------------------------//
    // Else: Operation is more complicated; a stack will be required.         //
    //------------------------------------------------------------------------//
    loop {
        next = next.get_next();
        if next.next == "" {
            break;
        }

        let trimmed: String;
        if next.next.ends_with(";") {
            let stop_len = next.next.len() -1;
            trimmed = next.next[..stop_len].to_string();
        } else {
            trimmed = next.next.clone();
        }

        eval_parts.push(trimmed.clone());
    }

    match trailing_eval {
        Some(op) => {
            eval_parts.push(op.clone());
        },
        None => {},
    }

    if ln_term != ";" {
        errmsg(part.ln_no, 
            "Statements must end with a terminator; generally a `;`");
        return true;
    }

    //------------------------------------------------------------------------//
    // Determine the stack size required to accomplish this calculation.      //
    //------------------------------------------------------------------------//
    for epart in &eval_parts {
        // println!("checking `{}`...", epart);
        if eval_part_is_op(&epart) {
            // println!("   ^^^ is_op");
            if req_stk_sz == 0 {
                errmsg(part.ln_no, &format!(
                    "EVAL: Operations can't be at start of RPN eval; got `{}`.",
                    epart));
                return true;
            }
            cur_stk_sz -= 1;
        } else {
            cur_stk_sz += 1;
            if cur_stk_sz > req_stk_sz {
                req_stk_sz += 1;
            }
        }
    }

    //------------------------------------------------------------------------//
    // Determine the element size required to accomplish this calculation.    //
    //------------------------------------------------------------------------//
    let mut ptr_suffix: String = "".to_string();
    let mut retval_btype: String = 
        get_evalpart_basetype(part.ln_no, &varname).unwrap();

    if var_is_deref {
        deref_btype = retval_btype.clone();
    } else if var_is_ref {
        if !retval_btype.ends_with(":ptr") {
            errmsg(part.ln_no, &format!(
                "Reference addresses `@{}`may only be set for pointers.",
                varname));
            return true;
        }
        retval_btype = "ptr".to_string();
    } else if retval_btype.ends_with(":ptr") {
        ptr_suffix = "ptr".to_string();
        retval_btype = retval_btype[..retval_btype.len()-4].to_string();
    }
    match &retval_btype[..] {
        "i8"   => { req_elem_sz = 1; },
        "i16"  => { req_elem_sz = 2; },
        "i24"  => { req_elem_sz = 3; },
        _      => {
            errmsg(part.ln_no, &format!(
                "Unsupported vartype for `{}` in signed eval.",
                varname));
            return true;
        }
    }

    for epart in &eval_parts {
        if eval_part_is_op(&epart) {
            continue;
        }

        if check_evalpart(part.ln_no, &epart) {
            return true;
        }

        let epart_type: Option<String> = 
            get_evalpart_basetype(part.ln_no, &epart);

        match epart_type {
            Some(vtype) => {
                if vtype == "i16" {
                    if req_elem_sz < 2 {
                        req_elem_sz = 2;
                    }
                } else if vtype == "i24" {
                    if req_elem_sz < 3 {
                        req_elem_sz = 3;
                    }
                }
            },
            None => {
                if fn_args::is_type_i8(part.ln_no, epart, true) {
                } else if fn_args::is_type_i16(part.ln_no, epart, true) {
                    if req_elem_sz < 2 {
                        req_elem_sz = 2;
                    }
                } else if fn_args::is_type_i24(part.ln_no, epart, true) {
                    if req_elem_sz < 3 {
                        req_elem_sz = 3;
                    }
                } else {
                    errmsg(part.ln_no, &format!(
                        "Undeclared-variable/Unsupported-value `{}` in signed eval.",
                        epart));
                    return true;
                }
            }
        }
    }

    outputs::update_active_fn_signed_stack(req_stk_sz, req_elem_sz);

    // //------------------------------------------------------------------------//
    // // Create the evaluation operations (in order)                            //
    // //------------------------------------------------------------------------//
    let stk_basename: String = match req_elem_sz {
        1 => {
            "_sstk_8".to_string()
        },
        2 => {
            "_sstk_16".to_string()
        },
        3 => {
            "_sstk_24".to_string()
        },
        _ => {
            errmsg(part.ln_no, &format!(
                "Stack elements of size `{}` not currently supported.",
                req_elem_sz));
            return true;
        }
    };
    let eq_fn: String = match req_elem_sz {
        1 => { format!("equals__i8{}_i8", ptr_suffix) },
        2 => {
            if retval_btype == "ptr" {
                format!("equals__ptr_i16")
            } else {
                format!("equals__i16{}_i16", ptr_suffix)
            }
        },
        3 => { 
            if retval_btype == "ptr" {
                format!("equals__ptr_i24")
            } else {
                format!("equals__i24{}_i24", ptr_suffix)
            }
        },
        _ => {
            errmsg(part.ln_no, &format!(
                "Stack elements of size `{}` not currently supported (3).",
                req_elem_sz));
            return true;
        },
    };

    outputs::lines_main_push(&format!("    # {} {}", varname0, part.rem));

    cur_stk_sz = 0;
    for epart0 in &eval_parts {
        if eval_part_is_op(&epart0) {
            if cur_stk_sz < 2 {
                errmsg(part.ln_no, &format!(
                    "Operation `{}` not permitted on current stack of size`{}`.",
                    &epart0, cur_stk_sz));
                return true;
            }

            let stk_prev: u8 = cur_stk_sz -2;
            let stk_cur:  u8 = cur_stk_sz -1;
            match &epart0[..] {
                "+" => {
                    if req_elem_sz == 1 {
                        outputs::lines_main_push(
                            &format!("    plus_equals__i8_i8 .{}_{} .{}_{}", 
                                stk_basename, stk_prev,
                                stk_basename, stk_cur));
                    } else if req_elem_sz == 2 {
                        outputs::lines_main_push(
                            &format!("    plus_equals__i16_i16 .{}_{} .{}_{}", 
                                stk_basename, stk_prev,
                                stk_basename, stk_cur));
                    } else if req_elem_sz == 3 {
                        outputs::lines_main_push(
                            &format!("    plus_equals__i24_i24 .{}_{} .{}_{}", 
                                stk_basename, stk_prev,
                                stk_basename, stk_cur));
                    } else {
                        errmsg(part.ln_no, &format!(
                            "Stack elements of size `{}` not currently supported (2*).",
                            req_elem_sz));
                        return true;
                    }
                },
                "-" => {
                    if req_elem_sz == 1 {
                        outputs::lines_main_push(
                            &format!("    minus_equals__i8_i8 .{}_{} .{}_{}", 
                                stk_basename, stk_prev,
                                stk_basename, stk_cur));
                    } else if req_elem_sz == 2 {
                        outputs::lines_main_push(
                            &format!("    minus_equals__i16_i16 .{}_{} .{}_{}", 
                                stk_basename, stk_prev,
                                stk_basename, stk_cur));
                    } else if req_elem_sz == 3 {
                        outputs::lines_main_push(
                            &format!("    minus_equals__i24_i24 .{}_{} .{}_{}", 
                                stk_basename, stk_prev,
                                stk_basename, stk_cur));
                    } else {
                        errmsg(part.ln_no, &format!(
                            "Stack elements of size `{}` not currently supported (2*).",
                            req_elem_sz));
                        return true;
                    }
                },
                _ => {
                    errmsg(part.ln_no, &format!(
                        "Unhandled operation type `{}`.", epart0));
                    return true;
                }
            }
            cur_stk_sz -= 1;
            continue;
        }

        let epart_is_ref: bool = epart0.starts_with("@");
        let epart = match epart_is_ref {
            true => { &epart0[1..] },
            false => { &epart0 },
        };

        let epart_type: Option<String> = 
            get_evalpart_basetype(part.ln_no, &epart);
        let epart_ptr_str = match is_direct_deref(&epart) {
            true  => { "ptr".to_string() },
            false => {
                match epart_type {
                    Some(ref epart_str) => {
                        if epart_str.ends_with(":ptr") {
                            "ptr".to_string()
                        } else {
                            "".to_string()
                        }
                    },
                    None => { "".to_string() },
                }
            },
        };

        match epart_type {
            Some(vtype) => {
                let resolved_arg: String;
                if epart_is_ref {
                    // we are getting a pointer address instead of underlying value
                    if !vtype.ends_with(":ptr") {
                        errmsg(part.ln_no, &format!(
                            "Unsupported reference of `{}` in eval.", epart0));
                        return true;
                    }
                    resolved_arg = epart.to_string();

                    if req_elem_sz == 2 {
                        outputs::lines_main_push(
                            &format!("    equals__i16_ptr .{}_{} .{}", 
                                stk_basename, cur_stk_sz, resolved_arg));
                    } else if req_elem_sz == 3 {
                        outputs::lines_main_push(
                            &format!("    equals__i24_ptr .{}_{} .{}", 
                                stk_basename, cur_stk_sz, resolved_arg));
                    } else {
                        errmsg(part.ln_no, &format!(
                            "Stack elements of size `{}` not currently supported (3).",
                            req_elem_sz));
                        return true;
                    }
                } else if vtype == "i8" || vtype == "i8:ptr" {
                    if vtype == "i8:ptr" {
                        resolved_arg = epart.to_string();
                    } else {
                        match fn_args::get_i8_value_str(part.ln_no, epart, true) {
                            Some(i8val) => {
                                resolved_arg = i8val.clone();
                            },
                            None => {
                                errmsg(part.ln_no, &format!(
                                    "Failed to get i8 value of `{}`.",
                                    epart));
                                return true;
                            }
                        }
                    }

                    if req_elem_sz == 1 {
                        outputs::lines_main_push(
                            &format!("    equals__i8_i8{} .{}_{} .{}", 
                                epart_ptr_str, stk_basename, cur_stk_sz, resolved_arg));
                    } else if req_elem_sz == 2 {
                        outputs::lines_main_push(
                            &format!("    equals__i16_i8{} .{}_{} .{}", 
                                epart_ptr_str, stk_basename, cur_stk_sz, resolved_arg));
                    } else if req_elem_sz == 3 {
                        outputs::lines_main_push(
                            &format!("    equals__i24_i8{} .{}_{} .{}", 
                                epart_ptr_str, stk_basename, cur_stk_sz, resolved_arg));
                    } else {
                        errmsg(part.ln_no, &format!(
                            "Stack elements of size `{}` not currently supported (2).",
                            req_elem_sz));
                        return true;
                    }
                } else if vtype == "i16" || vtype == "i16:ptr" {
                    if vtype == "i16:ptr" {
                        resolved_arg = epart.to_string();
                    } else {
                        match fn_args::get_i16_value_str(part.ln_no, epart, true) {
                            Some(i16val) => {
                                resolved_arg = i16val.clone();
                            },
                            None => {
                                errmsg(part.ln_no, &format!(
                                    "Failed to get i16 value of `{}`.",
                                    epart));
                                return true;
                            }
                        }
                    }

                    if req_elem_sz == 2 {
                        outputs::lines_main_push(
                            &format!("    equals__i16_i16{} .{}_{} .{}", 
                                epart_ptr_str, stk_basename, cur_stk_sz, resolved_arg));
                    } else if req_elem_sz == 3 {
                        outputs::lines_main_push(
                            &format!("    equals__i24_i16{} .{}_{} .{}", 
                                epart_ptr_str, stk_basename, cur_stk_sz, resolved_arg));
                    } else {
                        errmsg(part.ln_no, &format!(
                            "Stack elements of size `{}` not currently supported (3).",
                            req_elem_sz));
                        return true;
                    }
                } else if vtype == "i24" || vtype == "i24:ptr" {
                    if vtype == "i24:ptr" {
                        resolved_arg = epart.to_string();
                    } else {
                        match fn_args::get_i24_value_str(part.ln_no, epart, true) {
                            Some(i24val) => {
                                resolved_arg = i24val.clone();
                            },
                            None => {
                                errmsg(part.ln_no, &format!(
                                    "Failed to get i24 value of `{}`.",
                                    epart));
                                return true;
                            }
                        }
                    }

                    if req_elem_sz == 3 {
                        outputs::lines_main_push(
                            &format!("    equals__i24_i24{} .{}_{} .{}", 
                                epart_ptr_str, stk_basename, cur_stk_sz, resolved_arg));
                    } else {
                        errmsg(part.ln_no, &format!(
                            "Stack elements of size `{}` not currently supported (3).",
                            req_elem_sz));
                        return true;
                    }
                } else {
                    errmsg(part.ln_no, &format!(
                        "Unhandled vartype `{}` for `{}`.", vtype, &epart));
                    return true;
                }
            },
            None => {
                if fn_args::is_type_i8(part.ln_no, epart, true) {
                    if req_elem_sz == 1 {
                        outputs::lines_main_push(
                            &format!("    equals__i8_i8 .{}_{} {}", 
                                stk_basename, cur_stk_sz, epart));
                    } else if req_elem_sz == 2 {
                        outputs::lines_main_push(
                            &format!("    equals__i16_i8 .{}_{} {}", 
                                stk_basename, cur_stk_sz, epart));
                    } else if req_elem_sz == 3 {
                        outputs::lines_main_push(
                            &format!("    equals__i24_i8 .{}_{} {}", 
                                stk_basename, cur_stk_sz, epart));
                    } else {
                        errmsg(part.ln_no, &format!(
                            "Stack elements of size `{}` not currently supported (4).",
                            req_elem_sz));
                        return true;
                    }
                } else if fn_args::is_type_i16(part.ln_no, epart, true) {
                    if req_elem_sz == 2 {
                        outputs::lines_main_push(
                            &format!("    equals__i16_i16 .{}_{} {}", 
                                stk_basename, cur_stk_sz, epart));
                    } else if req_elem_sz == 3 {
                        outputs::lines_main_push(
                            &format!("    equals__i24_i16 .{}_{} {}", 
                                stk_basename, cur_stk_sz, epart));
                    } else {
                        errmsg(part.ln_no, &format!(
                            "Stack elements of size `{}` not currently supported (3).",
                            req_elem_sz));
                        return true;
                    }
                } else if fn_args::is_type_i24(part.ln_no, epart, true) {
                    if req_elem_sz == 3 {
                        outputs::lines_main_push(
                            &format!("    equals__i24_i24 .{}_{} {}", 
                                stk_basename, cur_stk_sz, epart));
                    } else {
                        errmsg(part.ln_no, &format!(
                            "Stack elements of size `{}` not currently supported (3).",
                            req_elem_sz));
                        return true;
                    }
                } else {
                    errmsg(part.ln_no, &format!(
                        "Undeclared-variable/Unsupported-value `{}` in signed eval.",
                        epart));
                    return true;
                }
            }
        }
        cur_stk_sz += 1;
    }

    if array::arg_is_array(&varname) {
        let eval_final: String = format!(".{}_0", stk_basename);
        if array::store_value(part.ln_no, &varname, &eval_final) {
            return true;
        }
    } else if var_is_deref {
        let tempptr: String;
        let deref_eq_fn: String;
        let rhs_type = match req_elem_sz {
            1 => { format!("i8") },
            2 => { format!("i16") },
            3 => { format!("i24") },
            _ => {
                errmsg(part.ln_no, &format!(
                    "Stack elements of size `{}` not currently supported (3).",
                    req_elem_sz));
                return true;
            },
        };

        if deref_btype == "i8" {
            deref_eq_fn = format!("equals__i8ptr_{rhs_type}");
            tempptr = match fn_args::get_i8_value_str(part.ln_no, &varname, true) {
                Some(tempstr) => { tempstr }
                None => {
                    errmsg(part.ln_no, &format!(
                        "Failed to get i8 deref of `{}`.",
                        varname));
                    return true;
                }
            }
        } else if deref_btype == "i16" {
            deref_eq_fn = format!("equals__i16ptr_{rhs_type}");
            tempptr = match fn_args::get_i16_value_str(part.ln_no, &varname, true) {
                Some(tempstr) => { tempstr }
                None => {
                    errmsg(part.ln_no, &format!(
                        "Failed to get i16 deref of `{}`.",
                        varname));
                    return true;
                }
            }
        } else if deref_btype == "i24" {
            deref_eq_fn = format!("equals__i24ptr_{rhs_type}");
            tempptr = match fn_args::get_i24_value_str(part.ln_no, &varname, true) {
                Some(tempstr) => { tempstr }
                None => {
                    errmsg(part.ln_no, &format!(
                        "Failed to get i24 deref of `{}`.",
                        varname));
                    return true;
                }
            }
        } else {
            errmsg(part.ln_no, &format!(
                "Unsupported type for deref of `{}`, got {}.",
                varname, deref_btype));
            return true;
        }

        outputs::lines_main_push(
            &format!("    {} .{} .{}_0", deref_eq_fn, tempptr, stk_basename));
    } else if outputs::varname_is_fn_arg_in_active_fn(&varname) {
        let resolved_var = format!(".{}",
            outputs::get_fn_arg_varname_in_active_fn(&varname));
        outputs::lines_main_push(
            &format!("    {} {} .{}_0", eq_fn, resolved_var, stk_basename));
    } else {
        outputs::lines_main_push(
            &format!("    {} .{} .{}_0", eq_fn, varname, stk_basename));
        let var_is_mut: bool = outputs::get_var_is_mut(&varname).unwrap();
        let var_state: BindingState = outputs::get_var_state(&varname).unwrap();
        if var_state.defined && !var_is_mut {
            errmsg(part.ln_no, &format!(
                "Cannot reassign the value of immutable variable `{}`.",
                varname));
            return true;
        }

        outputs::push_var_bind_event(&varname, ln_no, "def");

    }

    outputs::lines_main_push("");

    return false;
}

fn as_uint_eval_eq(part: LinePart, line: &str) -> bool {
    let     ln_no:         u64 = part.ln_no;
    let     varname:       String;
    let     varname0:      String; // may include leading `@`
    let     var_is_ref:    bool;
    let     var_is_deref:  bool;
    let mut sugar:         Option<String> = None;
    let mut next:          LinePart;
    let mut eval_parts:    Vec<String>  = Vec::new();
    let mut trailing_eval: Option<String> = None;
    let mut cur_stk_sz:    u8 = 0;
    let mut req_stk_sz:    u8 = 0;
    let mut req_elem_sz:   u8;
    let mut deref_btype:   String = "".to_string();

    varname0 = part.next.clone();
    if part.next.starts_with("@") {
        var_is_ref = true;
        varname = part.next[1..].to_string();
    } else {
        var_is_ref = false;
        varname = part.next.clone();
    }

    if is_direct_deref(&varname) {
        var_is_deref = true;
    } else if outputs::get_vartype(&varname).is_none() {
        errmsg(part.ln_no, &format!(
            "EVAL: Unable to save evaluated value to undeclared variable `{}`.",
            varname));
        return true;
    } else {
        var_is_deref = false;
    }

    // Check for a valid line terminator. `;/?`
    let ln_term: String = match line_part::get_line_terminator(line) {
        Some(t) => t,
        None    => {
            errmsg(part.ln_no, &format!(
                "Statements must end with a terminator; generally a `;`.[3]"));
            return true;
        }
    };

    next = part.get_next();
    match &next.next[..] {
        "="   => {},
        "+="  => { sugar = Some("+=".to_string()) },
        "-="  => { sugar = Some("-=".to_string()) },
        "|="  => { sugar = Some("|=".to_string()) },
        "&="  => { sugar = Some("&=".to_string()) },
        "<<=" => { sugar = Some("<<=".to_string()) },
        ">>=" => { sugar = Some(">>=".to_string()) },
        _    => {
            errmsg(part.ln_no, &format!(
                "Eval RPN must have `=` follow a variable name, not `{}`.",
                next.next));
            return true;
        }
    }

    //------------------------------------------------------------------------//
    // Check for faster implementations: increment, decrement, `+=`, or `-=`. //
    //------------------------------------------------------------------------//
    if eval_is_increment(part.clone()) {
        if check_evalpart(part.ln_no, &varname) {
            return true;
        }
        // mark_evalpart_var_used(part.ln_no, &varname);

        let epart_type: Option<String> = 
            get_evalpart_basetype(part.ln_no, &varname);

        match epart_type {
            Some(vtype) => {
                if var_is_ref {
                    if vtype.ends_with(":ptr") {
                        outputs::lines_main_push(&format!("    # {} {}", varname0, part.rem));
                        outputs::lines_main_push(&format!("    increment__ptr .{}", varname));
                        return false;
                    }
                }
                match &vtype[..] {
                    "u8" => {
                        if array::arg_is_array(&varname) {
                            println!("TODO: EVAL_EQ: increment array value!!!");
                        } else {
                            outputs::lines_main_push(&format!("    # {} {}", varname0, part.rem));
                            outputs::lines_main_push(&format!("    increment__u8 .{}", varname));
                            return false;
                        }
                    },
                    "u16" => {
                        if array::arg_is_array(&varname) {
                            println!("TODO: EVAL_EQ: increment array value!!!");
                        } else {
                            outputs::lines_main_push(&format!("    # {} {}", varname0, part.rem));
                            outputs::lines_main_push(&format!("    increment__u16 .{}", varname));
                            return false;
                        }
                    },
                    "u24" => {
                        if array::arg_is_array(&varname) {
                            println!("TODO: EVAL_EQ: increment array value!!!");
                        } else {
                            outputs::lines_main_push(&format!("    # {} {}", varname0, part.rem));
                            outputs::lines_main_push(&format!("    increment__u24 .{}", varname));
                            return false;
                        }
                    },
                    _ => {
                        errmsg(part.ln_no, &format!(
                            "EVAL: Increment not supported for type `{}`.",
                            vtype));
                        return true;
                    }
                }
            },
            None => {},
        }
    }
    if eval_is_decrement(part.clone()) {
        if check_evalpart(part.ln_no, &varname) {
            return true;
        }

        let epart_type: Option<String> = 
            get_evalpart_basetype(part.ln_no, &varname);

        match epart_type {
            Some(vtype) => {
                if var_is_ref {
                    if vtype.ends_with(":ptr") {
                        outputs::lines_main_push(&format!("    # {} {}", varname0, part.rem));
                        outputs::lines_main_push(&format!("    decrement__ptr .{}", varname));
                        return false;
                    }
                }
                match &vtype[..] {
                    "u8" => {
                        if array::arg_is_array(&varname) {
                            println!("TODO: EVAL_EQ: decrement array value!!!");
                        } else {
                            outputs::lines_main_push(&format!("    # {} {}", varname0, part.rem));
                            outputs::lines_main_push(&format!("    decrement__u8 .{}", varname));
                            return false;
                        }
                    },
                    "u16" => {
                        if array::arg_is_array(&varname) {
                            println!("TODO: EVAL_EQ: decrement array value!!!");
                        } else {
                            outputs::lines_main_push(&format!("    # {} {}", varname0, part.rem));
                            outputs::lines_main_push(&format!("    decrement__u16 .{}", varname));
                            return false;
                        }
                    },
                    "u24" => {
                        if array::arg_is_array(&varname) {
                            println!("TODO: EVAL_EQ: decrement array value!!!");
                        } else {
                            outputs::lines_main_push(&format!("    # {} {}", varname0, part.rem));
                            outputs::lines_main_push(&format!("    decrement__u24 .{}", varname));
                            return false;
                        }
                    },
                    _ => {
                        errmsg(part.ln_no, &format!(
                            "EVAL: Decrement not supported for type `{}`.",
                            vtype));
                        return true;
                    }
                }
            },
            None => {},
        }
    }

    match sugar {
        Some(op) => {
            eval_parts.push(varname0.clone());
            match &op[..] {
                "+=" => {
                    trailing_eval = Some("+".to_string());
                },
                "-=" => {
                    trailing_eval = Some("-".to_string());
                },
                "|=" => {
                    trailing_eval = Some("|".to_string());
                },
                "&=" => {
                    trailing_eval = Some("&".to_string());
                },
                "<<=" => {
                    trailing_eval = Some("<<".to_string());
                },
                ">>=" => {
                    trailing_eval = Some(">>".to_string());
                },
                _ => {},
            }
        },
        None => {},
    }

    //------------------------------------------------------------------------//
    // Else: Operation is more complicated; a stack will be required.         //
    //------------------------------------------------------------------------//
    loop {
        next = next.get_next();
        if next.next == "" {
            break;
        }

        let trimmed: String;
        if next.next.ends_with(";") {
            let stop_len = next.next.len() -1;
            trimmed = next.next[..stop_len].to_string();
        } else {
            trimmed = next.next.clone();
        }

        eval_parts.push(trimmed.clone());
    }

    match trailing_eval {
        Some(op) => {
            eval_parts.push(op.clone());
        },
        None => {},
    }

    if ln_term != ";" {
        errmsg(part.ln_no, 
            "Statements must end with a terminator; generally a `;`");
        return true;
    }

    //------------------------------------------------------------------------//
    // Determine the stack size required to accomplish this calculation.      //
    //------------------------------------------------------------------------//
    for epart in &eval_parts {
        // println!("checking `{}`...", epart);
        if eval_part_is_op(&epart) {
            // println!("   ^^^ is_op");
            if req_stk_sz == 0 {
                errmsg(part.ln_no, &format!(
                    "EVAL: Operations can't be at start of RPN eval; got `{}`.",
                    epart));
                return true;
            }
            cur_stk_sz -= 1;
        } else {
            cur_stk_sz += 1;
            if cur_stk_sz > req_stk_sz {
                req_stk_sz += 1;
            }
        }
    }

    //------------------------------------------------------------------------//
    // Determine the element size required to accomplish this calculation.    //
    //------------------------------------------------------------------------//
    let mut ptr_suffix: String = "".to_string();
    let mut retval_btype: String = 
        get_evalpart_basetype(part.ln_no, &varname).unwrap();

    if var_is_deref {
        deref_btype = retval_btype.clone();
    } else if var_is_ref {
        if !retval_btype.ends_with(":ptr") {
            errmsg(part.ln_no, &format!(
                "Reference addresses `@{}`may only be set for pointers.",
                varname));
            return true;
        }
        retval_btype = "ptr".to_string();
    } else if retval_btype.ends_with(":ptr") {
        ptr_suffix = "ptr".to_string();
        retval_btype = retval_btype[..retval_btype.len()-4].to_string();
    }
    match &retval_btype[..] {
        "char" => { req_elem_sz = 1; },
        "u8"   => { req_elem_sz = 1; },
        "u16"  => { req_elem_sz = 2; },
        "u24"  => { req_elem_sz = 3; },
        "ptr"  => { req_elem_sz = 2; },
        _      => {
            errmsg(part.ln_no, &format!(
                "Unsupported vartype for `{}` in eval.",
                varname));
            return true;
        }
    }

    for epart in &eval_parts {
        if eval_part_is_op(&epart) {
            continue;
        }

        if check_evalpart(part.ln_no, &epart) {
            return true;
        }

        let epart_type: Option<String> = 
            get_evalpart_basetype(part.ln_no, &epart);

        match epart_type {
            Some(vtype) => {
                if vtype == "u16" {
                    if req_elem_sz < 2 {
                        req_elem_sz = 2;
                    }
                } else if vtype == "u24" {
                    if req_elem_sz < 3 {
                        req_elem_sz = 3;
                    }
                }
            },
            None => {
                if fn_args::is_type_u8(part.ln_no, epart, true) {
                } else if fn_args::is_type_char(part.ln_no, epart, true) {
                } else if fn_args::is_type_u16(part.ln_no, epart, true) {
                    if req_elem_sz < 2 {
                        req_elem_sz = 2;
                    }
                } else if fn_args::is_type_u24(part.ln_no, epart, true) {
                    if req_elem_sz < 3 {
                        req_elem_sz = 3;
                    }
                } else if epart.starts_with("@") {
                    if req_elem_sz < 2 {
                        req_elem_sz = 2;
                    }
                } else {
                    errmsg(part.ln_no, &format!(
                        "Undeclared-variable/Unsupported-value `{}` in eval.",
                        epart));
                    return true;
                }
            }
        }
    }

    outputs::update_active_fn_stack(req_stk_sz, req_elem_sz);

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
    let eq_fn: String = match req_elem_sz {
        1 => { format!("equals__u8{}_u8", ptr_suffix) },
        2 => { 
            if retval_btype == "ptr" {
                format!("equals__ptr_u16")
            } else {
                format!("equals__u16{}_u16", ptr_suffix)
            }
        },
        3 => { 
            if retval_btype == "ptr" {
                format!("equals__ptr_u24")
            } else {
                format!("equals__u24{}_u24", ptr_suffix)
            }
        },
        _ => {
            errmsg(part.ln_no, &format!(
                "Stack elements of size `{}` not currently supported (3).",
                req_elem_sz));
            return true;
        },
    };

    outputs::lines_main_push(&format!("    # {} {}", varname0, part.rem));

    cur_stk_sz = 0;
    for epart0 in &eval_parts {
        if eval_part_is_op(&epart0) {
            if cur_stk_sz < 2 {
                errmsg(part.ln_no, &format!(
                    "Operation `{}` not permitted on current stack of size`{}`.",
                    &epart0, cur_stk_sz));
                return true;
            }

            let stk_prev: u8 = cur_stk_sz -2;
            let stk_cur:  u8 = cur_stk_sz -1;
            match &epart0[..] {
                "+" => {
                    if req_elem_sz == 1 {
                        outputs::lines_main_push(
                            &format!("    plus_equals__u8_u8 .{}_{} .{}_{}", 
                                stk_basename, stk_prev,
                                stk_basename, stk_cur));
                    } else if req_elem_sz == 2 {
                        outputs::lines_main_push(
                            &format!("    plus_equals__u16_u16 .{}_{} .{}_{}", 
                                stk_basename, stk_prev,
                                stk_basename, stk_cur));
                    } else if req_elem_sz == 3 {
                        outputs::lines_main_push(
                            &format!("    plus_equals__u24_u24 .{}_{} .{}_{}", 
                                stk_basename, stk_prev,
                                stk_basename, stk_cur));
                    } else {
                        errmsg(part.ln_no, &format!(
                            "Stack elements of size `{}` not currently supported (2*).",
                            req_elem_sz));
                        return true;
                    }
                },
                "-" => {
                    if req_elem_sz == 1 {
                        outputs::lines_main_push(
                            &format!("    minus_equals__u8_u8 .{}_{} .{}_{}", 
                                stk_basename, stk_prev,
                                stk_basename, stk_cur));
                    } else if req_elem_sz == 2 {
                        outputs::lines_main_push(
                            &format!("    minus_equals__u16_u16 .{}_{} .{}_{}", 
                                stk_basename, stk_prev,
                                stk_basename, stk_cur));
                    } else if req_elem_sz == 3 {
                        outputs::lines_main_push(
                            &format!("    minus_equals__u24_u24 .{}_{} .{}_{}", 
                                stk_basename, stk_prev,
                                stk_basename, stk_cur));
                    } else {
                        errmsg(part.ln_no, &format!(
                            "Stack elements of size `{}` not currently supported (2*).",
                            req_elem_sz));
                        return true;
                    }
                },
                "|" => {
                    if req_elem_sz == 1 {
                        outputs::lines_main_push(
                            &format!("    bitwise_or__u8 .{}_{} .{}_{}", 
                                stk_basename, stk_prev,
                                stk_basename, stk_cur));
                    } else if req_elem_sz == 2 {
                        outputs::lines_main_push(
                            &format!("    bitwise_or__u16 .{}_{} .{}_{}", 
                                stk_basename, stk_prev,
                                stk_basename, stk_cur));
                    } else if req_elem_sz == 3 {
                        outputs::lines_main_push(
                            &format!("    bitwise_or__u24 .{}_{} .{}_{}", 
                                stk_basename, stk_prev,
                                stk_basename, stk_cur));
                    } else {
                        errmsg(part.ln_no, &format!(
                            "Stack elements of size `{}` not currently supported (2*).",
                            req_elem_sz));
                        return true;
                    }
                },
                "&" => {
                    if req_elem_sz == 1 {
                        outputs::lines_main_push(
                            &format!("    bitwise_and__u8 .{}_{} .{}_{}", 
                                stk_basename, stk_prev,
                                stk_basename, stk_cur));
                    } else if req_elem_sz == 2 {
                        outputs::lines_main_push(
                            &format!("    bitwise_and__u16 .{}_{} .{}_{}", 
                                stk_basename, stk_prev,
                                stk_basename, stk_cur));
                    } else if req_elem_sz == 3 {
                        outputs::lines_main_push(
                            &format!("    bitwise_and__u24 .{}_{} .{}_{}", 
                                stk_basename, stk_prev,
                                stk_basename, stk_cur));
                    } else {
                        errmsg(part.ln_no, &format!(
                            "Stack elements of size `{}` not currently supported (2*).",
                            req_elem_sz));
                        return true;
                    }
                },
                "<<" => {
                    if req_elem_sz == 1 {
                        outputs::lines_main_push(
                            &format!("    lshift__u8_n .{}_{} .{}_{}", 
                                stk_basename, stk_prev,
                                stk_basename, stk_cur));
                    } else if req_elem_sz == 2 {
                        outputs::lines_main_push(
                            &format!("    lshift__u16_n .{}_{} .{}_{}", 
                                stk_basename, stk_prev,
                                stk_basename, stk_cur));
                    } else if req_elem_sz == 3 {
                        outputs::lines_main_push(
                            &format!("    lshift__u24_n .{}_{} .{}_{}", 
                                stk_basename, stk_prev,
                                stk_basename, stk_cur));
                    } else {
                        errmsg(part.ln_no, &format!(
                            "Stack elements of size `{}` not currently supported (2*).",
                            req_elem_sz));
                        return true;
                    }
                },
                ">>" => {
                    if req_elem_sz == 1 {
                        outputs::lines_main_push(
                            &format!("    rshift__u8_n .{}_{} .{}_{}", 
                                stk_basename, stk_prev,
                                stk_basename, stk_cur));
                    } else if req_elem_sz == 2 {
                        outputs::lines_main_push(
                            &format!("    rshift__u16_n .{}_{} .{}_{}", 
                                stk_basename, stk_prev,
                                stk_basename, stk_cur));
                    } else {
                        errmsg(part.ln_no, &format!(
                            "Stack elements of size `{}` not currently supported (2*).",
                            req_elem_sz));
                        return true;
                    }
                },
                _ => {
                    errmsg(part.ln_no, &format!(
                        "Unhandled operation type `{}`.", epart0));
                    return true;
                }
            }
            cur_stk_sz -= 1;
            continue;
        }

        let epart_is_ref: bool = epart0.starts_with("@");
        let epart = match epart_is_ref {
            true => { &epart0[1..] },
            false => { &epart0 },
        };

        let epart_type: Option<String> = 
            get_evalpart_basetype(part.ln_no, &epart);
        let epart_ptr_str = match is_direct_deref(&epart) {
            true  => { "ptr".to_string() },
            false => {
                match epart_type {
                    Some(ref epart_str) => {
                        if epart_str.ends_with(":ptr") {
                            "ptr".to_string()
                        } else {
                            "".to_string()
                        }
                    },
                    None => { "".to_string() },
                }
            },
        };

        match epart_type {
            Some(vtype) => {
                let resolved_arg: String;
                if epart_is_ref {
                    // we are getting a pointer address instead of underlying value
                    if !vtype.ends_with(":ptr") {
                        errmsg(part.ln_no, &format!(
                            "Unsupported reference of `{}` in eval.", epart0));
                        return true;
                    }
                    resolved_arg = epart.to_string();

                    if req_elem_sz == 2 {
                        outputs::lines_main_push(
                            &format!("    equals__u16_ptr .{}_{} .{}", 
                                stk_basename, cur_stk_sz, resolved_arg));
                    } else if req_elem_sz == 3 {
                        outputs::lines_main_push(
                            &format!("    equals__u24_ptr .{}_{} .{}", 
                                stk_basename, cur_stk_sz, resolved_arg));
                    } else {
                        errmsg(part.ln_no, &format!(
                            "Stack elements of size `{}` not currently supported (3).",
                            req_elem_sz));
                        return true;
                    }
                } else if vtype == "char" {
                    if vtype == "char:ptr" {
                        resolved_arg = epart.to_string();
                    } else {
                        match fn_args::get_char_value_str(part.ln_no, epart, true) {
                            Some(u8val) => {
                                resolved_arg = u8val.clone();
                            },
                            None => {
                                errmsg(part.ln_no, &format!(
                                    "Failed to get char value of `{}`.",
                                    epart));
                                return true;
                            }
                        }
                    }

                    if req_elem_sz == 1 {
                        outputs::lines_main_push(
                            &format!("    equals__u8_u8{} .{}_{} .{}", 
                                epart_ptr_str, stk_basename, cur_stk_sz, resolved_arg));
                    } else if req_elem_sz == 2 {
                        outputs::lines_main_push(
                            &format!("    equals__u16_u8{} .{}_{} .{}", 
                                epart_ptr_str, stk_basename, cur_stk_sz, resolved_arg));
                    } else if req_elem_sz == 3 {
                        outputs::lines_main_push(
                            &format!("    equals__u24_u8{} .{}_{} .{}", 
                                epart_ptr_str, stk_basename, cur_stk_sz, resolved_arg));
                    } else {
                        errmsg(part.ln_no, &format!(
                            "Stack elements of size `{}` not currently supported (2).",
                            req_elem_sz));
                        return true;
                    }

                } else if vtype == "u8" || vtype == "u8:ptr" {
                    if vtype == "u8:ptr" {
                        resolved_arg = epart.to_string();
                    } else {
                        match fn_args::get_u8_value_str(part.ln_no, epart, true) {
                            Some(u8val) => {
                                resolved_arg = u8val.clone();
                            },
                            None => {
                                errmsg(part.ln_no, &format!(
                                    "Failed to get u8 value of `{}`.",
                                    epart));
                                return true;
                            }
                        }
                    }

                    if req_elem_sz == 1 {
                        outputs::lines_main_push(
                            &format!("    equals__u8_u8{} .{}_{} .{}", 
                                epart_ptr_str, stk_basename, cur_stk_sz, resolved_arg));
                    } else if req_elem_sz == 2 {
                        outputs::lines_main_push(
                            &format!("    equals__u16_u8{} .{}_{} .{}", 
                                epart_ptr_str, stk_basename, cur_stk_sz, resolved_arg));
                    } else if req_elem_sz == 3 {
                        outputs::lines_main_push(
                            &format!("    equals__u24_u8{} .{}_{} .{}", 
                                epart_ptr_str, stk_basename, cur_stk_sz, resolved_arg));
                    } else {
                        errmsg(part.ln_no, &format!(
                            "Stack elements of size `{}` not currently supported (2).",
                            req_elem_sz));
                        return true;
                    }
                } else if vtype == "u16" || vtype == "u16:ptr" {
                    if vtype == "u16:ptr" {
                        resolved_arg = epart.to_string();
                    } else {
                        match fn_args::get_u16_value_str(part.ln_no, epart, true) {
                            Some(u16val) => {
                                resolved_arg = u16val.clone();
                            },
                            None => {
                                errmsg(part.ln_no, &format!(
                                    "Failed to get u16 value of `{}`.",
                                    epart));
                                return true;
                            }
                        }
                    }

                    if req_elem_sz == 2 {
                        outputs::lines_main_push(
                            &format!("    equals__u16_u16{} .{}_{} .{}", 
                                epart_ptr_str, stk_basename, cur_stk_sz, resolved_arg));
                    } else if req_elem_sz == 3 {
                        outputs::lines_main_push(
                            &format!("    equals__u24_u16{} .{}_{} .{}", 
                                epart_ptr_str, stk_basename, cur_stk_sz, resolved_arg));
                    } else {
                        errmsg(part.ln_no, &format!(
                            "Stack elements of size `{}` not currently supported (3).",
                            req_elem_sz));
                        return true;
                    }
                } else if vtype == "u24" || vtype == "u24:ptr" {
                    if vtype == "u24:ptr" {
                        resolved_arg = epart.to_string();
                    } else {
                        match fn_args::get_u24_value_str(part.ln_no, epart, true) {
                            Some(u24val) => {
                                resolved_arg = u24val.clone();
                            },
                            None => {
                                errmsg(part.ln_no, &format!(
                                    "Failed to get u24 value of `{}`.",
                                    epart));
                                return true;
                            }
                        }
                    }

                    if req_elem_sz == 3 {
                        outputs::lines_main_push(
                            &format!("    equals__u24_u24{} .{}_{} .{}", 
                                epart_ptr_str, stk_basename, cur_stk_sz, resolved_arg));
                    } else {
                        errmsg(part.ln_no, &format!(
                            "Stack elements of size `{}` not currently supported (3).",
                            req_elem_sz));
                        return true;
                    }
                } else {
                    errmsg(part.ln_no, &format!(
                        "Unhandled vartype `{}` for `{}`.", vtype, &epart));
                    return true;
                }
            },
            None => {
                if fn_args::is_type_u8(part.ln_no, epart, true) {
                    if req_elem_sz == 1 {
                        outputs::lines_main_push(
                            &format!("    equals__u8_u8 .{}_{} {}", 
                                stk_basename, cur_stk_sz, epart));
                    } else if req_elem_sz == 2 {
                        outputs::lines_main_push(
                            &format!("    equals__u16_u8 .{}_{} {}", 
                                stk_basename, cur_stk_sz, epart));
                    } else if req_elem_sz == 3 {
                        outputs::lines_main_push(
                            &format!("    equals__u24_u8 .{}_{} {}", 
                                stk_basename, cur_stk_sz, epart));
                    } else {
                        errmsg(part.ln_no, &format!(
                            "Stack elements of size `{}` not currently supported (4).",
                            req_elem_sz));
                        return true;
                    }
                } else if fn_args::is_type_char(part.ln_no, epart, true) {
                    if req_elem_sz == 1 {
                        outputs::lines_main_push(
                            &format!("    equals__u8_char .{}_{} {}", 
                                stk_basename, cur_stk_sz, epart));
                    } else if req_elem_sz == 2 {
                        outputs::lines_main_push(
                            &format!("    equals__u16_char .{}_{} {}", 
                                stk_basename, cur_stk_sz, epart));
                    } else if req_elem_sz == 3 {
                        outputs::lines_main_push(
                            &format!("    equals__u24_char .{}_{} {}", 
                                stk_basename, cur_stk_sz, epart));
                    } else {
                        errmsg(part.ln_no, &format!(
                            "Stack elements of size `{}` not currently supported (4).",
                            req_elem_sz));
                        return true;
                    }
                } else if fn_args::is_type_u16(part.ln_no, epart, true) {
                    if req_elem_sz == 2 {
                        outputs::lines_main_push(
                            &format!("    equals__u16_u16 .{}_{} {}", 
                                stk_basename, cur_stk_sz, epart));
                    } else if req_elem_sz == 3 {
                        outputs::lines_main_push(
                            &format!("    equals__u24_u16 .{}_{} {}", 
                                stk_basename, cur_stk_sz, epart));
                    } else {
                        errmsg(part.ln_no, &format!(
                            "Stack elements of size `{}` not currently supported (3).",
                            req_elem_sz));
                        return true;
                    }
                } else if fn_args::is_type_u24(part.ln_no, epart, true) {
                    if req_elem_sz == 3 {
                        outputs::lines_main_push(
                            &format!("    equals__u24_u24 .{}_{} {}", 
                                stk_basename, cur_stk_sz, epart));
                    } else {
                        errmsg(part.ln_no, &format!(
                            "Stack elements of size `{}` not currently supported (3).",
                            req_elem_sz));
                        return true;
                    }
                } else {
                    errmsg(part.ln_no, &format!(
                        "Undeclared-variable/Unsupported-value `{}` in eval.",
                        epart));
                    return true;
                }
            }
        }
        cur_stk_sz += 1;
    }

    if array::arg_is_array(&varname) {
        let eval_final: String = format!(".{}_0", stk_basename);
        if array::store_value(part.ln_no, &varname, &eval_final) {
            return true;
        }
    } else if var_is_deref {
        let tempptr: String;
        let deref_eq_fn: String;
        let rhs_type = match req_elem_sz {
            1 => { format!("u8") },
            2 => { format!("u16") },
            3 => { format!("u24") },
            _ => {
                errmsg(part.ln_no, &format!(
                    "Stack elements of size `{}` not currently supported (3).",
                    req_elem_sz));
                return true;
            },
        };

        if deref_btype == "u8" {
            deref_eq_fn = format!("equals__u8ptr_{rhs_type}");
            tempptr = match fn_args::get_u8_value_str(part.ln_no, &varname, true) {
                Some(tempstr) => { tempstr }
                None => {
                    errmsg(part.ln_no, &format!(
                        "Failed to get u8 deref of `{}`.",
                        varname));
                    return true;
                }
            }
        } else if deref_btype == "u16" {
            deref_eq_fn = format!("equals__u16ptr_{rhs_type}");
            tempptr = match fn_args::get_u16_value_str(part.ln_no, &varname, true) {
                Some(tempstr) => { tempstr }
                None => {
                    errmsg(part.ln_no, &format!(
                        "Failed to get u16 deref of `{}`.",
                        varname));
                    return true;
                }
            }
        } else if deref_btype == "u24" {
            deref_eq_fn = format!("equals__u24ptr_{rhs_type}");
            tempptr = match fn_args::get_u24_value_str(part.ln_no, &varname, true) {
                Some(tempstr) => { tempstr }
                None => {
                    errmsg(part.ln_no, &format!(
                        "Failed to get u24 deref of `{}`.",
                        varname));
                    return true;
                }
            }
        } else {
            errmsg(part.ln_no, &format!(
                "Unsupported type for deref of `{}`, got {}.",
                varname, deref_btype));
            return true;
        }

        outputs::lines_main_push(
            &format!("    {} .{} .{}_0", deref_eq_fn, tempptr, stk_basename));
    } else if outputs::varname_is_fn_arg_in_active_fn(&varname) {
        let resolved_var = format!(".{}",
            outputs::get_fn_arg_varname_in_active_fn(&varname));
        outputs::lines_main_push(
            &format!("    {} {} .{}_0", eq_fn, resolved_var, stk_basename));
    } else {
        outputs::lines_main_push(
            &format!("    {} .{} .{}_0", eq_fn, varname, stk_basename));
        let var_is_mut: bool = outputs::get_var_is_mut(&varname).unwrap();
        let var_state: BindingState = outputs::get_var_state(&varname).unwrap();
        if var_state.defined && !var_is_mut {
            errmsg(part.ln_no, &format!(
                "Cannot reassign the value of immutable variable `{}`.",
                varname));
            return true;
        }

        outputs::push_var_bind_event(&varname, ln_no, "def");

    }

    outputs::lines_main_push("");

    return false;
}

fn get_eval_type(part: &LinePart) -> Option<String> {
    let ln_no:        u64 = part.ln_no;
    let varname:      String;
    let var_is_ref:   bool;
    // let var_is_deref: bool;
    let rhs0:         LinePart;

    if part.next.starts_with("@") {
        var_is_ref = true;
        varname = part.next[1..].to_string();
    } else {
        var_is_ref = false;
        varname = part.next.clone();
    }

    if is_direct_deref(&varname) {
        // var_is_deref = true;
    } else if varname.starts_with('(') {
        return Some("fn_call_return".to_string());
    } else if outputs::get_vartype(&varname).is_none() {
        errmsg(ln_no, &format!(
            "EVAL: Unable to save evaluated value to undeclared variable `{}`.",
            varname));
        return None;
    } else {
        // var_is_deref = false;
    }

    //------------------------------------------------------------------------//
    // Check for faster implementations: increment, decrement, `+=`, or `-=`. //
    //------------------------------------------------------------------------//
    // if eval_is_increment(part.clone()) {
    //     return Some("increment".to_string());
    // }
    // if eval_is_decrement(part.clone()) {
    //     return Some("decrement".to_string());
    // }

    //------------------------------------------------------------------------//
    // Else: Operation is more complicated; a stack will be required.         //
    //------------------------------------------------------------------------//
    rhs0 = part.get_next().get_next();
    if eval_part_is_fn_call(&rhs0) {
        return Some("fn_call_return".to_string());
    } else if eval_part_is_method(&rhs0) {
        return Some("method_return".to_string());
    }

    //------------------------------------------------------------------------//
    // Determine the element size required to accomplish this calculation.    //
    //------------------------------------------------------------------------//
    // let mut ptr_suffix: String = "".to_string();
    let mut retval_btype: String = 
        get_evalpart_basetype(part.ln_no, &varname).unwrap();

    if var_is_ref {
        if !retval_btype.ends_with(":ptr") {
            errmsg(ln_no, &format!(
                "Reference addresses `@{}`may only be set for pointers.",
                varname));
            return None;
        }
        retval_btype = "ptr".to_string();
    } else if retval_btype.ends_with(":ptr") {
        retval_btype = retval_btype[..retval_btype.len()-4].to_string();
    }
    match &retval_btype[..] {
        "char" |
        "u8"   |
        "u16"  |
        "u24"  |
        "ptr"  => { return Some("unsigned_eval_eq".to_string()); },
        "i8"   |
        "i16"  |
        "i24"  => { return Some("signed_eval_eq".to_string()); },
        _      => {
            errmsg(ln_no, &format!(
                "Unsupported vartype for `{}` in eval.",
                varname));
            return None;
        }
    }
}

pub fn now(part: LinePart, line: &str) -> bool {
    let ln_no: u64 = part.ln_no;

    let eval_type = match get_eval_type(&part) {
        Some(t) => { t },
        None => { return true; },
    };
    // println!("ln[{ln_no}] = `{line}`");
    // println!(" ^^^ eval_type = `{eval_type}`");
    // println!();

    match &eval_type[..] {
        "unsigned_eval_eq" => {
            return as_uint_eval_eq(part, line);
        },
        "signed_eval_eq" => {
            return as_int_eval_eq(part, line);
        },
        "fn_call_return" => {
            return as_fn_call_return(&part, line);
        },
        "method_return" => {
            return as_method_return(&part, line);
        },
        _ => {
            errmsg(ln_no, &format!(
                "Unhandled eval type `{eval_type}`."));
            return true;
        }
    }
}
