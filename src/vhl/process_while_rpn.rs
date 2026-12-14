use crate::vhl::check;
use crate::vhl::evalpart;
use crate::vhl::fn_args;
use crate::vhl::outputs;

use crate::vhl::errmsg::errmsg;
use crate::vhl::errmsg::VError;
use crate::vhl::line_part::LinePart;

use crate::vhl::process_while_rpn__fn::as_while_fn_call_return;
use crate::vhl::process_while_rpn__int::as_while_int_eval;
use crate::vhl::process_while_rpn__method::as_while_method_return;
use crate::vhl::process_while_rpn__uint::as_while_uint_eval;

pub fn as_quick_bool_eval_if(part: LinePart, _line: &str) -> Result<(), VError> {
    let next: LinePart;
    let lbl_part: LinePart;
    let epart: LinePart;
    let loop_label: Option<String>;

    epart = part.get_next()?;
    next = epart.get_next()?;
    lbl_part = next.get_next()?;

    if lbl_part.next == "" {
        loop_label = None;
    } else {
        let mut label_str: String = next.next.trim().to_string();
        label_str = label_str.trim().to_string();

        check::loop_label_is_valid(&label_str, part.ln_no, true)?;

        label_str = label_str[..label_str.len() - 1].to_string();

        if outputs::blktypes_has_named_loop(&label_str) {
            return errmsg(
                part.ln_no,
                &format!(
                    "Cannot name this loop `{}` is this loop name is already active.",
                    label_str
                ),
            );
        }
        loop_label = Some(label_str);
    }

    let epart0: String = epart.next.clone();

    let epart_is_ref: bool = epart0.starts_with("@");
    let epart = match epart_is_ref {
        true => &epart0[1..],
        false => &epart0,
    };

    evalpart::check(part.ln_no, epart)?;

    let resolved: String;
    if epart == "true" {
        resolved = "1".to_string();
    } else if epart == "false" {
        resolved = "0".to_string();
    } else {
        resolved = fn_args::resolve_varname(epart);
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

    return Ok(());
}

pub fn as_quick_bool_eval_ifnot(part: LinePart, _line: &str) -> Result<(), VError> {
    let mut next: LinePart;
    let lbl_part: LinePart;
    let epart: LinePart;
    let loop_label: Option<String>;

    epart = part.get_next()?;
    next = epart.get_next()?;
    next = next.get_next()?;
    lbl_part = next.get_next()?;

    if lbl_part.next == "" {
        loop_label = None;
    } else {
        let mut label_str: String = next.next.trim().to_string();
        label_str = label_str.trim().to_string();

        check::loop_label_is_valid(&label_str, part.ln_no, true)?;

        label_str = label_str[..label_str.len() - 1].to_string();

        if outputs::blktypes_has_named_loop(&label_str) {
            return errmsg(
                part.ln_no,
                &format!(
                    "Cannot name this loop `{}` is this loop name is already active.",
                    label_str
                ),
            );
        }
        loop_label = Some(label_str);
    }

    let epart0: String = epart.next.clone();

    let epart_is_ref: bool = epart0.starts_with("@");
    let epart = match epart_is_ref {
        true => &epart0[1..],
        false => &epart0,
    };

    evalpart::check(part.ln_no, epart)?;

    let resolved: String;
    if epart == "true" {
        resolved = "1".to_string();
    } else if epart == "false" {
        resolved = "0".to_string();
    } else {
        resolved = fn_args::resolve_varname(epart);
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

    return Ok(());
}

fn get_eval_type(part: &LinePart) -> Result<String, VError> {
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
        )?;
    }

    first = part.get_next()?;

    //------------------------------------------------------------------------//
    // Check first for function calls / method calls.                         //
    //------------------------------------------------------------------------//
    if evalpart::is_fn_call(&first) {
        return Ok("fn_call_return".to_string());
    } else if evalpart::is_method(&first, true) {
        return Ok("method_return".to_string());
    } else {
        //--------------------------------------------------------------------//
        // Check if this is a direct bool evaluation                          //
        //--------------------------------------------------------------------//
        match &first.next[..] {
            "false" | "true" => {
                let followup: LinePart = first.get_next()?;
                if followup.next == "!" {
                    let open_paren: &str = &followup.get_next()?.next;
                    if open_paren != "{" {
                        errmsg(
                            ln_no,
                            &format!("Unexpected input `{}` following `!`.", open_paren),
                        )?;
                    }

                    return Ok("quick_bool_eval_ifnot".to_string());
                }
                let open_paren: &str = &first.get_next()?.next;
                if open_paren != "{" {
                    errmsg(
                        ln_no,
                        &format!(
                            "Unexpected input `{}` following `{}`.",
                            open_paren, &first.next
                        ),
                    )?;
                }
                return Ok("quick_bool_eval_if".to_string());
            }
            _ => {}
        }
        match evalpart::get_basetype(part.ln_no, &first.next, true, false) {
            Ok(etype) => {
                if etype == "bool" {
                    let followup: LinePart = first.get_next()?;
                    if followup.next == "!" {
                        let open_paren: &str = &followup.get_next()?.next;
                        if open_paren != "{" {
                            errmsg(
                                ln_no,
                                &format!("Unexpected input `{}` following `!`.", open_paren),
                            )?;
                        }

                        return Ok("quick_bool_eval_ifnot".to_string());
                    }
                    let open_paren: &str = &first.get_next()?.next;
                    if open_paren != "{" {
                        errmsg(
                            ln_no,
                            &format!(
                                "Unexpected input `{}` following `{}`.",
                                open_paren, &first.next
                            ),
                        )?;
                    }
                    return Ok("quick_bool_eval_if".to_string());
                }
            }
            Err(_) => {}
        }
    }

    //------------------------------------------------------------------------//
    // Otherwise; attempt to identify if this is an int or uint eval.         //
    //------------------------------------------------------------------------//
    next = part.clone();
    loop {
        next = next.get_next()?;
        match &next.next[..] {
            "" | "{" => {
                break;
            }
            _ => {
                if evalpart::is_compare_op(&next.next) {
                    continue;
                }
                eparts.push(next.next.clone());
            }
        }
    }

    for epart in eparts {
        // println!(" * `{}`", epart);
        match evalpart::get_basetype(part.ln_no, &epart, true, true) {
            Ok(btype) => match &btype[..] {
                "char" | "u8" | "u16" | "u24" | "ptr" => {
                    has_unsigned = true;
                }
                "i8" | "i16" | "i24" | "i8:ptr" | "i16:ptr" | "i24:ptr" => {
                    has_signed = true;
                }
                _ => {
                    errmsg(
                        ln_no,
                        &format!("Unsupported vartype for `{}` in eval.", epart),
                    )?;
                }
            },
            Err(_) => {
                //------------------------------------------------------------//
                // This must not have been a variable; check if something may //
                // be signed; but not unsigned.                               //
                //------------------------------------------------------------//
                let u24_okay = fn_args::is_type_u24(ln_no, &epart, false);
                let i24_okay = fn_args::is_type_i24(ln_no, &epart, false);

                if u24_okay && i24_okay {
                    has_indeterminate = true;
                } else if !u24_okay && i24_okay {
                    has_signed = true;
                } else if u24_okay && !i24_okay {
                    has_unsigned = true;
                } else {
                    check::is_unincluded_global(ln_no, &epart)?;

                    errmsg(
                        ln_no,
                        &format!("Unable to determine type for `{}` in eval.", epart),
                    )?;
                }
            }
        }
    }

    if has_signed && has_unsigned {
        errmsg(
            ln_no,
            "Comparisons not allowed between signed and unsigned values.",
        )?;
        return Err(VError::Handled);
    } else if has_signed {
        return Ok("signed_eval".to_string());
    } else if has_indeterminate {
        return Ok("unsigned_eval".to_string());
    } else {
        return Ok("unsigned_eval".to_string());
    }
}

pub fn now(part: LinePart, line: &str) -> Result<(), VError> {
    let ln_no: u64 = part.ln_no;

    let eval_type = get_eval_type(&part)?;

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
            return errmsg(ln_no, &format!("Unhandled eval type `{eval_type}`."));
        }
    }
}
