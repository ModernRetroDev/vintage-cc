use crate::vll::builtins;
use crate::vll::check;
use crate::vll::fn_args;
use crate::vll::get;
use crate::vll::outputs;

use crate::vll::errmsg::errmsg;
use crate::vll::errmsg::VError;
use crate::vll::line_part::LinePart;

fn as_type_arr8(part: LinePart, array_type: &str) -> Result<(), VError> {
    let ptr_name = part.get_next().next;
    let ptr_name_part = part.get_next();
    let array = ptr_name_part.get_next().next;
    let array_part = ptr_name_part.get_next();
    let index = array_part.get_next().next;
    let index_part = array_part.get_next();
    let ind_type: String;
    let ind_res: String;
    let ptr_name_res: String;
    let mut array_res: String;
    let array_btype: String;

    builtins::mark_as_used(&format!("refi__arr8"));

    //------------------------------------------------------------------------//
    // Check for input errors.                                                //
    //------------------------------------------------------------------------//
    check::is_varname(ptr_name_part)?;

    if !array_part.is_varname() {
        return errmsg(
            part.ln_no,
            &format!(
                "Invalid input. Expected {} var; got `{}`",
                array_type, array
            ),
        );
    }

    //------------------------------------------------------------------------//
    // Extract the variable name                                              //
    //------------------------------------------------------------------------//
    ptr_name_res = get::var_fullname(&ptr_name);
    match outputs::get_vartype(&ptr_name_res) {
        Some(v_type) => {
            if !(v_type == "ptr" || v_type.ends_with(":ptr")) {
                return errmsg(
                    part.ln_no,
                    &format!(
                        "Expected a ptr type; got `{}`, which is type `{}`",
                        ptr_name, v_type
                    ),
                );
            }
        }
        None => {}
    }

    //------------------------------------------------------------------------//
    // Extract the array name and base type                                   //
    //------------------------------------------------------------------------//
    match &array_type[..] {
        "array" => {
            array_res = get::arr8_fullname(&array);
            array_btype = match outputs::get_arr8type(&array_res) {
                Some(btype) => btype,
                None => {
                    array_res = get::var_fullname(&array);
                    match outputs::get_arr8type(&array_res) {
                        Some(btype) => btype,
                        None => {
                            return errmsg(
                                part.ln_no,
                                &format!("Expected an arr8 type; got `{}` instead", array),
                            );
                        }
                    }
                }
            };
        }
        "string" => {
            array_res = get::var_fullname(&array);
            array_btype = "char".to_string();
        }
        _ => unreachable!(),
    }

    let n_bytes: String = match &array_btype[..] {
        "bool" | "char" | "u8" | "i8" => "1".to_string(),
        "u16" | "i16" => "2".to_string(),
        "u24" | "i24" => "3".to_string(),
        _ => {
            return errmsg(
                part.ln_no,
                &format!("Unhandled basetype `{}`, for reference.", array_btype),
            );
        }
    };

    //------------------------------------------------------------------------//
    // Extract the array index                                                //
    //------------------------------------------------------------------------//
    if fn_args::is_type_i8(&index_part) {
        ind_type = "i8".to_string();
    } else if fn_args::is_type_i16(&index_part) {
        ind_type = "i16".to_string();
    } else {
        return errmsg(
            part.ln_no,
            &format!("Expected an i8 or i16 value; got `{}` instead.", index),
        );
    }

    match &ind_type[..] {
        "i8" => {
            ind_res = fn_args::get_i8_value_str(&index_part)?;
        }
        "i16" => {
            ind_res = fn_args::get_i16_value_str(&index_part)?;
        }
        _ => unreachable!(),
    }

    let term_var_res = match &outputs::get_active_fn()[..] {
        "main" => get::errvar_fullname(),
        _ => get::terminate_fullname(),
    };

    outputs::mainfn_append(&format!("   ; refi__arr8 {} {} {}", ptr_name, array, index));
    //
    outputs::mainfn_append(&format!("   lda #<{}", ptr_name_res));
    outputs::mainfn_append("   sta ZP_PTR_1");
    outputs::mainfn_append(&format!("   lda #>{}", ptr_name_res));
    outputs::mainfn_append("   sta ZP_PTR_1+1");

    outputs::mainfn_append(&format!("   lda #<{}", array_res));
    outputs::mainfn_append("   sta ZP_PTR_2");
    outputs::mainfn_append(&format!("   lda #>{}", array_res));
    outputs::mainfn_append("   sta ZP_PTR_2+1");
    //
    // indexing arg `ind` is stored in r2
    match &ind_type[..] {
        "i8" => {
            let high_byte: String = match fn_args::is_iint_value_negative(&index_part) {
                false => "#0".to_string(),
                true => "#$FF".to_string(),
            };
            if ind_res.starts_with("#") {
                outputs::mainfn_append(&format!("   lda #{}", &ind_res[1..]));
                outputs::mainfn_append(&format!("   sta r2L"));
                outputs::mainfn_append(&format!("   lda {high_byte}"));
                outputs::mainfn_append(&format!("   sta r2H"));
            } else {
                outputs::mainfn_append(&format!("   lda {ind_res}"));
                outputs::mainfn_append(&format!("   sta r2L"));
                outputs::mainfn_append(&format!("   lda {high_byte}"));
                outputs::mainfn_append(&format!("   sta r2H"));
            }
            outputs::mainfn_append(&format!("   lda #1"));
            outputs::mainfn_append(&format!("   sta r3L ; is_i8"));
        }
        "i16" => {
            if ind_res.starts_with("#") {
                outputs::mainfn_append(&format!("   lda #<{}", &ind_res[1..]));
                outputs::mainfn_append(&format!("   sta r2L"));
                outputs::mainfn_append(&format!("   lda #>{}", &ind_res[1..]));
                outputs::mainfn_append(&format!("   sta r2H"));
            } else {
                outputs::mainfn_append(&format!("   lda {ind_res}"));
                outputs::mainfn_append(&format!("   sta r2L"));
                outputs::mainfn_append(&format!("   lda {ind_res}+1"));
                outputs::mainfn_append(&format!("   sta r2H"));
            }
            outputs::mainfn_append(&format!("   lda #0"));
            outputs::mainfn_append(&format!("   sta r3L ; is_i8"));
        }
        _ => {}
    }
    outputs::mainfn_append(&format!("   lda #{n_bytes}"));
    outputs::mainfn_append(&format!("   sta r4 ; nbyte"));

    outputs::mainfn_append(&format!("   jsr _refi__arr8"));
    outputs::mainfn_append(&format!("   sta {term_var_res}"));
    outputs::mainfn_append("");

    return Ok(());
}

fn as_type_arr16(part: LinePart, array_type: &str) -> Result<(), VError> {
    let ptr_name = part.get_next().next;
    let ptr_name_part = part.get_next();
    let array = ptr_name_part.get_next().next;
    let array_part = ptr_name_part.get_next();
    let index = array_part.get_next().next;
    let index_part = array_part.get_next();
    let ind_type: String;
    let ind_res: String;
    let ptr_name_res: String;
    let mut array_res: String;
    let array_btype: String;

    builtins::mark_as_used(&format!("refi__arr16"));

    //------------------------------------------------------------------------//
    // Check for input errors.                                                //
    //------------------------------------------------------------------------//
    check::is_varname(ptr_name_part)?;

    if !array_part.is_varname() {
        return errmsg(
            part.ln_no,
            &format!(
                "Invalid input. Expected {} var; got `{}`",
                array_type, array
            ),
        );
    }

    //------------------------------------------------------------------------//
    // Extract the variable name                                              //
    //------------------------------------------------------------------------//
    ptr_name_res = get::var_fullname(&ptr_name);
    match outputs::get_vartype(&ptr_name_res) {
        Some(v_type) => {
            if !(v_type == "ptr" || v_type.ends_with(":ptr")) {
                return errmsg(
                    part.ln_no,
                    &format!(
                        "Expected a ptr type; got `{}`, which is type `{}`",
                        ptr_name, v_type
                    ),
                );
            }
        }
        None => {}
    }

    //------------------------------------------------------------------------//
    // Extract the array name and base type                                   //
    //------------------------------------------------------------------------//
    match &array_type[..] {
        "array" => {
            array_res = get::arr16_fullname(&array);
            array_btype = match outputs::get_arr16type(&array_res) {
                Some(btype) => btype,
                None => {
                    array_res = get::var_fullname(&array);
                    match outputs::get_arr16type(&array_res) {
                        Some(btype) => btype,
                        None => {
                            return errmsg(
                                part.ln_no,
                                &format!("Expected an arr16 type; got `{}` instead", array),
                            );
                        }
                    }
                }
            };
        }
        "string" => {
            array_res = get::var_fullname(&array);
            array_btype = "char".to_string();
        }
        "slice" => {
            array_res = match outputs::get_fullname_any(&array) {
                Some(res) => res,
                None => {
                    return errmsg(part.ln_no, &format!("Undeclared variable `{}`.", array));
                }
            };

            array_btype = match outputs::get_basetype_any(&array) {
                Some(res) => res,
                None => {
                    return errmsg(part.ln_no, &format!("Undeclared variable `{}`.", array));
                }
            };
        }
        _ => unreachable!(),
    }

    let n_bytes: String = match &array_btype[..] {
        "bool" | "char" | "u8" | "i8" => "1".to_string(),
        "u16" | "i16" => "2".to_string(),
        "u24" | "i24" => "3".to_string(),
        _ => {
            return errmsg(
                part.ln_no,
                &format!("Unhandled basetype `{}`, for reference.", array_btype),
            );
        }
    };

    //------------------------------------------------------------------------//
    // Extract the array index                                                //
    //------------------------------------------------------------------------//
    if fn_args::is_type_i8(&index_part) {
        ind_type = "i8".to_string();
    } else if fn_args::is_type_i16(&index_part) {
        ind_type = "i16".to_string();
    } else {
        return errmsg(
            part.ln_no,
            &format!("Expected an i8 or i16 value; got `{}` instead.", index),
        );
    }

    match &ind_type[..] {
        "i8" => {
            ind_res = fn_args::get_i8_value_str(&index_part)?;
        }
        "i16" => {
            ind_res = fn_args::get_i16_value_str(&index_part)?;
        }
        _ => unreachable!(),
    }

    let term_var_res = match &outputs::get_active_fn()[..] {
        "main" => get::errvar_fullname(),
        _ => get::terminate_fullname(),
    };

    outputs::mainfn_append(&format!(
        "   ; refi__arr16 {} {} {}",
        ptr_name, array, index
    ));
    //
    outputs::mainfn_append(&format!("   lda #<{}", ptr_name_res));
    outputs::mainfn_append("   sta ZP_PTR_1");
    outputs::mainfn_append(&format!("   lda #>{}", ptr_name_res));
    outputs::mainfn_append("   sta ZP_PTR_1+1");

    outputs::mainfn_append(&format!("   lda #<{}", array_res));
    outputs::mainfn_append("   sta ZP_PTR_2");
    outputs::mainfn_append(&format!("   lda #>{}", array_res));
    outputs::mainfn_append("   sta ZP_PTR_2+1");
    //
    // indexing arg `ind` is stored in r2
    match &ind_type[..] {
        "i8" => {
            let high_byte: String = match fn_args::is_iint_value_negative(&index_part) {
                false => "#0".to_string(),
                true => "#$FF".to_string(),
            };
            if ind_res.starts_with("#") {
                outputs::mainfn_append(&format!("   lda #{}", &ind_res[1..]));
                outputs::mainfn_append(&format!("   sta r2L"));
                outputs::mainfn_append(&format!("   lda {high_byte}"));
                outputs::mainfn_append(&format!("   sta r2H"));
            } else {
                outputs::mainfn_append(&format!("   lda {ind_res}"));
                outputs::mainfn_append(&format!("   sta r2L"));
                outputs::mainfn_append(&format!("   lda {high_byte}"));
                outputs::mainfn_append(&format!("   sta r2H"));
            }
            outputs::mainfn_append(&format!("   lda #1"));
            outputs::mainfn_append(&format!("   sta r3L ; is_i8"));
        }
        "i16" => {
            if ind_res.starts_with("#") {
                outputs::mainfn_append(&format!("   lda #<{}", &ind_res[1..]));
                outputs::mainfn_append(&format!("   sta r2L"));
                outputs::mainfn_append(&format!("   lda #>{}", &ind_res[1..]));
                outputs::mainfn_append(&format!("   sta r2H"));
            } else {
                outputs::mainfn_append(&format!("   lda {ind_res}"));
                outputs::mainfn_append(&format!("   sta r2L"));
                outputs::mainfn_append(&format!("   lda {ind_res}+1"));
                outputs::mainfn_append(&format!("   sta r2H"));
            }
            outputs::mainfn_append(&format!("   lda #0"));
            outputs::mainfn_append(&format!("   sta r3L ; is_i8"));
        }
        _ => {}
    }
    outputs::mainfn_append(&format!("   lda #{n_bytes}"));
    outputs::mainfn_append(&format!("   sta r4 ; nbyte"));

    outputs::mainfn_append(&format!("   jsr _refi__arr16"));
    outputs::mainfn_append(&format!("   sta {term_var_res}"));
    outputs::mainfn_append("");

    return Ok(());
}

pub fn now(part: LinePart) -> Result<(), VError> {
    match &part.next[..] {
        "refi__arr8" => return as_type_arr8(part, "array"),
        "refi__arr16" => return as_type_arr16(part, "array"),
        "refi__slice16" => return as_type_arr16(part, "slice"),
        "refi__str8" => return as_type_arr8(part, "string"),
        "refi__str16" => return as_type_arr16(part, "string"),
        _ => {
            return errmsg(
                part.ln_no,
                &format!("Unhandled builtin function variant `{}`.", part.next),
            );
        }
    }
}
