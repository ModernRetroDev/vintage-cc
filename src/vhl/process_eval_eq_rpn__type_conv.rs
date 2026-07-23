use crate::vhl::outputs;

use crate::vhl::binding::BindingState;
use crate::vhl::errmsg::errmsg;
use crate::vhl::evalpart;
use crate::vhl::line_part;
use crate::vhl::line_part::LinePart;

use crate::vhl::process_eval_eq_rpn::get_lhs_vars;


fn check_set_bind_def(varname: &str, ln_no: u64) -> bool {
    let var_is_mut: bool = outputs::get_var_is_mut(&varname).unwrap();
    let var_state: BindingState = outputs::get_var_state(&varname).unwrap();
    if var_state.defined && !var_is_mut {
        errmsg(ln_no, &format!(
            "Cannot reassign the value of immutable variable `{}`.",
            varname));
        return true;
    }

    outputs::push_var_bind_event(&varname, ln_no, "def");
    return false;
}

pub fn as_type_conversion(part: &LinePart, line: &str) -> bool {
    let mut next:       LinePart;
    let     ln_no:      u64 = part.ln_no;
    let     as_pt:      LinePart;
    let     convar_pt:  LinePart;
    let     type_to_pt: LinePart;
    let     convar:      String;
    let     type_to:     String;
    let     lhsvar_name: String;

    let lhs_vars = match get_lhs_vars(line, ln_no) {
        Some(vars) => { vars },
        None => { return true }
    };
    let req_rets = lhs_vars.len();
    if req_rets > 1 {
        errmsg(ln_no,
            "Type conversions return only a single value; not multiple.");
        return true;
    }
    lhsvar_name = lhs_vars[0].clone();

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
                errmsg(ln_no, &format!(
                    "Type conversions can only be used with an `=`, not `{}`.",
                    next.next));
                return true;
            }
        }
        break;
    }

    //------------------------------------------------------------------------//
    // Check for a valid line terminator. `;/?`                               //
    //------------------------------------------------------------------------//
    let ln_term: String = match line_part::get_line_terminator(line) {
        Some(t) => t,
        None    => {
            errmsg(part.ln_no, &format!(
                "This statement may-fail; must end with a `?-type` terminator."));
            return true;
        }
    };

    //------------------------------------------------------------------------//
    // Type conversions may fail; so make sure the correct term is used.      //
    //------------------------------------------------------------------------//
    if !ln_term.starts_with("?") {
        errmsg(part.ln_no, &format!(
            "This statement may-fail; must use a `?-type` terminator."));
        return true;
    }
    match &ln_term[..] {
        "?" => {},
        "?^" => {},
        "?!" | "?!,1" => {
            outputs::set_on_fail_terminate(1);
        },
        "?!,2" => {
            outputs::set_on_fail_terminate(2);
        },
        "?!,3" => {
            outputs::set_on_fail_terminate(3);
        },
        "?!,4" => {
            outputs::set_on_fail_terminate(4);
        },
        "?!,5" => {
            outputs::set_on_fail_terminate(5);
        },
        "?!,6" => {
            outputs::set_on_fail_terminate(6);
        },
        "?!,7" => {
            outputs::set_on_fail_terminate(7);
        },
        "?!,8" => {
            outputs::set_on_fail_terminate(8);
        },
        "?!,9" => {
            outputs::set_on_fail_terminate(9);
        },
        _ => {
            println!("ln:{}; Unhandled may-fail terminator `{}`",
                part.ln_no, ln_term);
            return true;
        }
    }


    let trimmed: String = line.trim().to_string();
    outputs::lines_main_push(&format!("    # {}", trimmed));

    convar_pt  = next.get_next();
    as_pt      = convar_pt.get_next();
    type_to_pt = as_pt.get_next();

    convar  = convar_pt.next.clone();
    type_to = match type_to_pt.next.find('?') {
        Some(stop_ind) => {
            type_to_pt.next[..stop_ind].to_string()
        },
        None => {
            type_to_pt.next.clone()
        }
    };

    let lhsvar_type = match outputs::get_vartype(&lhsvar_name) {
        Some(vtype) => {
            vtype.to_string()
        },
        None => {
            errmsg(ln_no, &format!(
                "Cannot store values to undeclared variable `{}`.",
                lhsvar_name));
            return true;

        }
    };
    let rhsvar_type: String = outputs::get_vartype(&convar).unwrap();

    // println!("[{}] converting `{}` ({}) into ({}) for `{}` ({})",
    //     ln_no, convar, rhsvar_type, type_to, lhsvar_name, lhsvar_type);

    //------------------------------------------------------------------------//
    // Make sure what we are converting to is a supported type.               //
    //------------------------------------------------------------------------//
    match &type_to[..] {
        "bool" |
        "char" |
        "u8"   |
        "u16"  |
        "u24"  |
        "ptr"  |
        "i8"   |
        "i16"  |
        "i24"  => {},
        _      => {
            errmsg(ln_no, &format!(
                "Unsupported type `{}` in type conversion.",
                type_to));
            return true;
        }
    }

    //------------------------------------------------------------------------//
    // Make sure what we are converting to matches the LHS variable.          //
    //------------------------------------------------------------------------//
    if type_to != lhsvar_type {
        errmsg(part.ln_no, &format!(
            "Expected type conversion to `{}`; got `{}`.",
            lhsvar_type, type_to));
        return true;
    }


    if evalpart::check(ln_no, &convar) {
        return true;
    }

    if check_set_bind_def(&lhsvar_name, ln_no) {
        return true;
    }

    // we will need a `._error` var if doing a type conversion
    outputs::set_error_in_active_fn();

    match (&rhsvar_type[..], &lhsvar_type[..]) {
        //--------------------------------------------------------------------//
        ("u8",  "i8")  |
        ("u8",  "i16") |
        ("u8",  "i24") |
        ("u16", "i8")  |
        ("u16", "i16") |
        ("u16", "i24") |
        ("u24", "i8")  |
        ("u24", "i16") |
        ("u24", "i24") |
        //--------------------------------------------------------------------//
        ("i8",  "u8")  |
        ("i8",  "u16") |
        ("i8",  "u24") |
        ("i16", "u8")  |
        ("i16", "u16") |
        ("i16", "u24") |
        ("i24", "u8")  |
        ("i24", "u16") |
        ("i24", "u24") => {
            outputs::lines_main_push(&format!("    typeconv__{}_{} .{} .{}", 
                rhsvar_type, lhsvar_type, lhsvar_name, convar));
        },
        //--------------------------------------------------------------------//
        _ => {
            errmsg(part.ln_no, &format!(
                "Unsupported type conversion (from `{}` to `{}`).",
                rhsvar_type, lhsvar_type));
            return true;
        },
    }

    outputs::lines_main_push("");

    return false;
}