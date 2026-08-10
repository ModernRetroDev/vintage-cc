use crate::vhl::check;
use crate::vhl::evalpart;
use crate::vhl::fn_args;
use crate::vhl::outputs;

use crate::vhl::errmsg::errmsg;
use crate::vhl::line_part::LinePart;

use crate::vhl::process_while_rpn__fn::as_while_fn_call_return;
use crate::vhl::process_while_rpn__int::as_while_int_eval;
use crate::vhl::process_while_rpn__method::as_while_method_return;
use crate::vhl::process_while_rpn__uint::as_while_uint_eval;

pub fn as_quick_bool_eval_if(part: LinePart, _line: &str) -> bool {
    let next: LinePart;
    let lbl_part: LinePart;
    let epart: LinePart;
    let loop_label: Option<String>;

    epart = part.get_next();
    next = epart.get_next();
    lbl_part = next.get_next();

    if lbl_part.next == "" {
        loop_label = None;
    } else {
        let mut label_str: String = next.next.trim().to_string();
        label_str = label_str.trim().to_string();

        if !check::loop_label_is_valid(&label_str, part.ln_no, true) {
            return true;
        }
        label_str = label_str[..label_str.len() - 1].to_string();

        if outputs::blktypes_has_named_loop(&label_str) {
            errmsg(
                part.ln_no,
                &format!(
                    "Cannot name this loop `{}` is this loop name is already active.",
                    label_str
                ),
            );
            return true;
        }
        loop_label = Some(label_str);
    }

    let epart0: String = epart.next.clone();

    let epart_is_ref: bool = epart0.starts_with("@");
    let epart = match epart_is_ref {
        true => &epart0[1..],
        false => &epart0,
    };

    if evalpart::check(part.ln_no, epart) {
        return true;
    }

    let resolved: String;
    if epart == "true" {
        resolved = "1".to_string();
    } else if epart == "false" {
        resolved = "0".to_string();
    } else {
        resolved = match fn_args::resolve_varname(part.ln_no, epart) {
            Some(vname) => format!(".{}", vname),
            None => {
                errmsg(
                    part.ln_no,
                    &format!("Unable to resolve variable name for {}.", epart),
                );
                return true;
            }
        };
    }

    match &loop_label {
        Some(label) => {
            outputs::blktypes_push(&format!("loop:{}", label));
        }
        None => {
            outputs::blktypes_push("loop");
        }
    }

    outputs::lines_main_push(&format!("    # while {}", part.rem));
    outputs::lines_main_push("    loop");

    outputs::lines_main_push(&format!("    ifnot {}", resolved));
    outputs::lines_main_push("        break");
    outputs::lines_main_push("    endif");
    outputs::lines_main_push("");

    match loop_label {
        Some(label) => {
            outputs::push_bind_event(part.ln_no, &format!("whileloop:{}", label));
        }
        None => {
            outputs::push_bind_event(part.ln_no, "whileloop");
        }
    }

    return false;
}

pub fn as_quick_bool_eval_ifnot(part: LinePart, _line: &str) -> bool {
    let mut next: LinePart;
    let lbl_part: LinePart;
    let epart: LinePart;
    let loop_label: Option<String>;

    epart = part.get_next();
    next = epart.get_next();
    next = next.get_next();
    lbl_part = next.get_next();

    if lbl_part.next == "" {
        loop_label = None;
    } else {
        let mut label_str: String = next.next.trim().to_string();
        label_str = label_str.trim().to_string();

        if !check::loop_label_is_valid(&label_str, part.ln_no, true) {
            return true;
        }
        label_str = label_str[..label_str.len() - 1].to_string();

        if outputs::blktypes_has_named_loop(&label_str) {
            errmsg(
                part.ln_no,
                &format!(
                    "Cannot name this loop `{}` is this loop name is already active.",
                    label_str
                ),
            );
            return true;
        }
        loop_label = Some(label_str);
    }

    let epart0: String = epart.next.clone();

    let epart_is_ref: bool = epart0.starts_with("@");
    let epart = match epart_is_ref {
        true => &epart0[1..],
        false => &epart0,
    };

    if evalpart::check(part.ln_no, epart) {
        return true;
    }

    let resolved: String;
    if epart == "true" {
        resolved = "1".to_string();
    } else if epart == "false" {
        resolved = "0".to_string();
    } else {
        resolved = match fn_args::resolve_varname(part.ln_no, epart) {
            Some(vname) => format!(".{}", vname),
            None => {
                errmsg(
                    part.ln_no,
                    &format!("Unable to resolve variable name for {}.", epart),
                );
                return true;
            }
        };
    }

    match &loop_label {
        Some(label) => {
            outputs::blktypes_push(&format!("loop:{}", label));
        }
        None => {
            outputs::blktypes_push("loop");
        }
    }

    outputs::lines_main_push(&format!("    # while {}", part.rem));
    outputs::lines_main_push("    loop");

    outputs::lines_main_push(&format!("    if {}", resolved));
    outputs::lines_main_push("        break");
    outputs::lines_main_push("    endif");
    outputs::lines_main_push("");

    match loop_label {
        Some(label) => {
            outputs::push_bind_event(part.ln_no, &format!("whileloop:{}", label));
        }
        None => {
            outputs::push_bind_event(part.ln_no, "whileloop");
        }
    }

    return false;
}

fn get_eval_type(part: &LinePart) -> Option<String> {
    let first: LinePart;
    let ln_no: u64 = part.ln_no;
    let mut next: LinePart;
    let mut eparts: Vec<String> = vec![];
    let mut has_signed: bool = false;
    let mut has_unsigned: bool = false;
    let mut has_indeterminate: bool = false;

    if part.next != "while" {
        errmsg(
            ln_no,
            &format!("Unexpected input `{}` within eval.", part.next),
        );
        return None;
    }

    first = part.get_next();

    //------------------------------------------------------------------------//
    // Check first for function calls / method calls.                         //
    //------------------------------------------------------------------------//
    if evalpart::is_fn_call(&first) {
        return Some("fn_call_return".to_string());
    } else if evalpart::is_method(&first) {
        return Some("method_return".to_string());
    } else {
        //--------------------------------------------------------------------//
        // Check if this is a direct bool evaluation                          //
        //--------------------------------------------------------------------//
        match &first.next[..] {
            "false" | "true" => {
                let followup = first.get_next();
                if followup.next == "!" {
                    let open_paren: &str = &followup.get_next().next;
                    if open_paren != "{" {
                        errmsg(
                            ln_no,
                            &format!("Unexpected input `{}` following `!`.", open_paren),
                        );
                        return None;
                    }

                    return Some("quick_bool_eval_ifnot".to_string());
                }
                let open_paren: &str = &first.get_next().next;
                if open_paren != "{" {
                    errmsg(
                        ln_no,
                        &format!(
                            "Unexpected input `{}` following `{}`.",
                            open_paren, &first.next
                        ),
                    );
                    return None;
                }
                return Some("quick_bool_eval_if".to_string());
            }
            _ => {}
        }
        match evalpart::get_basetype(part.ln_no, &first.next, true) {
            Some(etype) => {
                if etype == "bool" {
                    let followup = first.get_next();
                    if followup.next == "!" {
                        let open_paren: &str = &followup.get_next().next;
                        if open_paren != "{" {
                            errmsg(
                                ln_no,
                                &format!("Unexpected input `{}` following `!`.", open_paren),
                            );
                            return None;
                        }

                        return Some("quick_bool_eval_ifnot".to_string());
                    }
                    let open_paren: &str = &first.get_next().next;
                    if open_paren != "{" {
                        errmsg(
                            ln_no,
                            &format!(
                                "Unexpected input `{}` following `{}`.",
                                open_paren, &first.next
                            ),
                        );
                        return None;
                    }
                    return Some("quick_bool_eval_if".to_string());
                }
            }
            None => {}
        }
    }

    //------------------------------------------------------------------------//
    // Otherwise; attempt to identify if this is an int or uint eval.         //
    //------------------------------------------------------------------------//
    next = part.clone();
    loop {
        next = next.get_next();
        match &next.next[..] {
            "" | "{" => {
                break;
            }
            _ => {
                if evalpart::is_compare_op(&next.next) {
                    continue;
                }
                // println!("Pushing `{}`!!!", next.next);
                eparts.push(next.next.clone());
            }
        }
        // println!("next:next = `{}`, .rem = `{}`", next.next, next.rem);
    }

    for epart in eparts {
        // println!(" * `{}`", epart);
        match evalpart::get_basetype(part.ln_no, &epart, true) {
            Some(btype) => match &btype[..] {
                "char" | "u8" | "u16" | "u24" | "ptr" => {
                    has_unsigned = true;
                }
                "i8" | "i16" | "i24" => {
                    has_signed = true;
                }
                _ => {
                    errmsg(
                        ln_no,
                        &format!("Unsupported vartype for `{}` in eval.", epart),
                    );
                    return None;
                }
            },
            None => {
                //------------------------------------------------------------//
                // This must not have been a variable; check if something may //
                // be signed; but not unsigned.                               //
                //------------------------------------------------------------//
                let u24_okay: bool = fn_args::get_u24_value_str(ln_no, &epart, false).is_some();
                let i24_okay: bool = fn_args::get_i24_value_str(ln_no, &epart, false).is_some();

                if u24_okay && i24_okay {
                    has_indeterminate = true;
                } else if !u24_okay && i24_okay {
                    has_signed = true;
                } else if u24_okay && !i24_okay {
                    has_unsigned = true;
                } else {
                    errmsg(
                        ln_no,
                        &format!("Unable to determine type for `{}` in eval.", epart),
                    );
                    return None;
                }
            }
        }
    }

    if has_signed && has_unsigned {
        errmsg(
            ln_no,
            "Comparisons not allowed between signed and unsigned values.",
        );
        return None;
    } else if has_signed {
        return Some("signed_eval".to_string());
    } else if has_indeterminate {
        return Some("unsigned_eval".to_string());
    } else {
        return Some("unsigned_eval".to_string());
    }
}

pub fn now(part: LinePart, line: &str) -> bool {
    let ln_no: u64 = part.ln_no;

    let eval_type = match get_eval_type(&part) {
        Some(t) => t,
        None => {
            return true;
        }
    };

    match &eval_type[..] {
        "quick_bool_eval_if" => {
            return as_quick_bool_eval_if(part, line);
        }
        "quick_bool_eval_ifnot" => {
            return as_quick_bool_eval_ifnot(part, line);
        }
        "unsigned_eval" => {
            return as_while_uint_eval(part, line);
        }
        "signed_eval" => {
            return as_while_int_eval(part, line);
        }
        "fn_call_return" => {
            return as_while_fn_call_return(&part, line);
        }
        "method_return" => {
            return as_while_method_return(&part, line);
        }
        _ => {
            errmsg(ln_no, &format!("Unhandled eval type `{eval_type}`."));
            return true;
        }
    }
}
