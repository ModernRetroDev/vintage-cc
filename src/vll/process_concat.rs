use crate::vll::builtins;
use crate::vll::get;
use crate::vll::outputs;

use crate::vll::line_part::LinePart;
use crate::vll::str_literals;

use crate::vll::errmsg::errmsg;
use crate::vll::errmsg::VError;

fn as_type_arr8(part: LinePart) -> Result<(), VError> {
    let dst_array = part.get_next().next;
    let dst_array_part = part.get_next();
    let src_array = dst_array_part.get_next().next;
    let src_array_part = dst_array_part.get_next();
    let mut dst_array_res: String;
    let mut src_array_res: String;

    //------------------------------------------------------------------------//
    // Check for input errors.                                                //
    //------------------------------------------------------------------------//
    if !dst_array_part.is_varname() {
        return errmsg(
            part.ln_no,
            &format!("Invalid input. Expected arr8 var; got `{}`", dst_array),
        );
    }

    if !src_array_part.is_varname() {
        return errmsg(
            part.ln_no,
            &format!("Invalid input. Expected arr8 var; got `{}`", src_array),
        );
    }

    //------------------------------------------------------------------------//
    // Extract the array names                                                //
    //------------------------------------------------------------------------//
    dst_array_res = get::var_fullname(&dst_array);

    let dst_array_btype: String = match outputs::get_arr8type(&dst_array_res) {
        Some(btype) => btype,
        None => {
            dst_array_res = get::var_fullname(&dst_array);
            match outputs::get_arr8type(&dst_array_res) {
                Some(btype) => btype,
                None => {
                    return errmsg(
                        part.ln_no,
                        &format!("Expected an arr8 type; got `{}` instead", dst_array),
                    );
                }
            }
        }
    };

    src_array_res = get::arr8_fullname(&src_array);

    let src_array_btype: String = match outputs::get_arr8type(&src_array_res) {
        Some(btype) => btype,
        None => {
            src_array_res = get::var_fullname(&src_array);
            match outputs::get_arr8type(&src_array_res) {
                Some(btype) => btype,
                None => {
                    return errmsg(
                        part.ln_no,
                        &format!("Expected an arr8 type; got `{}` instead", src_array),
                    );
                }
            }
        }
    };

    if dst_array_btype != src_array_btype {
        return errmsg(
            part.ln_no,
            "Concat not allowed for arrays with different basetypes",
        );
    }

    let concat_fn_str: String = match &dst_array_btype[..] {
        "u8" | "char" => {
            builtins::mark_as_used("concat__arr8");
            "_concat__arr8".to_string()
        }
        "u16" => {
            builtins::mark_as_used("concat__arr8_2b");
            "_concat__arr8_2b".to_string()
        }
        "u24" => {
            builtins::mark_as_used("concat__arr8_3b");
            "_concat__arr8_3b".to_string()
        }
        _ => {
            return errmsg(
                part.ln_no,
                &format!("Unhandled basetype `{}`, for concat.", dst_array_btype),
            );
        }
    };
    let errvar_res = get::errvar_fullname();

    outputs::mainfn_append(&format!("   ; concat__arr8 {} {}", dst_array, src_array));
    //
    outputs::mainfn_append(&format!("   lda #<{}", dst_array_res));
    outputs::mainfn_append("   sta ZP_PTR_1");
    outputs::mainfn_append(&format!("   lda #>{}", dst_array_res));
    outputs::mainfn_append("   sta ZP_PTR_1+1");

    outputs::mainfn_append(&format!("   lda #<{}", src_array_res));
    outputs::mainfn_append("   sta ZP_PTR_2");
    outputs::mainfn_append(&format!("   lda #>{}", src_array_res));
    outputs::mainfn_append("   sta ZP_PTR_2+1");
    //
    outputs::mainfn_append(&format!("   jsr {concat_fn_str}"));
    outputs::mainfn_append(&format!("   sta {errvar_res}"));
    outputs::mainfn_append("");

    return Ok(());
}

fn as_type_arr16(_part: LinePart) -> Result<(), VError> {
    todo!()
}

fn as_type_str8(part: LinePart) -> Result<(), VError> {
    let dst_str = part.get_next().next;
    let dst_str_part = part.get_next();
    let src_str = dst_str_part.get_next().next;
    let src_str_part = dst_str_part.get_next();
    let dst_str_res: String;
    let src_str_res: String;

    //------------------------------------------------------------------------//
    // Check for input errors.                                                //
    //------------------------------------------------------------------------//
    if !dst_str_part.is_varname() {
        return errmsg(
            part.ln_no,
            &format!("Invalid input. Expected str8 var; got `{}`", dst_str),
        );
    }

    if src_str_part.is_varname() {
        // we are referencing a variable... resolve name
        src_str_res = get::var_fullname(&src_str);
    } else {
        // else; we need to make and store this str8 data
        match str_literals::resolve_str8(dst_str_part) {
            Some((res, _, _)) => {
                src_str_res = res;
            }
            None => return Err(VError::Handled),
        }
    }

    //------------------------------------------------------------------------//
    // Extract the string names                                               //
    //------------------------------------------------------------------------//
    dst_str_res = get::var_fullname(&dst_str);
    let errvar_res = get::errvar_fullname();

    builtins::mark_as_used("concat__arr8");

    outputs::mainfn_append(&format!("   ; concat__str8 {} {}", dst_str, src_str));
    //
    outputs::mainfn_append(&format!("   lda #<{}", dst_str_res));
    outputs::mainfn_append("   sta ZP_PTR_1");
    outputs::mainfn_append(&format!("   lda #>{}", dst_str_res));
    outputs::mainfn_append("   sta ZP_PTR_1+1");

    outputs::mainfn_append(&format!("   lda #<{}", src_str_res));
    outputs::mainfn_append("   sta ZP_PTR_2");
    outputs::mainfn_append(&format!("   lda #>{}", src_str_res));
    outputs::mainfn_append("   sta ZP_PTR_2+1");
    //
    outputs::mainfn_append(&format!("   jsr _concat__arr8"));
    outputs::mainfn_append(&format!("   sta {errvar_res}"));
    outputs::mainfn_append("");

    return Ok(());
}

fn as_type_str16(part: LinePart) -> Result<(), VError> {
    let dst_str = part.get_next().next;
    let dst_str_part = part.get_next();
    let src_str = dst_str_part.get_next().next;
    let src_str_part = dst_str_part.get_next();
    let dst_str_res: String;
    let src_str_res: String;

    //------------------------------------------------------------------------//
    // Check for input errors.                                                //
    //------------------------------------------------------------------------//
    if !dst_str_part.is_varname() {
        return errmsg(
            part.ln_no,
            &format!("Invalid input. Expected str16 var; got `{}`", dst_str),
        );
    }

    if !src_str_part.is_varname() {
        return errmsg(
            part.ln_no,
            &format!("Invalid input. Expected str16 var; got `{}`", src_str),
        );
    }

    //------------------------------------------------------------------------//
    // Extract the string names                                               //
    //------------------------------------------------------------------------//
    dst_str_res = get::var_fullname(&dst_str);
    src_str_res = get::str16_fullname(&src_str);
    let errvar_res = get::errvar_fullname();

    builtins::mark_as_used("concat__arr16");

    outputs::mainfn_append(&format!("   ; concat__str16 {} {}", dst_str, src_str));
    //
    outputs::mainfn_append(&format!("   lda #<{}", dst_str_res));
    outputs::mainfn_append("   sta ZP_PTR_1");
    outputs::mainfn_append(&format!("   lda #>{}", dst_str_res));
    outputs::mainfn_append("   sta ZP_PTR_1+1");

    outputs::mainfn_append(&format!("   lda #<{}", src_str_res));
    outputs::mainfn_append("   sta ZP_PTR_2");
    outputs::mainfn_append(&format!("   lda #>{}", src_str_res));
    outputs::mainfn_append("   sta ZP_PTR_2+1");
    //
    outputs::mainfn_append(&format!("   jsr _concat__arr16"));
    outputs::mainfn_append(&format!("   sta {errvar_res}"));
    outputs::mainfn_append("");

    return Ok(());
}

pub fn now(part: LinePart) -> Result<(), VError> {
    match &part.next[..] {
        "concat__arr8" => return as_type_arr8(part),
        "concat__arr16" => return as_type_arr16(part),
        "concat__str8" => return as_type_str8(part),
        "concat__str16" => return as_type_str16(part),
        _ => {
            return errmsg(
                part.ln_no,
                &format!("Unhandled builtin function variant `{}`.", part.next),
            );
        }
    }
}
