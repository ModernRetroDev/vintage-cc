use crate::vhl::evalpart;
use crate::vhl::fn_args;

use crate::vhl::errmsg::errmsg;
use crate::vhl::line_part::LinePart;

use crate::vhl::process_while_rpn__int::as_while_int_eval;
use crate::vhl::process_while_rpn__uint::as_while_uint_eval;
use crate::vhl::process_while_rpn__fn::as_while_fn_call_return;
use crate::vhl::process_while_rpn__method::as_while_method_return;


fn get_eval_type(part: &LinePart) -> Option<String> {
    let     first: LinePart;
    let     ln_no: u64 = part.ln_no;
    let mut next: LinePart;
    let mut eparts: Vec<String> = vec!();
    let mut has_signed: bool = false;
    let mut has_unsigned: bool = false;
    let mut has_indeterminate: bool = false;

    if part.next != "while" {
        errmsg(ln_no, &format!(
            "Unexpected input `{}` within eval.", part.next));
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
    }

    //------------------------------------------------------------------------//
    // Otherwise; attempt to identify if this is an int or uint eval.         //
    //------------------------------------------------------------------------//
    next = part.clone();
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
        Some(t) => { t },
        None => { return true; },
    };

    match &eval_type[..] {
        "unsigned_eval" => {
            return as_while_uint_eval(part, line);
        },
        "signed_eval" => {
            return as_while_int_eval(part, line);
        },
        "fn_call_return" => {
            return as_while_fn_call_return(&part, line);
        },
        "method_return" => {
            return as_while_method_return(&part, line);
        },
        _ => {
            errmsg(ln_no, &format!(
                "Unhandled eval type `{eval_type}`."));
            return true;
        }
    }
}