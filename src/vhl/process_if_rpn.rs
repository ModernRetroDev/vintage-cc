use crate::vhl::evalpart;
use crate::vhl::fn_args;

use crate::vhl::errmsg::errmsg;
use crate::vhl::line_part::LinePart;

use crate::vhl::process_if_rpn__int::as_int_eval_if;
use crate::vhl::process_if_rpn__uint::as_uint_eval_if;
use crate::vhl::process_if_rpn__fn::as_fn_call_return;
use crate::vhl::process_if_rpn__method::as_method_return;



fn get_eval_type(part: &LinePart) -> Option<String> {
    let     first: LinePart;
    let     ln_no: u64 = part.ln_no;
    let     if_part: LinePart;
    let mut next: LinePart;
    let mut eparts: Vec<String> = vec!();
    let mut has_signed: bool = false;
    let mut has_unsigned: bool = false;
    let mut has_indeterminate: bool = false;

    if part.next == "if" {
        if_part = part.clone();
    } else if part.next == "}" {
        next = part.get_next();
        if next.next != "else" {
            errmsg(ln_no, &format!(
                "Unexpected input `{}` within eval.", next.next));
            return None;        
        }
        next = next.get_next();
        if next.next != "if" {
            errmsg(ln_no, &format!(
                "Unexpected input `{}` within eval.", next.next));
            return None;        
        }
        if_part = next.clone();
    } else {
        errmsg(ln_no, &format!(
            "Unexpected input `{}` within eval.", part.next));
        return None;        
    }

    first = if_part.get_next();

    //------------------------------------------------------------------------//
    // Check first for function calls / method calls.                         //
    //------------------------------------------------------------------------//
    if evalpart::is_fn_call(&first) {
        return Some("fn_call_return".to_string());
    } else if evalpart::is_method(&first) {
        return Some("method_return".to_string());
    }

    //------------------------------------------------------------------------//
    // Otherwise; attempt to identify if this is an int or uint eval.         //
    //------------------------------------------------------------------------//
    next = if_part.clone();
    loop {
        next = next.get_next();
        match &next.next[..] {
            ""  |
            "{" => {
                break;
            }
            _ => {
                if evalpart::is_compare_op(&next.next) {
                    continue;
                }
                // println!("Pushing `{}`!!!", next.next);
                eparts.push(next.next.clone());
            },
        }
        // println!("next:next = `{}`, .rem = `{}`", next.next, next.rem);
    }

    for epart in eparts {
        // println!(" * `{}`", epart);
        match evalpart::get_basetype(part.ln_no, &epart, true) {
            Some(btype) => {
                match &btype[..] {
                    "char" |
                    "u8"   |
                    "u16"  |
                    "u24"  |
                    "ptr"  => { has_unsigned = true; },
                    "i8"   |
                    "i16"  |
                    "i24"  => { has_signed = true; },
                    _      => {
                        errmsg(ln_no, &format!(
                            "Unsupported vartype for `{}` in eval.",
                            epart));
                        return None;
                    }
                }
            },
            None => {
                //------------------------------------------------------------//
                // This must not have been a variable; check if something may //
                // be signed; but not unsigned.                               //
                //------------------------------------------------------------//
                let u24_okay: bool = 
                    fn_args::get_u24_value_str(ln_no, &epart, false).is_some();
                let i24_okay: bool = 
                    fn_args::get_i24_value_str(ln_no, &epart, false).is_some();

                if u24_okay && i24_okay {
                    has_indeterminate = true;
                } else if !u24_okay && i24_okay {
                    has_signed = true;
                } else if u24_okay && !i24_okay {
                    has_unsigned = true;
                } else {
                    errmsg(ln_no, &format!(
                        "Unable to determine type for `{}` in eval.",
                        epart));
                    return None;
                }
            }
        }
    }

    if has_signed && has_unsigned {
        errmsg(ln_no, 
            "Comparisons not allowed between signed and unsigned values.");
        return None;
    } else if has_signed {
        return Some("signed_eval_if".to_string());
    } else if has_indeterminate {
        return Some("unsigned_eval_if".to_string());
    } else {
        return Some("unsigned_eval_if".to_string());
    }
}


pub fn now(part: LinePart, line: &str) -> bool {
    let ln_no: u64 = part.ln_no;

    let eval_type = match get_eval_type(&part) {
        Some(t) => { t },
        None => { return true; },
    };

    match &eval_type[..] {
        "unsigned_eval_if" => {
            return as_uint_eval_if(part, line);
        },
        "signed_eval_if" => {
            return as_int_eval_if(part, line);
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
