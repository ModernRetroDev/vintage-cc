use crate::vll::get;
use crate::vll::outputs;
use crate::vll::str_literals;

use crate::vll::line_part::LinePart;

use crate::vll::errmsg::errmsg;
use crate::vll::errmsg::VError;

fn as_now(part: LinePart) -> Result<(), VError> {
    let part_rem: String = part.rem.clone();
    let fname_part = part.get_next();
    let fname = fname_part.next.clone();
    let resolved_arg_fname: String;
    //
    let ln_no_part: LinePart;
    let ln_no_str: String;
    //
    let errmsg_part: LinePart;
    let errmsg_txt: String;
    let resolved_arg_errmsg: String;

    if fname_part.is_varname() {
        // we are referencing a variable... resolve name
        resolved_arg_fname = get::var_fullname(&fname);
        ln_no_part = fname_part.get_next();
    } else {
        // else; we need to make and store this str8 data
        match str_literals::resolve_str8(part) {
            Some((res, _, rem_part)) => {
                resolved_arg_fname = res;
                ln_no_part = rem_part;
            }
            None => return Err(VError::Handled),
        }
    }

    ln_no_str = ln_no_part.next.to_string();

    errmsg_part = ln_no_part.get_next();
    errmsg_txt = errmsg_part.next.clone();
    if errmsg_part.is_varname() {
        // we are referencing a variable... resolve name
        resolved_arg_errmsg = get::var_fullname(&errmsg_txt);
    } else {
        // else; we need to make and store this str8 data
        match str_literals::resolve_str8(ln_no_part) {
            Some((res, _, _)) => {
                resolved_arg_errmsg = res;
            }
            None => return Err(VError::Handled),
        }
    }

    let terminate_res = get::terminate_fullname();

    outputs::mainfn_append(&format!("   ; panic__now {}", &part_rem));
    outputs::mainfn_append("   lda #1");
    outputs::mainfn_append(&format!("   sta {}", terminate_res));
    // set arg 0 : srcfile
    outputs::mainfn_append(&format!("   lda {}", resolved_arg_fname));
    outputs::mainfn_append("   sta ptr___traceback_start___arg_0__srcfile");
    outputs::mainfn_append(&format!("   lda {}+1", resolved_arg_fname));
    outputs::mainfn_append("   sta ptr___traceback_start___arg_0__srcfile+1");
    // set arg 1 : ln_no
    outputs::mainfn_append(&format!("   lda #<{}", ln_no_str));
    outputs::mainfn_append("   sta var___traceback_start___arg_1__ln_no");
    outputs::mainfn_append(&format!("   lda #>{}", ln_no_str));
    outputs::mainfn_append("   sta var___traceback_start___arg_1__ln_no+1");
    // set arg 2 : errmsg
    outputs::mainfn_append(&format!("   lda {}", resolved_arg_errmsg));
    outputs::mainfn_append("   sta ptr___traceback_start___arg_2__errmsg");
    outputs::mainfn_append(&format!("   lda {}+1", resolved_arg_errmsg));
    outputs::mainfn_append("   sta ptr___traceback_start___arg_2__errmsg+1");
    //
    outputs::mainfn_append("   jsr fn__traceback_start");
    outputs::mainfn_append("   rts");
    outputs::mainfn_append("");

    return Ok(());
}

fn as_on_error(part: LinePart) -> Result<(), VError> {
    let errvar = part.get_next().next;
    let errvar_part = part.get_next();
    let resolved_arg_error: String;
    //
    let fname_part = errvar_part.get_next();
    let fname = fname_part.next.clone();
    let resolved_arg_fname: String;
    //
    let ln_no_part: LinePart;
    let ln_no_str: String;
    //
    let errmsg_part: LinePart;
    let errmsg_txt: String;
    let resolved_arg_errmsg: String;

    if !errvar_part.is_varname() {
        return errmsg(
            part.ln_no,
            &format!(
                "Expected `error` as a variable; got `{}` instead.",
                part.next
            ),
        );
    }

    resolved_arg_error = get::var_fullname(&errvar);

    if fname_part.is_varname() {
        // we are referencing a variable... resolve name
        resolved_arg_fname = get::var_fullname(&fname);
        ln_no_part = fname_part.get_next();
    } else {
        // else; we need to make and store this str8 data
        match str_literals::resolve_str8(errvar_part) {
            Some((res, _, rem_part)) => {
                resolved_arg_fname = res;
                ln_no_part = rem_part;
            }
            None => return Err(VError::Handled),
        }
    }

    ln_no_str = ln_no_part.next.to_string();

    errmsg_part = ln_no_part.get_next();
    errmsg_txt = errmsg_part.next.clone();
    if errmsg_part.is_varname() {
        // we are referencing a variable... resolve name
        resolved_arg_errmsg = get::var_fullname(&errmsg_txt);
    } else {
        // else; we need to make and store this str8 data
        match str_literals::resolve_str8(ln_no_part) {
            Some((res, _, _)) => {
                resolved_arg_errmsg = res;
            }
            None => return Err(VError::Handled),
        }
    }

    let terminate_res = get::terminate_fullname();

    outputs::mainfn_append(&format!("   ; panic__on_err {}", &part.rem));
    outputs::mainfn_append(&format!("   lda {}", resolved_arg_error));
    outputs::mainfn_append("   cmp #0");
    outputs::mainfn_append("   beq :+");
    outputs::mainfn_append("   lda #1");
    outputs::mainfn_append(&format!("   sta {}", terminate_res));
    // set arg 0 : srcfile
    outputs::mainfn_append(&format!("   lda {}", resolved_arg_fname));
    outputs::mainfn_append("   sta ptr___traceback_start___arg_0__srcfile");
    outputs::mainfn_append(&format!("   lda {}+1", resolved_arg_fname));
    outputs::mainfn_append("   sta ptr___traceback_start___arg_0__srcfile+1");
    // set arg 1 : ln_no
    outputs::mainfn_append(&format!("   lda #<{}", ln_no_str));
    outputs::mainfn_append("   sta var___traceback_start___arg_1__ln_no");
    outputs::mainfn_append(&format!("   lda #>{}", ln_no_str));
    outputs::mainfn_append("   sta var___traceback_start___arg_1__ln_no+1");
    // set arg 2 : errmsg
    outputs::mainfn_append(&format!("   lda {}", resolved_arg_errmsg));
    outputs::mainfn_append("   sta ptr___traceback_start___arg_2__errmsg");
    outputs::mainfn_append(&format!("   lda {}+1", resolved_arg_errmsg));
    outputs::mainfn_append("   sta ptr___traceback_start___arg_2__errmsg+1");
    //
    outputs::mainfn_append("   jsr fn__traceback_start");
    outputs::mainfn_append("   rts");
    outputs::mainfn_append(":");
    outputs::mainfn_append("");

    return Ok(());
}

pub fn now(part: LinePart) -> Result<(), VError> {
    match &part.next[..] {
        "panic__now" => return as_now(part),
        "panic__on_err" => return as_on_error(part),
        _ => {
            return errmsg(
                part.ln_no,
                &format!("Unhandled builtin function variant `{}`.", part.next),
            );
        }
    }
}
