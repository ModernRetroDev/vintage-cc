use crate::vll::builtins;
use crate::vll::fn_args;
use crate::vll::get;
use crate::vll::outputs;

use crate::vll::line_part::LinePart;

fn is_sliceable_type(typ: &str) -> bool {
    match typ {
        "arr8" | "arr16" | "str8" | "str16" | "str:ptr" | "slice16" => {
            return true;
        }
        _ => {
            return false;
        }
    }
}

fn as_slice_xy(part: LinePart) -> bool {
    let lhs_part = part.get_next();
    let lhs = lhs_part.next.clone();
    let rhs_part = lhs_part.get_next();
    let rhs = rhs_part.next.clone();
    let from_part = rhs_part.get_next();
    let from = from_part.next.clone();
    let to_part = from_part.get_next();
    let to = to_part.next.clone();
    let lhs_res: String;
    let rhs_res: String;
    let from_res: String;
    let from_type: String;
    let to_res: String;
    let to_type: String;

    builtins::mark_as_used("slice_xy");

    if !lhs_part.is_varname() {
        println!("ERROR: ln:{} Expected varname, got `{}`", part.ln_no, lhs);
        return true;
    }
    lhs_res = get::var_fullname(&lhs);

    //------------------------------------------------------------------------//
    // Extract the variable name                                              //
    //------------------------------------------------------------------------//
    let vartype: String;
    match outputs::get_vartype(&lhs_res) {
        Some(vtype) => {
            vartype = vtype;
        }
        None => {
            println!("ERROR: ln:{} Undeclared variable `{}`.", part.ln_no, lhs);
            return true;
        }
    }
    if vartype != "slice16" {
        println!(
            "ERROR: ln:{} Expected `slice16` type; got `{}`, which is type `{}`.",
            part.ln_no, lhs, vartype
        );
        return true;
    }

    rhs_res = match outputs::get_fullname_any(&rhs) {
        Some(res) => res,
        None => {
            println!("ERROR: ln:{} Undeclared variable `{}`.", part.ln_no, rhs);
            return true;
        }
    };

    let vartype_rhs: String = match outputs::get_vartype_any(&rhs) {
        Some(vtype) => vtype,
        None => {
            println!("ERROR: ln:{} Undeclared variable `{}`.", part.ln_no, rhs);
            return true;
        }
    };
    if !is_sliceable_type(&vartype_rhs) {
        println!(
            "ERROR: ln:{} Expected a sliceable type; got `{}`, which is type `{}`.",
            part.ln_no, rhs, vartype_rhs
        );
        return true;
    }

    // check if the `from` index is a u8 or u16 value
    if fn_args::is_type_u8(&from_part) {
        from_type = "u8".to_string();
    } else if fn_args::is_type_u16(&from_part) {
        from_type = "u16".to_string();
    } else {
        println!(
            "ERROR: ln:{} Expected a u8 or u16 value; got `{}` instead.",
            part.ln_no, from
        );
        return true;
    }

    match &from_type[..] {
        "u8" => {
            match fn_args::get_u8_value_str(&from_part) {
                Some(val_str) => {
                    from_res = val_str;
                }
                None => {
                    println!(
                        "ERROR: ln:{} Failed to get u8 value of `{}`",
                        part.ln_no, from
                    );
                    return true;
                }
            };
        }
        "u16" => {
            match fn_args::get_u16_value_str(&from_part) {
                Some(val_str) => {
                    from_res = val_str;
                }
                None => {
                    println!(
                        "ERROR: ln:{} Failed to get u16 value of `{}`",
                        part.ln_no, from
                    );
                    return true;
                }
            };
        }
        _ => unreachable!(),
    }

    // check if the `to` index is a u8 or u16 value
    if fn_args::is_type_u8(&to_part) {
        to_type = "u8".to_string();
    } else if fn_args::is_type_u16(&to_part) {
        to_type = "u16".to_string();
    } else {
        println!(
            "ERROR: ln:{} Expected a u8 or u16 value; got `{}` instead.",
            part.ln_no, to
        );
        return true;
    }

    match &to_type[..] {
        "u8" => {
            match fn_args::get_u8_value_str(&to_part) {
                Some(val_str) => {
                    to_res = val_str;
                }
                None => {
                    println!(
                        "ERROR: ln:{} Failed to get u8 value of `{}`",
                        part.ln_no, to
                    );
                    return true;
                }
            };
        }
        "u16" => {
            match fn_args::get_u16_value_str(&to_part) {
                Some(val_str) => {
                    to_res = val_str;
                }
                None => {
                    println!(
                        "ERROR: ln:{} Failed to get u16 value of `{}`",
                        part.ln_no, to
                    );
                    return true;
                }
            };
        }
        _ => unreachable!(),
    }

    let termvar_res = get::terminate_fullname();

    outputs::mainfn_append(&format!("   ; slice_xy {} {}", lhs, rhs));
    //
    outputs::mainfn_append(&format!("   lda #<{lhs_res}"));
    outputs::mainfn_append("   sta ZP_PTR_1");
    outputs::mainfn_append(&format!("   lda #>{lhs_res}"));
    outputs::mainfn_append("   sta ZP_PTR_1+1");
    //
    outputs::mainfn_append(&format!("   lda #<{rhs_res}"));
    outputs::mainfn_append("   sta ZP_PTR_2");
    outputs::mainfn_append(&format!("   lda #>{rhs_res}"));
    outputs::mainfn_append("   sta ZP_PTR_2+1");
    //
    outputs::mainfn_append(&format!("   lda #0 ; from_ind=uint"));
    outputs::mainfn_append(&format!("   sta r4L"));
    //
    outputs::mainfn_append(&format!("   lda #0 ; to_ind=uint"));
    outputs::mainfn_append(&format!("   sta r4H"));
    //
    // slice arg `from` is stored in r2
    match &from_type[..] {
        "u8" => {
            if from_res.starts_with("#") {
                outputs::mainfn_append(&format!("   lda #{}", &from_res[1..]));
                outputs::mainfn_append(&format!("   sta r2L"));
                outputs::mainfn_append(&format!("   lda #0"));
                outputs::mainfn_append(&format!("   sta r2H"));
            } else {
                outputs::mainfn_append(&format!("   lda {from_res}"));
                outputs::mainfn_append(&format!("   sta r2L"));
                outputs::mainfn_append(&format!("   lda #0"));
                outputs::mainfn_append(&format!("   sta r2H"));
            }
        }
        "u16" => {
            if from_res.starts_with("#") {
                outputs::mainfn_append(&format!("   lda #<{}", &from_res[1..]));
                outputs::mainfn_append(&format!("   sta r2L"));
                outputs::mainfn_append(&format!("   lda #>{}", &from_res[1..]));
                outputs::mainfn_append(&format!("   sta r2H"));
            } else {
                outputs::mainfn_append(&format!("   lda {from_res}"));
                outputs::mainfn_append(&format!("   sta r2L"));
                outputs::mainfn_append(&format!("   lda {from_res}+1"));
                outputs::mainfn_append(&format!("   sta r2H"));
            }
        }
        _ => {}
    }
    //
    // slice arg `to` is stored in r3
    match &to_type[..] {
        "u8" => {
            if to_res.starts_with("#") {
                outputs::mainfn_append(&format!("   lda #{}", &to_res[1..]));
                outputs::mainfn_append(&format!("   sta r3L"));
                outputs::mainfn_append(&format!("   lda #0"));
                outputs::mainfn_append(&format!("   sta r3H"));
            } else {
                outputs::mainfn_append(&format!("   lda {to_res}"));
                outputs::mainfn_append(&format!("   sta r3L"));
                outputs::mainfn_append(&format!("   lda #0"));
                outputs::mainfn_append(&format!("   sta r3H"));
            }
        }
        "u16" => {
            if to_res.starts_with("#") {
                outputs::mainfn_append(&format!("   lda #<{}", &to_res[1..]));
                outputs::mainfn_append(&format!("   sta r3L"));
                outputs::mainfn_append(&format!("   lda #>{}", &to_res[1..]));
                outputs::mainfn_append(&format!("   sta r3H"));
            } else {
                outputs::mainfn_append(&format!("   lda {to_res}"));
                outputs::mainfn_append(&format!("   sta r3L"));
                outputs::mainfn_append(&format!("   lda {to_res}+1"));
                outputs::mainfn_append(&format!("   sta r3H"));
            }
        }
        _ => {}
    }
    //
    outputs::mainfn_append("   jsr _slice_xy");
    outputs::mainfn_append(&format!("   sta {termvar_res}"));
    outputs::mainfn_append("");

    return false;
}

fn as_slice_xiy(part: LinePart) -> bool {
    let lhs_part = part.get_next();
    let lhs = lhs_part.next.clone();
    let rhs_part = lhs_part.get_next();
    let rhs = rhs_part.next.clone();
    let from_part = rhs_part.get_next();
    let from = from_part.next.clone();
    let to_part = from_part.get_next();
    let to = to_part.next.clone();
    let lhs_res: String;
    let rhs_res: String;
    let from_res: String;
    let from_type: String;
    let to_res: String;
    let to_type: String;

    builtins::mark_as_used("slice_xy");

    if !lhs_part.is_varname() {
        println!("ERROR: ln:{} Expected varname, got `{}`", part.ln_no, lhs);
        return true;
    }
    lhs_res = get::var_fullname(&lhs);

    //------------------------------------------------------------------------//
    // Extract the variable name                                              //
    //------------------------------------------------------------------------//
    let vartype: String;
    match outputs::get_vartype(&lhs_res) {
        Some(vtype) => {
            vartype = vtype;
        }
        None => {
            println!("ERROR: ln:{} Undeclared variable `{}`.", part.ln_no, lhs);
            return true;
        }
    }
    if vartype != "slice16" {
        println!(
            "ERROR: ln:{} Expected `slice16` type; got `{}`, which is type `{}`.",
            part.ln_no, lhs, vartype
        );
        return true;
    }

    rhs_res = match outputs::get_fullname_any(&rhs) {
        Some(res) => res,
        None => {
            println!("ERROR: ln:{} Undeclared variable `{}`.", part.ln_no, rhs);
            return true;
        }
    };

    let vartype_rhs: String = match outputs::get_vartype_any(&rhs) {
        Some(vtype) => vtype,
        None => {
            println!("ERROR: ln:{} Undeclared variable `{}`.", part.ln_no, rhs);
            return true;
        }
    };
    if !is_sliceable_type(&vartype_rhs) {
        println!(
            "ERROR: ln:{} Expected a sliceable type; got `{}`, which is type `{}`.",
            part.ln_no, rhs, vartype_rhs
        );
        return true;
    }

    //------------------------------------------------------------------------//
    // Check if the `from` index is an i8 or i16 value                        //
    //------------------------------------------------------------------------//
    if fn_args::is_type_i8(&from_part) {
        from_type = "i8".to_string();
    } else if fn_args::is_type_i16(&from_part) {
        from_type = "i16".to_string();
    } else {
        println!(
            "ERROR: ln:{} Expected an i8 or i16 value; got `{}` instead.",
            part.ln_no, from
        );
        return true;
    }

    match &from_type[..] {
        "i8" => {
            match fn_args::get_i8_value_str(&from_part) {
                Some(val_str) => {
                    from_res = val_str;
                }
                None => {
                    println!(
                        "ERROR: ln:{} Failed to get i8 value of `{}`",
                        part.ln_no, from
                    );
                    return true;
                }
            };
        }
        "u16" => {
            match fn_args::get_i16_value_str(&from_part) {
                Some(val_str) => {
                    from_res = val_str;
                }
                None => {
                    println!(
                        "ERROR: ln:{} Failed to get i16 value of `{}`",
                        part.ln_no, from
                    );
                    return true;
                }
            };
        }
        _ => unreachable!(),
    }

    // check if the `to` index is a u8 or u16 value
    if fn_args::is_type_u8(&to_part) {
        to_type = "u8".to_string();
    } else if fn_args::is_type_u16(&to_part) {
        to_type = "u16".to_string();
    } else {
        println!(
            "ERROR: ln:{} Expected a u8 or u16 value; got `{}` instead.",
            part.ln_no, to
        );
        return true;
    }

    match &to_type[..] {
        "u8" => {
            match fn_args::get_u8_value_str(&to_part) {
                Some(val_str) => {
                    to_res = val_str;
                }
                None => {
                    println!(
                        "ERROR: ln:{} Failed to get u8 value of `{}`",
                        part.ln_no, to
                    );
                    return true;
                }
            };
        }
        "u16" => {
            match fn_args::get_u16_value_str(&to_part) {
                Some(val_str) => {
                    to_res = val_str;
                }
                None => {
                    println!(
                        "ERROR: ln:{} Failed to get u16 value of `{}`",
                        part.ln_no, to
                    );
                    return true;
                }
            };
        }
        _ => unreachable!(),
    }

    let termvar_res = get::terminate_fullname();

    outputs::mainfn_append(&format!("   ; slice_xy {} {}", lhs, rhs));
    //
    outputs::mainfn_append(&format!("   lda #<{lhs_res}"));
    outputs::mainfn_append("   sta ZP_PTR_1");
    outputs::mainfn_append(&format!("   lda #>{lhs_res}"));
    outputs::mainfn_append("   sta ZP_PTR_1+1");
    //
    outputs::mainfn_append(&format!("   lda #<{rhs_res}"));
    outputs::mainfn_append("   sta ZP_PTR_2");
    outputs::mainfn_append(&format!("   lda #>{rhs_res}"));
    outputs::mainfn_append("   sta ZP_PTR_2+1");
    //
    outputs::mainfn_append(&format!("   lda #1 ; from_ind=int"));
    outputs::mainfn_append(&format!("   sta r4L"));
    //
    outputs::mainfn_append(&format!("   lda #0 ; to_ind=uint"));
    outputs::mainfn_append(&format!("   sta r4H"));
    //
    // slice arg `from` is stored in r2
    match &from_type[..] {
        "i8" => {
            let high_byte: String = match fn_args::is_iint_value_negative(&from_part) {
                false => "#0".to_string(),
                true => "#$FF".to_string(),
            };
            if from_res.starts_with("#") {
                outputs::mainfn_append(&format!("   lda #{}", &from_res[1..]));
                outputs::mainfn_append(&format!("   sta r2L"));
                outputs::mainfn_append(&format!("   lda {high_byte}"));
                outputs::mainfn_append(&format!("   sta r2H"));
            } else {
                outputs::mainfn_append(&format!("   lda {from_res}"));
                outputs::mainfn_append(&format!("   sta r2L"));
                outputs::mainfn_append(&format!("   lda {high_byte}"));
                outputs::mainfn_append(&format!("   sta r2H"));
            }
        }
        "i16" => {
            if from_res.starts_with("#") {
                outputs::mainfn_append(&format!("   lda #<{}", &from_res[1..]));
                outputs::mainfn_append(&format!("   sta r2L"));
                outputs::mainfn_append(&format!("   lda #>{}", &from_res[1..]));
                outputs::mainfn_append(&format!("   sta r2H"));
            } else {
                outputs::mainfn_append(&format!("   lda {from_res}"));
                outputs::mainfn_append(&format!("   sta r2L"));
                outputs::mainfn_append(&format!("   lda {from_res}+1"));
                outputs::mainfn_append(&format!("   sta r2H"));
            }
        }
        _ => {}
    }
    //
    // slice arg `to` is stored in r3
    match &to_type[..] {
        "u8" => {
            if to_res.starts_with("#") {
                outputs::mainfn_append(&format!("   lda #{}", &to_res[1..]));
                outputs::mainfn_append(&format!("   sta r3L"));
                outputs::mainfn_append(&format!("   lda #0"));
                outputs::mainfn_append(&format!("   sta r3H"));
            } else {
                outputs::mainfn_append(&format!("   lda {to_res}"));
                outputs::mainfn_append(&format!("   sta r3L"));
                outputs::mainfn_append(&format!("   lda #0"));
                outputs::mainfn_append(&format!("   sta r3H"));
            }
        }
        "u16" => {
            if to_res.starts_with("#") {
                outputs::mainfn_append(&format!("   lda #<{}", &to_res[1..]));
                outputs::mainfn_append(&format!("   sta r3L"));
                outputs::mainfn_append(&format!("   lda #>{}", &to_res[1..]));
                outputs::mainfn_append(&format!("   sta r3H"));
            } else {
                outputs::mainfn_append(&format!("   lda {to_res}"));
                outputs::mainfn_append(&format!("   sta r3L"));
                outputs::mainfn_append(&format!("   lda {to_res}+1"));
                outputs::mainfn_append(&format!("   sta r3H"));
            }
        }
        _ => {}
    }
    //
    outputs::mainfn_append("   jsr _slice_xy");
    outputs::mainfn_append(&format!("   sta {termvar_res}"));
    outputs::mainfn_append("");

    return false;
}

fn as_slice_xyi(part: LinePart) -> bool {
    let lhs_part = part.get_next();
    let lhs = lhs_part.next.clone();
    let rhs_part = lhs_part.get_next();
    let rhs = rhs_part.next.clone();
    let from_part = rhs_part.get_next();
    let from = from_part.next.clone();
    let to_part = from_part.get_next();
    let to = to_part.next.clone();
    let lhs_res: String;
    let rhs_res: String;
    let from_res: String;
    let from_type: String;
    let to_res: String;
    let to_type: String;

    builtins::mark_as_used("slice_xy");

    if !lhs_part.is_varname() {
        println!("ERROR: ln:{} Expected varname, got `{}`", part.ln_no, lhs);
        return true;
    }
    lhs_res = get::var_fullname(&lhs);

    //------------------------------------------------------------------------//
    // Extract the variable name                                              //
    //------------------------------------------------------------------------//
    let vartype: String;
    match outputs::get_vartype(&lhs_res) {
        Some(vtype) => {
            vartype = vtype;
        }
        None => {
            println!("ERROR: ln:{} Undeclared variable `{}`.", part.ln_no, lhs);
            return true;
        }
    }
    if vartype != "slice16" {
        println!(
            "ERROR: ln:{} Expected `slice16` type; got `{}`, which is type `{}`.",
            part.ln_no, lhs, vartype
        );
        return true;
    }

    rhs_res = match outputs::get_fullname_any(&rhs) {
        Some(res) => res,
        None => {
            println!("ERROR: ln:{} Undeclared variable `{}`.", part.ln_no, rhs);
            return true;
        }
    };

    let vartype_rhs: String = match outputs::get_vartype_any(&rhs) {
        Some(vtype) => vtype,
        None => {
            println!("ERROR: ln:{} Undeclared variable `{}`.", part.ln_no, rhs);
            return true;
        }
    };
    if !is_sliceable_type(&vartype_rhs) {
        println!(
            "ERROR: ln:{} Expected a sliceable type; got `{}`, which is type `{}`.",
            part.ln_no, rhs, vartype_rhs
        );
        return true;
    }

    // check if the `from` index is a u8 or u16 value
    if fn_args::is_type_u8(&from_part) {
        from_type = "u8".to_string();
    } else if fn_args::is_type_u16(&from_part) {
        from_type = "u16".to_string();
    } else {
        println!(
            "ERROR: ln:{} Expected a u8 or u16 value; got `{}` instead.",
            part.ln_no, from
        );
        return true;
    }

    match &from_type[..] {
        "u8" => {
            match fn_args::get_u8_value_str(&from_part) {
                Some(val_str) => {
                    from_res = val_str;
                }
                None => {
                    println!(
                        "ERROR: ln:{} Failed to get u8 value of `{}`",
                        part.ln_no, from
                    );
                    return true;
                }
            };
        }
        "u16" => {
            match fn_args::get_u16_value_str(&from_part) {
                Some(val_str) => {
                    from_res = val_str;
                }
                None => {
                    println!(
                        "ERROR: ln:{} Failed to get u16 value of `{}`",
                        part.ln_no, from
                    );
                    return true;
                }
            };
        }
        _ => unreachable!(),
    }

    //------------------------------------------------------------------------//
    // check if the `to` index is an i8 or i16 value                          //
    //------------------------------------------------------------------------//
    if fn_args::is_type_i8(&to_part) {
        to_type = "i8".to_string();
    } else if fn_args::is_type_i16(&to_part) {
        to_type = "i16".to_string();
    } else {
        println!(
            "ERROR: ln:{} Expected an i8 or i16 value; got `{}` instead.",
            part.ln_no, to
        );
        return true;
    }

    match &to_type[..] {
        "i8" => {
            match fn_args::get_i8_value_str(&to_part) {
                Some(val_str) => {
                    to_res = val_str;
                }
                None => {
                    println!(
                        "ERROR: ln:{} Failed to get i8 value of `{}`",
                        part.ln_no, to
                    );
                    return true;
                }
            };
        }
        "i16" => {
            match fn_args::get_i16_value_str(&to_part) {
                Some(val_str) => {
                    to_res = val_str;
                }
                None => {
                    println!(
                        "ERROR: ln:{} Failed to get i16 value of `{}`",
                        part.ln_no, to
                    );
                    return true;
                }
            };
        }
        _ => unreachable!(),
    }

    let termvar_res = get::terminate_fullname();

    outputs::mainfn_append(&format!("   ; slice_xy {} {}", lhs, rhs));
    //
    outputs::mainfn_append(&format!("   lda #<{lhs_res}"));
    outputs::mainfn_append("   sta ZP_PTR_1");
    outputs::mainfn_append(&format!("   lda #>{lhs_res}"));
    outputs::mainfn_append("   sta ZP_PTR_1+1");
    //
    outputs::mainfn_append(&format!("   lda #<{rhs_res}"));
    outputs::mainfn_append("   sta ZP_PTR_2");
    outputs::mainfn_append(&format!("   lda #>{rhs_res}"));
    outputs::mainfn_append("   sta ZP_PTR_2+1");
    //
    outputs::mainfn_append(&format!("   lda #0 ; from_ind=uint"));
    outputs::mainfn_append(&format!("   sta r4L"));
    //
    outputs::mainfn_append(&format!("   lda #1 ; to_ind=int"));
    outputs::mainfn_append(&format!("   sta r4H"));
    //
    // slice arg `from` is stored in r2
    match &from_type[..] {
        "u8" => {
            if from_res.starts_with("#") {
                outputs::mainfn_append(&format!("   lda #{}", &from_res[1..]));
                outputs::mainfn_append(&format!("   sta r2L"));
                outputs::mainfn_append(&format!("   lda #0"));
                outputs::mainfn_append(&format!("   sta r2H"));
            } else {
                outputs::mainfn_append(&format!("   lda {from_res}"));
                outputs::mainfn_append(&format!("   sta r2L"));
                outputs::mainfn_append(&format!("   lda #0"));
                outputs::mainfn_append(&format!("   sta r2H"));
            }
        }
        "u16" => {
            if from_res.starts_with("#") {
                outputs::mainfn_append(&format!("   lda #<{}", &from_res[1..]));
                outputs::mainfn_append(&format!("   sta r2L"));
                outputs::mainfn_append(&format!("   lda #>{}", &from_res[1..]));
                outputs::mainfn_append(&format!("   sta r2H"));
            } else {
                outputs::mainfn_append(&format!("   lda {from_res}"));
                outputs::mainfn_append(&format!("   sta r2L"));
                outputs::mainfn_append(&format!("   lda {from_res}+1"));
                outputs::mainfn_append(&format!("   sta r2H"));
            }
        }
        _ => {}
    }
    //
    // slice arg `to` is stored in r3
    match &to_type[..] {
        "i8" => {
            let high_byte: String = match fn_args::is_iint_value_negative(&to_part) {
                false => "#0".to_string(),
                true => "#$FF".to_string(),
            };

            if to_res.starts_with("#") {
                outputs::mainfn_append(&format!("   lda #{}", &to_res[1..]));
                outputs::mainfn_append(&format!("   sta r3L"));
                outputs::mainfn_append(&format!("   lda {high_byte}"));
                outputs::mainfn_append(&format!("   sta r3H"));
            } else {
                outputs::mainfn_append(&format!("   lda {to_res}"));
                outputs::mainfn_append(&format!("   sta r3L"));
                outputs::mainfn_append(&format!("   lda {high_byte}"));
                outputs::mainfn_append(&format!("   sta r3H"));
            }
        }
        "i16" => {
            if to_res.starts_with("#") {
                outputs::mainfn_append(&format!("   lda #<{}", &to_res[1..]));
                outputs::mainfn_append(&format!("   sta r3L"));
                outputs::mainfn_append(&format!("   lda #>{}", &to_res[1..]));
                outputs::mainfn_append(&format!("   sta r3H"));
            } else {
                outputs::mainfn_append(&format!("   lda {to_res}"));
                outputs::mainfn_append(&format!("   sta r3L"));
                outputs::mainfn_append(&format!("   lda {to_res}+1"));
                outputs::mainfn_append(&format!("   sta r3H"));
            }
        }
        _ => {}
    }
    //
    outputs::mainfn_append("   jsr _slice_xy");
    outputs::mainfn_append(&format!("   sta {termvar_res}"));
    outputs::mainfn_append("");

    return false;
}

fn as_slice_xiyi(part: LinePart) -> bool {
    let lhs_part = part.get_next();
    let lhs = lhs_part.next.clone();
    let rhs_part = lhs_part.get_next();
    let rhs = rhs_part.next.clone();
    let from_part = rhs_part.get_next();
    let from = from_part.next.clone();
    let to_part = from_part.get_next();
    let to = to_part.next.clone();
    let lhs_res: String;
    let rhs_res: String;
    let from_res: String;
    let from_type: String;
    let to_res: String;
    let to_type: String;

    builtins::mark_as_used("slice_xy");

    if !lhs_part.is_varname() {
        println!("ERROR: ln:{} Expected varname, got `{}`", part.ln_no, lhs);
        return true;
    }
    lhs_res = get::var_fullname(&lhs);

    //------------------------------------------------------------------------//
    // Extract the variable name                                              //
    //------------------------------------------------------------------------//
    let vartype: String;
    match outputs::get_vartype(&lhs_res) {
        Some(vtype) => {
            vartype = vtype;
        }
        None => {
            println!("ERROR: ln:{} Undeclared variable `{}`.", part.ln_no, lhs);
            return true;
        }
    }
    if vartype != "slice16" {
        println!(
            "ERROR: ln:{} Expected `slice16` type; got `{}`, which is type `{}`.",
            part.ln_no, lhs, vartype
        );
        return true;
    }

    rhs_res = match outputs::get_fullname_any(&rhs) {
        Some(res) => res,
        None => {
            println!("ERROR: ln:{} Undeclared variable `{}`.", part.ln_no, rhs);
            return true;
        }
    };

    let vartype_rhs: String = match outputs::get_vartype_any(&rhs) {
        Some(vtype) => vtype,
        None => {
            println!("ERROR: ln:{} Undeclared variable `{}`.", part.ln_no, rhs);
            return true;
        }
    };
    if !is_sliceable_type(&vartype_rhs) {
        println!(
            "ERROR: ln:{} Expected a sliceable type; got `{}`, which is type `{}`.",
            part.ln_no, rhs, vartype_rhs
        );
        return true;
    }

    //------------------------------------------------------------------------//
    // Check if the `from` index is an i8 or i16 value                        //
    //------------------------------------------------------------------------//
    if fn_args::is_type_i8(&from_part) {
        from_type = "i8".to_string();
    } else if fn_args::is_type_i16(&from_part) {
        from_type = "i16".to_string();
    } else {
        println!(
            "ERROR: ln:{} Expected an i8 or i16 value; got `{}` instead.",
            part.ln_no, from
        );
        return true;
    }

    match &from_type[..] {
        "i8" => {
            match fn_args::get_i8_value_str(&from_part) {
                Some(val_str) => {
                    from_res = val_str;
                }
                None => {
                    println!(
                        "ERROR: ln:{} Failed to get i8 value of `{}`",
                        part.ln_no, from
                    );
                    return true;
                }
            };
        }
        "u16" => {
            match fn_args::get_i16_value_str(&from_part) {
                Some(val_str) => {
                    from_res = val_str;
                }
                None => {
                    println!(
                        "ERROR: ln:{} Failed to get i16 value of `{}`",
                        part.ln_no, from
                    );
                    return true;
                }
            };
        }
        _ => unreachable!(),
    }

    //------------------------------------------------------------------------//
    // check if the `to` index is an i8 or i16 value                          //
    //------------------------------------------------------------------------//
    if fn_args::is_type_i8(&to_part) {
        to_type = "i8".to_string();
    } else if fn_args::is_type_i16(&to_part) {
        to_type = "i16".to_string();
    } else {
        println!(
            "ERROR: ln:{} Expected an i8 or i16 value; got `{}` instead.",
            part.ln_no, to
        );
        return true;
    }

    match &to_type[..] {
        "i8" => {
            match fn_args::get_i8_value_str(&to_part) {
                Some(val_str) => {
                    to_res = val_str;
                }
                None => {
                    println!(
                        "ERROR: ln:{} Failed to get i8 value of `{}`",
                        part.ln_no, to
                    );
                    return true;
                }
            };
        }
        "i16" => {
            match fn_args::get_i16_value_str(&to_part) {
                Some(val_str) => {
                    to_res = val_str;
                }
                None => {
                    println!(
                        "ERROR: ln:{} Failed to get i16 value of `{}`",
                        part.ln_no, to
                    );
                    return true;
                }
            };
        }
        _ => unreachable!(),
    }

    let termvar_res = get::terminate_fullname();

    outputs::mainfn_append(&format!("   ; slice_xy {} {}", lhs, rhs));
    //
    outputs::mainfn_append(&format!("   lda #<{lhs_res}"));
    outputs::mainfn_append("   sta ZP_PTR_1");
    outputs::mainfn_append(&format!("   lda #>{lhs_res}"));
    outputs::mainfn_append("   sta ZP_PTR_1+1");
    //
    outputs::mainfn_append(&format!("   lda #<{rhs_res}"));
    outputs::mainfn_append("   sta ZP_PTR_2");
    outputs::mainfn_append(&format!("   lda #>{rhs_res}"));
    outputs::mainfn_append("   sta ZP_PTR_2+1");
    //
    outputs::mainfn_append(&format!("   lda #1; from_ind=int"));
    outputs::mainfn_append(&format!("   sta r4L"));
    //
    outputs::mainfn_append(&format!("   lda #1 ; to_ind=int"));
    outputs::mainfn_append(&format!("   sta r4H"));
    //
    // slice arg `from` is stored in r2
    match &from_type[..] {
        "i8" => {
            let high_byte: String = match fn_args::is_iint_value_negative(&from_part) {
                false => "#0".to_string(),
                true => "#$FF".to_string(),
            };
            if from_res.starts_with("#") {
                outputs::mainfn_append(&format!("   lda #{}", &from_res[1..]));
                outputs::mainfn_append(&format!("   sta r2L"));
                outputs::mainfn_append(&format!("   lda {high_byte}"));
                outputs::mainfn_append(&format!("   sta r2H"));
            } else {
                outputs::mainfn_append(&format!("   lda {from_res}"));
                outputs::mainfn_append(&format!("   sta r2L"));
                outputs::mainfn_append(&format!("   lda {high_byte}"));
                outputs::mainfn_append(&format!("   sta r2H"));
            }
        }
        "i16" => {
            if from_res.starts_with("#") {
                outputs::mainfn_append(&format!("   lda #<{}", &from_res[1..]));
                outputs::mainfn_append(&format!("   sta r2L"));
                outputs::mainfn_append(&format!("   lda #>{}", &from_res[1..]));
                outputs::mainfn_append(&format!("   sta r2H"));
            } else {
                outputs::mainfn_append(&format!("   lda {from_res}"));
                outputs::mainfn_append(&format!("   sta r2L"));
                outputs::mainfn_append(&format!("   lda {from_res}+1"));
                outputs::mainfn_append(&format!("   sta r2H"));
            }
        }
        _ => {}
    }
    //
    // slice arg `to` is stored in r3
    match &to_type[..] {
        "i8" => {
            let high_byte: String = match fn_args::is_iint_value_negative(&to_part) {
                false => "#0".to_string(),
                true => "#$FF".to_string(),
            };

            if to_res.starts_with("#") {
                outputs::mainfn_append(&format!("   lda #{}", &to_res[1..]));
                outputs::mainfn_append(&format!("   sta r3L"));
                outputs::mainfn_append(&format!("   lda {high_byte}"));
                outputs::mainfn_append(&format!("   sta r3H"));
            } else {
                outputs::mainfn_append(&format!("   lda {to_res}"));
                outputs::mainfn_append(&format!("   sta r3L"));
                outputs::mainfn_append(&format!("   lda {high_byte}"));
                outputs::mainfn_append(&format!("   sta r3H"));
            }
        }
        "i16" => {
            if to_res.starts_with("#") {
                outputs::mainfn_append(&format!("   lda #<{}", &to_res[1..]));
                outputs::mainfn_append(&format!("   sta r3L"));
                outputs::mainfn_append(&format!("   lda #>{}", &to_res[1..]));
                outputs::mainfn_append(&format!("   sta r3H"));
            } else {
                outputs::mainfn_append(&format!("   lda {to_res}"));
                outputs::mainfn_append(&format!("   sta r3L"));
                outputs::mainfn_append(&format!("   lda {to_res}+1"));
                outputs::mainfn_append(&format!("   sta r3H"));
            }
        }
        _ => {}
    }
    //
    outputs::mainfn_append("   jsr _slice_xy");
    outputs::mainfn_append(&format!("   sta {termvar_res}"));
    outputs::mainfn_append("");

    return false;
}

fn as_slice_all(part: LinePart) -> bool {
    let lhs = part.get_next().next;
    let lhs_part = part.get_next();
    let rhs = lhs_part.get_next().next;
    let lhs_res: String;
    let rhs_res: String;

    builtins::mark_as_used(&part.next);

    if !lhs_part.is_varname() {
        println!("ERROR: ln:{} Expected varname, got `{}`", part.ln_no, lhs);
        return true;
    }
    lhs_res = get::var_fullname(&lhs);

    //------------------------------------------------------------------------//
    // Extract the variable name                                              //
    //------------------------------------------------------------------------//
    let vartype: String;
    match outputs::get_vartype(&lhs_res) {
        Some(vtype) => {
            vartype = vtype;
        }
        None => {
            println!("ERROR: ln:{} Undeclared variable `{}`.", part.ln_no, lhs);
            return true;
        }
    }
    if vartype != "slice16" {
        println!(
            "ERROR: ln:{} Expected `slice16` type; got `{}`, which is type `{}`.",
            part.ln_no, lhs, vartype
        );
        return true;
    }

    rhs_res = match outputs::get_fullname_any(&rhs) {
        Some(res) => res,
        None => {
            println!("ERROR: ln:{} Undeclared variable `{}`.", part.ln_no, rhs);
            return true;
        }
    };

    let vartype_rhs: String = match outputs::get_vartype_any(&rhs) {
        Some(vtype) => vtype,
        None => {
            println!("ERROR: ln:{} Undeclared variable `{}`.", part.ln_no, rhs);
            return true;
        }
    };
    if !is_sliceable_type(&vartype_rhs) {
        println!(
            "ERROR: ln:{} Expected a sliceable type; got `{}`, which is type `{}`.",
            part.ln_no, rhs, vartype_rhs
        );
        return true;
    }

    outputs::mainfn_append(&format!("   ; slice_all {} {}", lhs, rhs));
    //
    outputs::mainfn_append(&format!("   lda #<{lhs_res}"));
    outputs::mainfn_append("   sta ZP_PTR_1");
    outputs::mainfn_append(&format!("   lda #>{lhs_res}"));
    outputs::mainfn_append("   sta ZP_PTR_1+1");
    //
    outputs::mainfn_append(&format!("   lda #<{rhs_res}"));
    outputs::mainfn_append("   sta ZP_PTR_2");
    outputs::mainfn_append(&format!("   lda #>{rhs_res}"));
    outputs::mainfn_append("   sta ZP_PTR_2+1");
    //
    outputs::mainfn_append("   jsr _slice_all");
    outputs::mainfn_append("");

    return false;
}

fn as_slice_from(part: LinePart) -> bool {
    let lhs_part = part.get_next();
    let lhs = lhs_part.next.clone();
    let rhs_part = lhs_part.get_next();
    let rhs = rhs_part.next.clone();
    let from_part = rhs_part.get_next();
    let from = from_part.next.clone();
    let lhs_res: String;
    let rhs_res: String;
    let from_res: String;
    let from_type: String;

    builtins::mark_as_used("slice_from");

    if !lhs_part.is_varname() {
        println!("ERROR: ln:{} Expected varname, got `{}`", part.ln_no, lhs);
        return true;
    }
    lhs_res = get::var_fullname(&lhs);

    //------------------------------------------------------------------------//
    // Extract the variable name                                              //
    //------------------------------------------------------------------------//
    let vartype: String;
    match outputs::get_vartype(&lhs_res) {
        Some(vtype) => {
            vartype = vtype;
        }
        None => {
            println!("ERROR: ln:{} Undeclared variable `{}`.", part.ln_no, lhs);
            return true;
        }
    }
    if vartype != "slice16" {
        println!(
            "ERROR: ln:{} Expected `slice16` type; got `{}`, which is type `{}`.",
            part.ln_no, lhs, vartype
        );
        return true;
    }

    rhs_res = match outputs::get_fullname_any(&rhs) {
        Some(res) => res,
        None => {
            println!("ERROR: ln:{} Undeclared variable `{}`.", part.ln_no, rhs);
            return true;
        }
    };

    let vartype_rhs: String = match outputs::get_vartype_any(&rhs) {
        Some(vtype) => vtype,
        None => {
            println!("ERROR: ln:{} Undeclared variable `{}`.", part.ln_no, rhs);
            return true;
        }
    };
    if !is_sliceable_type(&vartype_rhs) {
        println!(
            "ERROR: ln:{} Expected a sliceable type; got `{}`, which is type `{}`.",
            part.ln_no, rhs, vartype_rhs
        );
        return true;
    }

    // check if the `from` index is a u8 or u16 value
    if fn_args::is_type_u8(&from_part) {
        from_type = "u8".to_string();
    } else if fn_args::is_type_u16(&from_part) {
        from_type = "u16".to_string();
    } else {
        println!(
            "ERROR: ln:{} Expected a u8 or u16 value; got `{}` instead.",
            part.ln_no, from
        );
        return true;
    }

    match &from_type[..] {
        "u8" => {
            match fn_args::get_u8_value_str(&from_part) {
                Some(val_str) => {
                    from_res = val_str;
                }
                None => {
                    println!(
                        "ERROR: ln:{} Failed to get u8 value of `{}`",
                        part.ln_no, from
                    );
                    return true;
                }
            };
        }
        "u16" => {
            match fn_args::get_u16_value_str(&from_part) {
                Some(val_str) => {
                    from_res = val_str;
                }
                None => {
                    println!(
                        "ERROR: ln:{} Failed to get u16 value of `{}`",
                        part.ln_no, from
                    );
                    return true;
                }
            };
        }
        _ => unreachable!(),
    }

    let termvar_res = get::terminate_fullname();

    outputs::mainfn_append(&format!("   ; slice_from {} {}", lhs, rhs));
    //
    outputs::mainfn_append(&format!("   lda #<{lhs_res}"));
    outputs::mainfn_append("   sta ZP_PTR_1");
    outputs::mainfn_append(&format!("   lda #>{lhs_res}"));
    outputs::mainfn_append("   sta ZP_PTR_1+1");
    //
    outputs::mainfn_append(&format!("   lda #<{rhs_res}"));
    outputs::mainfn_append("   sta ZP_PTR_2");
    outputs::mainfn_append(&format!("   lda #>{rhs_res}"));
    outputs::mainfn_append("   sta ZP_PTR_2+1");
    //
    outputs::mainfn_append(&format!("   lda #0 ; from_ind=uint"));
    outputs::mainfn_append(&format!("   sta r4L"));
    //
    // slice arg `from` is stored in r2
    match &from_type[..] {
        "u8" => {
            if from_res.starts_with("#") {
                outputs::mainfn_append(&format!("   lda #{}", &from_res[1..]));
                outputs::mainfn_append(&format!("   sta r2L"));
                outputs::mainfn_append(&format!("   lda #0"));
                outputs::mainfn_append(&format!("   sta r2H"));
            } else {
                outputs::mainfn_append(&format!("   lda {from_res}"));
                outputs::mainfn_append(&format!("   sta r2L"));
                outputs::mainfn_append(&format!("   lda #0"));
                outputs::mainfn_append(&format!("   sta r2H"));
            }
        }
        "u16" => {
            if from_res.starts_with("#") {
                outputs::mainfn_append(&format!("   lda #<{}", &from_res[1..]));
                outputs::mainfn_append(&format!("   sta r2L"));
                outputs::mainfn_append(&format!("   lda #>{}", &from_res[1..]));
                outputs::mainfn_append(&format!("   sta r2H"));
            } else {
                outputs::mainfn_append(&format!("   lda {from_res}"));
                outputs::mainfn_append(&format!("   sta r2L"));
                outputs::mainfn_append(&format!("   lda {from_res}+1"));
                outputs::mainfn_append(&format!("   sta r2H"));
            }
        }
        _ => {}
    }
    //
    outputs::mainfn_append("   jsr _slice_from");
    outputs::mainfn_append(&format!("   sta {termvar_res}"));
    outputs::mainfn_append("");

    return false;
}

fn as_slice_fromi(part: LinePart) -> bool {
    let lhs_part = part.get_next();
    let lhs = lhs_part.next.clone();
    let rhs_part = lhs_part.get_next();
    let rhs = rhs_part.next.clone();
    let from_part = rhs_part.get_next();
    let from = from_part.next.clone();
    let lhs_res: String;
    let rhs_res: String;
    let from_res: String;
    let from_type: String;

    builtins::mark_as_used("slice_from");

    if !lhs_part.is_varname() {
        println!("ERROR: ln:{} Expected varname, got `{}`", part.ln_no, lhs);
        return true;
    }
    lhs_res = get::var_fullname(&lhs);

    //------------------------------------------------------------------------//
    // Extract the variable name                                              //
    //------------------------------------------------------------------------//
    let vartype: String;
    match outputs::get_vartype(&lhs_res) {
        Some(vtype) => {
            vartype = vtype;
        }
        None => {
            println!("ERROR: ln:{} Undeclared variable `{}`.", part.ln_no, lhs);
            return true;
        }
    }
    if vartype != "slice16" {
        println!(
            "ERROR: ln:{} Expected `slice16` type; got `{}`, which is type `{}`.",
            part.ln_no, lhs, vartype
        );
        return true;
    }

    rhs_res = match outputs::get_fullname_any(&rhs) {
        Some(res) => res,
        None => {
            println!("ERROR: ln:{} Undeclared variable `{}`.", part.ln_no, rhs);
            return true;
        }
    };

    let vartype_rhs: String = match outputs::get_vartype_any(&rhs) {
        Some(vtype) => vtype,
        None => {
            println!("ERROR: ln:{} Undeclared variable `{}`.", part.ln_no, rhs);
            return true;
        }
    };
    if !is_sliceable_type(&vartype_rhs) {
        println!(
            "ERROR: ln:{} Expected a sliceable type; got `{}`, which is type `{}`.",
            part.ln_no, rhs, vartype_rhs
        );
        return true;
    }

    //------------------------------------------------------------------------//
    // Check if the `from` index is an i8 or i16 value                        //
    //------------------------------------------------------------------------//
    if fn_args::is_type_i8(&from_part) {
        from_type = "i8".to_string();
    } else if fn_args::is_type_i16(&from_part) {
        from_type = "i16".to_string();
    } else {
        println!(
            "ERROR: ln:{} Expected an i8 or i16 value; got `{}` instead.",
            part.ln_no, from
        );
        return true;
    }

    match &from_type[..] {
        "i8" => {
            match fn_args::get_i8_value_str(&from_part) {
                Some(val_str) => {
                    from_res = val_str;
                }
                None => {
                    println!(
                        "ERROR: ln:{} Failed to get i8 value of `{}`",
                        part.ln_no, from
                    );
                    return true;
                }
            };
        }
        "u16" => {
            match fn_args::get_i16_value_str(&from_part) {
                Some(val_str) => {
                    from_res = val_str;
                }
                None => {
                    println!(
                        "ERROR: ln:{} Failed to get i16 value of `{}`",
                        part.ln_no, from
                    );
                    return true;
                }
            };
        }
        _ => unreachable!(),
    }

    let termvar_res = get::terminate_fullname();

    outputs::mainfn_append(&format!("   ; slice_from {} {}", lhs, rhs));
    //
    outputs::mainfn_append(&format!("   lda #<{lhs_res}"));
    outputs::mainfn_append("   sta ZP_PTR_1");
    outputs::mainfn_append(&format!("   lda #>{lhs_res}"));
    outputs::mainfn_append("   sta ZP_PTR_1+1");
    //
    outputs::mainfn_append(&format!("   lda #<{rhs_res}"));
    outputs::mainfn_append("   sta ZP_PTR_2");
    outputs::mainfn_append(&format!("   lda #>{rhs_res}"));
    outputs::mainfn_append("   sta ZP_PTR_2+1");
    //
    outputs::mainfn_append(&format!("   lda #1 ; from_ind=int"));
    outputs::mainfn_append(&format!("   sta r4L"));
    //
    // slice arg `from` is stored in r2
    match &from_type[..] {
        "i8" => {
            let high_byte: String = match fn_args::is_iint_value_negative(&from_part) {
                false => "#0".to_string(),
                true => "#$FF".to_string(),
            };
            if from_res.starts_with("#") {
                outputs::mainfn_append(&format!("   lda #{}", &from_res[1..]));
                outputs::mainfn_append(&format!("   sta r2L"));
                outputs::mainfn_append(&format!("   lda {high_byte}"));
                outputs::mainfn_append(&format!("   sta r2H"));
            } else {
                outputs::mainfn_append(&format!("   lda {from_res}"));
                outputs::mainfn_append(&format!("   sta r2L"));
                outputs::mainfn_append(&format!("   lda {high_byte}"));
                outputs::mainfn_append(&format!("   sta r2H"));
            }
        }
        "i16" => {
            if from_res.starts_with("#") {
                outputs::mainfn_append(&format!("   lda #<{}", &from_res[1..]));
                outputs::mainfn_append(&format!("   sta r2L"));
                outputs::mainfn_append(&format!("   lda #>{}", &from_res[1..]));
                outputs::mainfn_append(&format!("   sta r2H"));
            } else {
                outputs::mainfn_append(&format!("   lda {from_res}"));
                outputs::mainfn_append(&format!("   sta r2L"));
                outputs::mainfn_append(&format!("   lda {from_res}+1"));
                outputs::mainfn_append(&format!("   sta r2H"));
            }
        }
        _ => {}
    }
    //
    outputs::mainfn_append("   jsr _slice_from");
    outputs::mainfn_append(&format!("   sta {termvar_res}"));
    outputs::mainfn_append("");

    return false;
}

fn as_slice_to(part: LinePart) -> bool {
    let lhs_part = part.get_next();
    let lhs = lhs_part.next.clone();
    let rhs_part = lhs_part.get_next();
    let rhs = rhs_part.next.clone();
    let to_part = rhs_part.get_next();
    let to = to_part.next.clone();
    let lhs_res: String;
    let rhs_res: String;
    let to_res: String;
    let to_type: String;

    builtins::mark_as_used("slice_to");

    if !lhs_part.is_varname() {
        println!("ERROR: ln:{} Expected varname, got `{}`", part.ln_no, lhs);
        return true;
    }
    lhs_res = get::var_fullname(&lhs);

    //------------------------------------------------------------------------//
    // Extract the variable name                                              //
    //------------------------------------------------------------------------//
    let vartype: String;
    match outputs::get_vartype(&lhs_res) {
        Some(vtype) => {
            vartype = vtype;
        }
        None => {
            println!("ERROR: ln:{} Undeclared variable `{}`.", part.ln_no, lhs);
            return true;
        }
    }
    if vartype != "slice16" {
        println!(
            "ERROR: ln:{} Expected `slice16` type; got `{}`, which is type `{}`.",
            part.ln_no, lhs, vartype
        );
        return true;
    }

    rhs_res = match outputs::get_fullname_any(&rhs) {
        Some(res) => res,
        None => {
            println!("ERROR: ln:{} Undeclared variable `{}`.", part.ln_no, rhs);
            return true;
        }
    };

    let vartype_rhs: String = match outputs::get_vartype_any(&rhs) {
        Some(vtype) => vtype,
        None => {
            println!("ERROR: ln:{} Undeclared variable `{}`.", part.ln_no, rhs);
            return true;
        }
    };
    if !is_sliceable_type(&vartype_rhs) {
        println!(
            "ERROR: ln:{} Expected a sliceable type; got `{}`, which is type `{}`.",
            part.ln_no, rhs, vartype_rhs
        );
        return true;
    }

    //------------------------------------------------------------------------//
    // check if the `to` index is a u8 or u16 value                           //
    //------------------------------------------------------------------------//
    if fn_args::is_type_u8(&to_part) {
        to_type = "u8".to_string();
    } else if fn_args::is_type_u16(&to_part) {
        to_type = "u16".to_string();
    } else {
        println!(
            "ERROR: ln:{} Expected a u8 or u16 value; got `{}` instead.",
            part.ln_no, to
        );
        return true;
    }

    match &to_type[..] {
        "u8" => {
            match fn_args::get_u8_value_str(&to_part) {
                Some(val_str) => {
                    to_res = val_str;
                }
                None => {
                    println!(
                        "ERROR: ln:{} Failed to get u8 value of `{}`",
                        part.ln_no, to
                    );
                    return true;
                }
            };
        }
        "u16" => {
            match fn_args::get_u16_value_str(&to_part) {
                Some(val_str) => {
                    to_res = val_str;
                }
                None => {
                    println!(
                        "ERROR: ln:{} Failed to get u16 value of `{}`",
                        part.ln_no, to
                    );
                    return true;
                }
            };
        }
        _ => unreachable!(),
    }

    let termvar_res = get::terminate_fullname();

    outputs::mainfn_append(&format!("   ; slice_to {} {}", lhs, rhs));
    //
    outputs::mainfn_append(&format!("   lda #<{lhs_res}"));
    outputs::mainfn_append("   sta ZP_PTR_1");
    outputs::mainfn_append(&format!("   lda #>{lhs_res}"));
    outputs::mainfn_append("   sta ZP_PTR_1+1");
    //
    outputs::mainfn_append(&format!("   lda #<{rhs_res}"));
    outputs::mainfn_append("   sta ZP_PTR_2");
    outputs::mainfn_append(&format!("   lda #>{rhs_res}"));
    outputs::mainfn_append("   sta ZP_PTR_2+1");
    //
    outputs::mainfn_append(&format!("   lda #0 ; to_ind=uint"));
    outputs::mainfn_append(&format!("   sta r4H"));
    //
    // slice arg `to` is stored in r3
    match &to_type[..] {
        "u8" => {
            if to_res.starts_with("#") {
                outputs::mainfn_append(&format!("   lda #{}", &to_res[1..]));
                outputs::mainfn_append(&format!("   sta r3L"));
                outputs::mainfn_append(&format!("   lda #0"));
                outputs::mainfn_append(&format!("   sta r3H"));
            } else {
                outputs::mainfn_append(&format!("   lda {to_res}"));
                outputs::mainfn_append(&format!("   sta r3L"));
                outputs::mainfn_append(&format!("   lda #0"));
                outputs::mainfn_append(&format!("   sta r3H"));
            }
        }
        "u16" => {
            if to_res.starts_with("#") {
                outputs::mainfn_append(&format!("   lda #<{}", &to_res[1..]));
                outputs::mainfn_append(&format!("   sta r3L"));
                outputs::mainfn_append(&format!("   lda #>{}", &to_res[1..]));
                outputs::mainfn_append(&format!("   sta r3H"));
            } else {
                outputs::mainfn_append(&format!("   lda {to_res}"));
                outputs::mainfn_append(&format!("   sta r3L"));
                outputs::mainfn_append(&format!("   lda {to_res}+1"));
                outputs::mainfn_append(&format!("   sta r3H"));
            }
        }
        _ => {}
    }
    //
    outputs::mainfn_append("   jsr _slice_to");
    outputs::mainfn_append(&format!("   sta {termvar_res}"));
    outputs::mainfn_append("");

    return false;
}

fn as_slice_toi(part: LinePart) -> bool {
    let lhs_part = part.get_next();
    let lhs = lhs_part.next.clone();
    let rhs_part = lhs_part.get_next();
    let rhs = rhs_part.next.clone();
    let to_part = rhs_part.get_next();
    let to = to_part.next.clone();
    let lhs_res: String;
    let rhs_res: String;
    let to_res: String;
    let to_type: String;

    builtins::mark_as_used("slice_to");

    if !lhs_part.is_varname() {
        println!("ERROR: ln:{} Expected varname, got `{}`", part.ln_no, lhs);
        return true;
    }
    lhs_res = get::var_fullname(&lhs);

    //------------------------------------------------------------------------//
    // Extract the variable name                                              //
    //------------------------------------------------------------------------//
    let vartype: String;
    match outputs::get_vartype(&lhs_res) {
        Some(vtype) => {
            vartype = vtype;
        }
        None => {
            println!("ERROR: ln:{} Undeclared variable `{}`.", part.ln_no, lhs);
            return true;
        }
    }
    if vartype != "slice16" {
        println!(
            "ERROR: ln:{} Expected `slice16` type; got `{}`, which is type `{}`.",
            part.ln_no, lhs, vartype
        );
        return true;
    }

    rhs_res = match outputs::get_fullname_any(&rhs) {
        Some(res) => res,
        None => {
            println!("ERROR: ln:{} Undeclared variable `{}`.", part.ln_no, rhs);
            return true;
        }
    };

    let vartype_rhs: String = match outputs::get_vartype_any(&rhs) {
        Some(vtype) => vtype,
        None => {
            println!("ERROR: ln:{} Undeclared variable `{}`.", part.ln_no, rhs);
            return true;
        }
    };
    if !is_sliceable_type(&vartype_rhs) {
        println!(
            "ERROR: ln:{} Expected a sliceable type; got `{}`, which is type `{}`.",
            part.ln_no, rhs, vartype_rhs
        );
        return true;
    }

    //------------------------------------------------------------------------//
    // check if the `to` index is an i8 or i16 value                          //
    //------------------------------------------------------------------------//
    if fn_args::is_type_i8(&to_part) {
        to_type = "i8".to_string();
    } else if fn_args::is_type_i16(&to_part) {
        to_type = "i16".to_string();
    } else {
        println!(
            "ERROR: ln:{} Expected an i8 or i16 value; got `{}` instead.",
            part.ln_no, to
        );
        return true;
    }

    match &to_type[..] {
        "i8" => {
            match fn_args::get_i8_value_str(&to_part) {
                Some(val_str) => {
                    to_res = val_str;
                }
                None => {
                    println!(
                        "ERROR: ln:{} Failed to get i8 value of `{}`",
                        part.ln_no, to
                    );
                    return true;
                }
            };
        }
        "i16" => {
            match fn_args::get_i16_value_str(&to_part) {
                Some(val_str) => {
                    to_res = val_str;
                }
                None => {
                    println!(
                        "ERROR: ln:{} Failed to get i16 value of `{}`",
                        part.ln_no, to
                    );
                    return true;
                }
            };
        }
        _ => unreachable!(),
    }

    let termvar_res = get::terminate_fullname();

    outputs::mainfn_append(&format!("   ; slice_toi {} {}", lhs, rhs));
    //
    outputs::mainfn_append(&format!("   lda #<{lhs_res}"));
    outputs::mainfn_append("   sta ZP_PTR_1");
    outputs::mainfn_append(&format!("   lda #>{lhs_res}"));
    outputs::mainfn_append("   sta ZP_PTR_1+1");
    //
    outputs::mainfn_append(&format!("   lda #<{rhs_res}"));
    outputs::mainfn_append("   sta ZP_PTR_2");
    outputs::mainfn_append(&format!("   lda #>{rhs_res}"));
    outputs::mainfn_append("   sta ZP_PTR_2+1");
    //
    outputs::mainfn_append(&format!("   lda #1 ; to_ind=int"));
    outputs::mainfn_append(&format!("   sta r4H"));
    //
    // slice arg `to` is stored in r3
    match &to_type[..] {
        "i8" => {
            let high_byte: String = match fn_args::is_iint_value_negative(&to_part) {
                false => "#0".to_string(),
                true => "#$FF".to_string(),
            };

            if to_res.starts_with("#") {
                outputs::mainfn_append(&format!("   lda #{}", &to_res[1..]));
                outputs::mainfn_append(&format!("   sta r3L"));
                outputs::mainfn_append(&format!("   lda {high_byte}"));
                outputs::mainfn_append(&format!("   sta r3H"));
            } else {
                outputs::mainfn_append(&format!("   lda {to_res}"));
                outputs::mainfn_append(&format!("   sta r3L"));
                outputs::mainfn_append(&format!("   lda {high_byte}"));
                outputs::mainfn_append(&format!("   sta r3H"));
            }
        }
        "i16" => {
            if to_res.starts_with("#") {
                outputs::mainfn_append(&format!("   lda #<{}", &to_res[1..]));
                outputs::mainfn_append(&format!("   sta r3L"));
                outputs::mainfn_append(&format!("   lda #>{}", &to_res[1..]));
                outputs::mainfn_append(&format!("   sta r3H"));
            } else {
                outputs::mainfn_append(&format!("   lda {to_res}"));
                outputs::mainfn_append(&format!("   sta r3L"));
                outputs::mainfn_append(&format!("   lda {to_res}+1"));
                outputs::mainfn_append(&format!("   sta r3H"));
            }
        }
        _ => {}
    }
    //
    outputs::mainfn_append("   jsr _slice_to");
    outputs::mainfn_append(&format!("   sta {termvar_res}"));
    outputs::mainfn_append("");

    return false;
}

pub fn now(part: LinePart) -> bool {
    match &part.next[..] {
        "slice_xy" => {
            return as_slice_xy(part);
        }
        "slice_xiy" => {
            return as_slice_xiy(part);
        }
        "slice_xyi" => {
            return as_slice_xyi(part);
        }
        "slice_xiyi" => {
            return as_slice_xiyi(part);
        }
        "slice_all" => {
            return as_slice_all(part);
        }
        "slice_from" => {
            return as_slice_from(part);
        }
        "slice_fromi" => {
            return as_slice_fromi(part);
        }
        "slice_to" => {
            return as_slice_to(part);
        }
        "slice_toi" => {
            return as_slice_toi(part);
        }
        _ => {
            println!(
                "ERROR: ln:{} Unhandled builtin function variant `{}`.",
                part.ln_no, part.next
            );
            return true;
        }
    }
}
