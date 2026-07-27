use crate::vhl::methods;
use crate::vhl::outputs;

use crate::vhl::binding::BindingState;
use crate::vhl::errmsg::errmsg;
use crate::vhl::line_part::LinePart;

use crate::vhl::process_eval_eq_rpn::get_lhs_vars;

pub fn as_method_return(part: &LinePart, line: &str) -> bool {
    let mut next: LinePart;
    let method_part: LinePart;
    let ln_no: u64 = part.ln_no;

    let lhs_vars = match get_lhs_vars(line, part.ln_no) {
        Some(vars) => vars,
        None => return true,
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
            "=" => {}
            _ => {
                errmsg(
                    part.ln_no,
                    &format!(
                        "Eval RPN with fn returns only supports `=`, not `{}`.",
                        next.next
                    ),
                );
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
            errmsg(
                method_part.ln_no,
                &format!("Unable to get method name from method call."),
            );
            return true;
        }
    };
    let retval_base: String = match methods::get_retvar_base_str(&method_part) {
        Some(b) => b,
        None => {
            errmsg(
                method_part.ln_no,
                &format!("Unable to get method retval_basename from method call."),
            );
            return true;
        }
    };

    // Make sure that there are enough return values on the LHS
    match methods::get_required_rets_count(&method_part) {
        Some(provided_rets_count) => {
            if req_rets != provided_rets_count.into() {
                errmsg(
                    method_part.ln_no,
                    &format!(
                        "EVAL: Expecting {} return value(s); method `{}` returns {}.",
                        req_rets, method_name, provided_rets_count
                    ),
                );
                return true;
            }
        }
        None => {
            errmsg(
                method_part.ln_no,
                &format!(
                    "EVAL: Failed to determine return vars for Method `{}`.",
                    method_name
                ),
            );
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
            "char" | "u8" => 1,
            "u16" | "ptr" => 2,
            "u24" => 3,
            _ => {
                errmsg(
                    part.ln_no,
                    &format!(
                        "EVAL: Unsupported vartype `{}` in LHS of return.",
                        lhsvar_type
                    ),
                );
                return true;
            }
        };

        // get the types of the return values from the function
        let mut ret_type = methods::get_ret_type_by_pos(&method_part, retvar_pos).unwrap();

        let mut stype_suffix: String = "".to_string();
        if ret_type == "*" {
            match methods::get_star_type_by_pos(startype_pos) {
                Some(stype) => {
                    ret_type = stype.clone();
                    stype_suffix = format!("_{stype}");
                    startype_pos += 1;
                }
                None => {
                    errmsg(
                        part.ln_no,
                        &format!("EVAL: Not enough `*` types loaded into methods STAR_TYPES."),
                    );
                    return true;
                }
            }
        }

        let var_is_mut: bool = outputs::get_var_is_mut(&lhsvar_name).unwrap();
        let var_state: BindingState = outputs::get_var_state(&lhsvar_name).unwrap();
        if var_state.defined && !var_is_mut {
            errmsg(
                part.ln_no,
                &format!(
                    "Cannot reassign the value of immutable variable `{}`.",
                    lhsvar_name
                ),
            );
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
                outputs::lines_main_push(&format!(
                    "    equals__u8_u8 .{} .{}__ret_{}{}",
                    lhsvar_name, retval_base, retvar_pos, stype_suffix
                ));
            } else if req_elem_sz == 2 {
                outputs::lines_main_push(&format!(
                    "    equals__u16_u8 .{} .{}__ret_{}{}",
                    lhsvar_name, retval_base, retvar_pos, stype_suffix
                ));
            } else if req_elem_sz == 3 {
                outputs::lines_main_push(&format!(
                    "    equals__u24_u8 .{} .{}__ret_{}{}",
                    lhsvar_name, retval_base, retvar_pos, stype_suffix
                ));
            } else {
                errmsg(
                    part.ln_no,
                    &format!(
                        "EVAL of element size `{}` not currently supported.",
                        req_elem_sz
                    ),
                );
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
                outputs::lines_main_push(&format!(
                    "    equals__u16_u16 .{} .{}__ret_{}{}",
                    lhsvar_name, retval_base, retvar_pos, stype_suffix
                ));
            } else if req_elem_sz == 3 {
                outputs::lines_main_push(&format!(
                    "    equals__u24_u16 .{} .{}__ret_{}{}",
                    lhsvar_name, retval_base, retvar_pos, stype_suffix
                ));
            } else {
                errmsg(
                    part.ln_no,
                    &format!(
                        "EVAL of element size `{}` not currently supported.",
                        req_elem_sz
                    ),
                );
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
                outputs::lines_main_push(&format!(
                    "    equals__u24_u24 .{} .{}__ret_{}{}",
                    lhsvar_name, retval_base, retvar_pos, stype_suffix
                ));
            } else {
                errmsg(
                    part.ln_no,
                    &format!(
                        "EVAL of element size `{}` not currently supported.",
                        req_elem_sz
                    ),
                );
                return true;
            }
        } else {
            errmsg(
                part.ln_no,
                &format!(
                    "Unhandled vartype `{}` for return value {}.",
                    ret_type, retvar_pos
                ),
            );
            return true;
        }
        retvar_pos += 1;
    }

    outputs::lines_main_push("");

    return false;
}
