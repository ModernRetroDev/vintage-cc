use crate::vll::builtins;
use crate::vll::get;
use crate::vll::outputs;

use crate::vll::line_part::LinePart;

use crate::vll::errmsg::errmsg;
use crate::vll::errmsg::VError;

fn as_type_arr8(part: LinePart, safe_op: bool) -> Result<(), VError> {
    let ptrname = part.get_next().next;
    let ptrname_part = part.get_next();
    let array = ptrname_part.get_next().next;
    let array_part = ptrname_part.get_next();
    let index = array_part.get_next().next;
    let index_part = array_part.get_next();
    let ptrname_res: String;
    let index_res: String;
    let mut array_res: String;
    let mut unsafe_tag: String = "".to_string();

    if !safe_op {
        unsafe_tag = "__unsafe".to_string();
    }

    //------------------------------------------------------------------------//
    // Check for input errors.                                                //
    //------------------------------------------------------------------------//
    if !ptrname_part.is_varname() {
        return errmsg(part.ln_no, &format!("Expected varname, got `{}`", ptrname));
    }

    if !array_part.is_varname() {
        return errmsg(
            part.ln_no,
            &format!("Invalid input. Expected arr8 var; got `{}`", array),
        );
    }

    //------------------------------------------------------------------------//
    // Extract the variable name                                              //
    //------------------------------------------------------------------------//
    ptrname_res = get::var_fullname(&ptrname);
    match outputs::get_vartype(&ptrname_res) {
        Some(vtype) => {
            if !(vtype == "ptr" || vtype.ends_with(":ptr")) {
                return errmsg(
                    part.ln_no,
                    &format!(
                        "Expected a ptr type; got `{}`, which is type `{}`",
                        ptrname, vtype
                    ),
                );
            }
        }
        None => {}
    }

    //------------------------------------------------------------------------//
    // Extract the array name                                                 //
    //------------------------------------------------------------------------//
    array_res = get::arr8_fullname(&array);

    let array_btype: String = match outputs::get_arr8type(&array_res) {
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

    let ref_fn_str: String = match &array_btype[..] {
        "u8" => {
            builtins::mark_as_used(&format!("ref__arr8{}", unsafe_tag));
            format!("_ref__arr8{}", unsafe_tag)
        }
        "u16" => {
            builtins::mark_as_used(&format!("ref__arr8_2b{}", unsafe_tag));
            format!("_ref__arr8_2b{}", unsafe_tag)
        }
        "u24" => {
            builtins::mark_as_used(&format!("ref__arr8_3b{}", unsafe_tag));
            format!("_ref__arr8_3b{}", unsafe_tag)
        }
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
    if index_part.is_varname() {
        index_res = get::var_fullname(&index);

        match outputs::get_vartype(&index_res) {
            Some(vtype) => {
                if vtype != "u8" {
                    _ = errmsg(
                        part.ln_no,
                        &format!(
                            "Expected a u8 type; got `{}`, which is type `{}`",
                            index, vtype
                        ),
                    )
                }
            }
            None => {}
        }
    } else {
        index_res = format!("#{}", index);
    }

    outputs::mainfn_append(&format!("   ; ref__arr8 {} {} {}", ptrname, array, index));
    //
    outputs::mainfn_append(&format!("   lda #<{}", ptrname_res));
    outputs::mainfn_append("   sta ZP_PTR_1");
    outputs::mainfn_append(&format!("   lda #>{}", ptrname_res));
    outputs::mainfn_append("   sta ZP_PTR_1+1");

    outputs::mainfn_append(&format!("   lda #<{}", array_res));
    outputs::mainfn_append("   sta ZP_PTR_2");
    outputs::mainfn_append(&format!("   lda #>{}", array_res));
    outputs::mainfn_append("   sta ZP_PTR_2+1");
    //
    if index_res.starts_with("#") {
        outputs::mainfn_append(&format!("   lda #<{}", &index_res[1..]));
        outputs::mainfn_append("   sta r0");
    } else {
        outputs::mainfn_append(&format!("   lda {index_res}"));
        outputs::mainfn_append("   sta r0");
    }
    //
    outputs::mainfn_append(&format!("   jsr {ref_fn_str}"));
    if safe_op {
        let errvar_res = get::errvar_fullname();
        outputs::mainfn_append(&format!("   sta {errvar_res}"));
    }
    outputs::mainfn_append("");

    return Ok(());
}

fn as_type_arr16(part: LinePart, safe_op: bool) -> Result<(), VError> {
    let ptrname = part.get_next().next;
    let ptrname_part = part.get_next();
    let array = ptrname_part.get_next().next;
    let array_part = ptrname_part.get_next();
    let index = array_part.get_next().next;
    let index_part = array_part.get_next();
    let ptrname_res: String;
    let index_res: String;
    let array_btype: String;
    let mut array_res: String;
    let mut unsafe_tag: String = "".to_string();

    if !safe_op {
        unsafe_tag = "__unsafe".to_string();
    }

    //------------------------------------------------------------------------//
    // Check for input errors.                                                //
    //------------------------------------------------------------------------//
    if !ptrname_part.is_varname() {
        return errmsg(part.ln_no, &format!("Expected varname, got `{}`", ptrname));
    }

    if !array_part.is_varname() {
        return errmsg(
            part.ln_no,
            &format!("Invalid input. Expected arr16 var; got `{}`", array),
        );
    }

    //------------------------------------------------------------------------//
    // Extract the variable name                                              //
    //------------------------------------------------------------------------//
    ptrname_res = get::var_fullname(&ptrname);
    match outputs::get_vartype(&ptrname_res) {
        Some(vtype) => {
            if !(vtype == "ptr" || vtype.ends_with(":ptr")) {
                return errmsg(
                    part.ln_no,
                    &format!(
                        "Expected a ptr type; got `{}`, which is type `{}`",
                        ptrname, vtype
                    ),
                );
            }
        }
        None => {}
    }

    //------------------------------------------------------------------------//
    // Extract the array name                                                 //
    //------------------------------------------------------------------------//
    array_res = get::arr16_fullname(&array);

    if outputs::get_arr16type(&array_res).is_none() {
        array_res = get::var_fullname(&array);

        let vtype: String = match outputs::get_vartype(&array_res) {
            Some(vt) => vt,
            None => {
                return errmsg(
                    part.ln_no,
                    &format!("Expected an arr16 type; got `{}` instead", array),
                );
            }
        };
        let vtype_stop = vtype.len() - 4;
        array_btype = vtype[6..vtype_stop].to_string();
    } else {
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

    let ref_fn_str: String = match &array_btype[..] {
        "u8" | "i8" => {
            builtins::mark_as_used(&format!("ref__arr16{}", unsafe_tag));
            format!("_ref__arr16{}", unsafe_tag)
        }
        "u16" | "i16" => {
            builtins::mark_as_used(&format!("ref__arr16_2b{}", unsafe_tag));
            format!("_ref__arr16_2b{}", unsafe_tag)
        }
        "u24" | "i24" => {
            builtins::mark_as_used(&format!("ref__arr16_3b{}", unsafe_tag));
            format!("_ref__arr16_3b{}", unsafe_tag)
        }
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
    if index_part.is_varname() {
        index_res = get::var_fullname(&index);

        match outputs::get_vartype(&index_res) {
            Some(vtype) => {
                if vtype != "u16" {
                    _ = errmsg(
                        part.ln_no,
                        &format!(
                            "Expected a u16 type; got `{}`, which is type `{}`",
                            index, vtype
                        ),
                    )
                }
            }
            None => {}
        }
    } else {
        index_res = format!("#{}", index);
    }

    outputs::mainfn_append(&format!("   ; ref__arr16 {} {} {}", ptrname, array, index));
    //
    outputs::mainfn_append(&format!("   lda #<{}", ptrname_res));
    outputs::mainfn_append("   sta ZP_PTR_1");
    outputs::mainfn_append(&format!("   lda #>{}", ptrname_res));
    outputs::mainfn_append("   sta ZP_PTR_1+1");

    outputs::mainfn_append(&format!("   lda #<{}", array_res));
    outputs::mainfn_append("   sta ZP_PTR_2");
    outputs::mainfn_append(&format!("   lda #>{}", array_res));
    outputs::mainfn_append("   sta ZP_PTR_2+1");
    //
    if index_res.starts_with("#") {
        outputs::mainfn_append(&format!("   lda #<{}", &index_res[1..]));
        outputs::mainfn_append("   sta r0");
        outputs::mainfn_append(&format!("   lda #>{}", &index_res[1..]));
        outputs::mainfn_append("   sta r0+1");
    } else {
        outputs::mainfn_append(&format!("   lda {index_res}"));
        outputs::mainfn_append("   sta r0");
        outputs::mainfn_append(&format!("   lda {index_res}+1"));
        outputs::mainfn_append("   sta r0+1");
    }
    //
    outputs::mainfn_append(&format!("   jsr {ref_fn_str}"));
    if safe_op {
        let errvar_res = get::errvar_fullname();
        outputs::mainfn_append(&format!("   sta {errvar_res}"));
    }
    outputs::mainfn_append("");

    return Ok(());
}

fn as_type_slice16(part: LinePart, safe_op: bool) -> Result<(), VError> {
    let ptrname = part.get_next().next;
    let ptrname_part = part.get_next();
    let slice = ptrname_part.get_next().next;
    let slice_part = ptrname_part.get_next();
    let index = slice_part.get_next().next;
    let index_part = slice_part.get_next();
    let ptrname_res: String;
    let index_res: String;
    let slice_btype: String;
    let slice_vtype: String;
    let slice_res: String;
    let mut unsafe_tag: String = "".to_string();

    if !safe_op {
        unsafe_tag = "__unsafe".to_string();
    }

    //------------------------------------------------------------------------//
    // Check for input errors.                                                //
    //------------------------------------------------------------------------//
    if !ptrname_part.is_varname() {
        return errmsg(part.ln_no, &format!("Expected varname, got `{}`", ptrname));
    }

    if !slice_part.is_varname() {
        return errmsg(
            part.ln_no,
            &format!("Invalid input. Expected slice16 var; got `{}`", slice),
        );
    }

    slice_vtype = match outputs::get_vartype_any(&slice) {
        Some(res) => res,
        None => {
            return errmsg(part.ln_no, &format!("Undeclared variable `{}`.", slice));
        }
    };

    if slice_vtype != "slice16" {
        return errmsg(
            part.ln_no,
            &format!("Invalid input. Expected slice16 var; got `{}`", slice_vtype),
        );
    }

    //------------------------------------------------------------------------//
    // Extract the variable name                                              //
    //------------------------------------------------------------------------//
    ptrname_res = get::var_fullname(&ptrname);
    match outputs::get_vartype(&ptrname_res) {
        Some(vtype) => {
            if !(vtype == "ptr" || vtype.ends_with(":ptr")) {
                return errmsg(
                    part.ln_no,
                    &format!(
                        "Expected a ptr type; got `{}`, which is type `{}`",
                        ptrname, vtype
                    ),
                );
            }
        }
        None => {}
    }

    //------------------------------------------------------------------------//
    // Extract the slice name                                                 //
    //------------------------------------------------------------------------//
    slice_res = match outputs::get_fullname_any(&slice) {
        Some(res) => res,
        None => {
            return errmsg(part.ln_no, &format!("Undeclared variable `{}`.", slice));
        }
    };

    slice_btype = match outputs::get_basetype_any(&slice) {
        Some(res) => res,
        None => {
            return errmsg(part.ln_no, &format!("Undeclared variable `{}`.", slice));
        }
    };

    let ref_fn_str: String = match &slice_btype[..] {
        "u8" | "i8" | "bool" | "char" | "str" => {
            builtins::mark_as_used(&format!("ref__arr16{}", unsafe_tag));
            format!("_ref__arr16{}", unsafe_tag)
        }
        "u16" | "i16" => {
            builtins::mark_as_used(&format!("ref__arr16_2b{}", unsafe_tag));
            format!("_ref__arr16_2b{}", unsafe_tag)
        }
        "u24" | "i24" => {
            builtins::mark_as_used(&format!("ref__arr16_3b{}", unsafe_tag));
            format!("_ref__arr16_3b{}", unsafe_tag)
        }
        _ => {
            return errmsg(
                part.ln_no,
                &format!("Unhandled basetype `{}`, for reference.", slice_btype),
            );
        }
    };

    //------------------------------------------------------------------------//
    // Extract the slice index                                                //
    //------------------------------------------------------------------------//
    if index_part.is_varname() {
        index_res = get::var_fullname(&index);

        match outputs::get_vartype(&index_res) {
            Some(vtype) => {
                if vtype != "u16" {
                    _ = errmsg(
                        part.ln_no,
                        &format!(
                            "Expected a u16 type; got `{}`, which is type `{}`",
                            index, vtype
                        ),
                    )
                }
            }
            None => {}
        }
    } else {
        index_res = format!("#{}", index);
    }

    outputs::mainfn_append(&format!(
        "   ; ref__slice16 {} {} {}",
        ptrname, slice, index
    ));
    //
    outputs::mainfn_append(&format!("   lda #<{}", ptrname_res));
    outputs::mainfn_append("   sta ZP_PTR_1");
    outputs::mainfn_append(&format!("   lda #>{}", ptrname_res));
    outputs::mainfn_append("   sta ZP_PTR_1+1");

    outputs::mainfn_append(&format!("   lda #<{}", slice_res));
    outputs::mainfn_append("   sta ZP_PTR_2");
    outputs::mainfn_append(&format!("   lda #>{}", slice_res));
    outputs::mainfn_append("   sta ZP_PTR_2+1");
    //
    if index_res.starts_with("#") {
        outputs::mainfn_append(&format!("   lda #<{}", &index_res[1..]));
        outputs::mainfn_append("   sta r0");
        outputs::mainfn_append(&format!("   lda #>{}", &index_res[1..]));
        outputs::mainfn_append("   sta r0+1");
    } else {
        outputs::mainfn_append(&format!("   lda {index_res}"));
        outputs::mainfn_append("   sta r0");
        outputs::mainfn_append(&format!("   lda {index_res}+1"));
        outputs::mainfn_append("   sta r0+1");
    }
    //
    outputs::mainfn_append(&format!("   jsr {ref_fn_str}"));
    if safe_op {
        let errvar_res = get::errvar_fullname();
        outputs::mainfn_append(&format!("   sta {errvar_res}"));
    }
    outputs::mainfn_append("");

    return Ok(());
}

fn as_type_str8(part: LinePart, safe_op: bool) -> Result<(), VError> {
    let ptrname = part.get_next().next;
    let ptrname_part = part.get_next();
    let string = ptrname_part.get_next().next;
    let string_part = ptrname_part.get_next();
    let index = string_part.get_next().next;
    let index_part = string_part.get_next();
    let ptrname_res: String;
    let index_res: String;
    let string_res: String;
    let mut unsafe_tag: String = "".to_string();
    let ref_fn_str: String;

    if !safe_op {
        unsafe_tag = "__unsafe".to_string();
    }

    builtins::mark_as_used(&format!("ref__arr8{}", unsafe_tag));
    ref_fn_str = format!("_ref__arr8{}", unsafe_tag);

    //------------------------------------------------------------------------//
    // Check for input errors.                                                //
    //------------------------------------------------------------------------//
    if !ptrname_part.is_varname() {
        return errmsg(part.ln_no, &format!("Expected varname, got `{}`", ptrname));
    }

    if !string_part.is_varname() {
        return errmsg(
            part.ln_no,
            &format!("Invalid input. Expected str8 var; got `{}`", string),
        );
    }

    //------------------------------------------------------------------------//
    // Extract the variable name                                              //
    //------------------------------------------------------------------------//
    ptrname_res = get::var_fullname(&ptrname);
    match outputs::get_vartype(&ptrname_res) {
        Some(vtype) => {
            if !(vtype == "ptr" || vtype.ends_with(":ptr")) {
                return errmsg(
                    part.ln_no,
                    &format!(
                        "Expected a ptr type; got `{}`, which is type `{}`",
                        ptrname, vtype
                    ),
                );
            }
        }
        None => {}
    }

    //------------------------------------------------------------------------//
    // Extract the string name                                                //
    //------------------------------------------------------------------------//
    string_res = get::var_fullname(&string);

    //------------------------------------------------------------------------//
    // Extract the string index                                               //
    //------------------------------------------------------------------------//
    if index_part.is_varname() {
        index_res = get::var_fullname(&index);

        match outputs::get_vartype(&index_res) {
            Some(vtype) => {
                if vtype != "u8" {
                    _ = errmsg(
                        part.ln_no,
                        &format!(
                            "Expected a u8 type; got `{}`, which is type `{}`",
                            index, vtype
                        ),
                    )
                }
            }
            None => {}
        }
    } else {
        index_res = format!("#{}", index);
    }

    outputs::mainfn_append(&format!("   ; ref__str8 {} {} {}", ptrname, string, index));
    //
    outputs::mainfn_append(&format!("   lda #<{}", ptrname_res));
    outputs::mainfn_append("   sta ZP_PTR_1");
    outputs::mainfn_append(&format!("   lda #>{}", ptrname_res));
    outputs::mainfn_append("   sta ZP_PTR_1+1");

    outputs::mainfn_append(&format!("   lda #<{}", string_res));
    outputs::mainfn_append("   sta ZP_PTR_2");
    outputs::mainfn_append(&format!("   lda #>{}", string_res));
    outputs::mainfn_append("   sta ZP_PTR_2+1");
    //
    if index_res.starts_with("#") {
        outputs::mainfn_append(&format!("   lda #<{}", &index_res[1..]));
        outputs::mainfn_append("   sta r0");
    } else {
        outputs::mainfn_append(&format!("   lda {index_res}"));
        outputs::mainfn_append("   sta r0");
    }
    //
    outputs::mainfn_append(&format!("   jsr {ref_fn_str}"));
    if safe_op {
        let errvar_res = get::errvar_fullname();
        outputs::mainfn_append(&format!("   sta {errvar_res}"));
    }
    outputs::mainfn_append("");

    return Ok(());
}

fn as_type_str16(part: LinePart, safe_op: bool) -> Result<(), VError> {
    let ptrname = part.get_next().next;
    let ptrname_part = part.get_next();
    let string = ptrname_part.get_next().next;
    let string_part = ptrname_part.get_next();
    let index = string_part.get_next().next;
    let index_part = string_part.get_next();
    let ptrname_res: String;
    let index_res: String;
    let string_res: String;
    let mut unsafe_tag: String = "".to_string();
    let ref_fn_str: String;

    if !safe_op {
        unsafe_tag = "__unsafe".to_string();
    }

    builtins::mark_as_used(&format!("ref__arr16{}", unsafe_tag));
    ref_fn_str = format!("_ref__arr16{}", unsafe_tag);

    //------------------------------------------------------------------------//
    // Check for input errors.                                                //
    //------------------------------------------------------------------------//
    if !ptrname_part.is_varname() {
        return errmsg(part.ln_no, &format!("Expected varname, got `{}`", ptrname));
    }

    if !string_part.is_varname() {
        return errmsg(
            part.ln_no,
            &format!("Invalid input. Expected str16 var; got `{}`", string),
        );
    }

    //------------------------------------------------------------------------//
    // Extract the variable name                                              //
    //------------------------------------------------------------------------//
    ptrname_res = get::var_fullname(&ptrname);
    match outputs::get_vartype(&ptrname_res) {
        Some(vtype) => {
            if !(vtype == "ptr" || vtype.ends_with(":ptr")) {
                return errmsg(
                    part.ln_no,
                    &format!(
                        "Expected a ptr type; got `{}`, which is type `{}`",
                        ptrname, vtype
                    ),
                );
            }
        }
        None => {}
    }

    //------------------------------------------------------------------------//
    // Extract the string name                                                //
    //------------------------------------------------------------------------//
    string_res = get::var_fullname(&string);

    //------------------------------------------------------------------------//
    // Extract the string index                                               //
    //------------------------------------------------------------------------//
    if index_part.is_varname() {
        index_res = get::var_fullname(&index);

        match outputs::get_vartype(&index_res) {
            Some(vtype) => {
                if vtype != "u16" {
                    _ = errmsg(
                        part.ln_no,
                        &format!(
                            "Expected a u16 type; got `{}`, which is type `{}`",
                            index, vtype
                        ),
                    )
                }
            }
            None => {}
        }
    } else {
        index_res = format!("#{}", index);
    }

    outputs::mainfn_append(&format!("   ; ref__str16 {} {} {}", ptrname, string, index));
    //
    outputs::mainfn_append(&format!("   lda #<{}", ptrname_res));
    outputs::mainfn_append("   sta ZP_PTR_1");
    outputs::mainfn_append(&format!("   lda #>{}", ptrname_res));
    outputs::mainfn_append("   sta ZP_PTR_1+1");

    outputs::mainfn_append(&format!("   lda #<{}", string_res));
    outputs::mainfn_append("   sta ZP_PTR_2");
    outputs::mainfn_append(&format!("   lda #>{}", string_res));
    outputs::mainfn_append("   sta ZP_PTR_2+1");
    //
    if index_res.starts_with("#") {
        outputs::mainfn_append(&format!("   lda #<{}", &index_res[1..]));
        outputs::mainfn_append("   sta r0");
        outputs::mainfn_append(&format!("   lda #>{}", &index_res[1..]));
        outputs::mainfn_append("   sta r0+1");
    } else {
        outputs::mainfn_append(&format!("   lda {index_res}"));
        outputs::mainfn_append("   sta r0");
        outputs::mainfn_append(&format!("   lda {index_res}+1"));
        outputs::mainfn_append("   sta r0+1");
    }
    //
    outputs::mainfn_append(&format!("   jsr {ref_fn_str}"));
    if safe_op {
        let termvar_res = get::terminate_fullname();
        outputs::mainfn_append(&format!("   sta {termvar_res}"));
    }
    outputs::mainfn_append("");

    return Ok(());
}

pub fn now(part: LinePart) -> Result<(), VError> {
    match &part.next[..] {
        "ref__arr8" => return as_type_arr8(part, true),
        "ref__arr8__unsafe" => return as_type_arr8(part, false),
        "ref__arr16" => return as_type_arr16(part, true),
        "ref__arr16__unsafe" => return as_type_arr16(part, false),
        "ref__slice16" => return as_type_slice16(part, true),
        "ref__slice16__unsafe" => return as_type_slice16(part, false),
        "ref__str8" => return as_type_str8(part, true),
        "ref__str8__unsafe" => return as_type_str8(part, false),
        "ref__str16" => return as_type_str16(part, true),
        "ref__str16__unsafe" => return as_type_str16(part, false),
        _ => {
            return errmsg(
                part.ln_no,
                &format!("Unhandled builtin function variant `{}`.", part.next),
            );
        }
    }
}
