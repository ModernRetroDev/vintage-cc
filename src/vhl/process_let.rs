use crate::vhl::fn_args;
use crate::vhl::outputs;

use crate::vhl::errmsg::errmsg;
use crate::vhl::line_part;
use crate::vhl::line_part::LinePart;

fn get_array_basetype(arrtype: &str) -> String {
    let substr: String = arrtype[1..].to_string();
    let mut btype: String = "".to_string();
    let mut collect: bool = false;

    for c in substr.chars() {
        if c == ']' {
            collect = true;
            continue;
        }
        if collect {
            btype.push(c);
        }
    }
    return btype;
}

fn get_array_length(arrtype: &str) -> String {
    let substr: String = arrtype[1..].to_string();
    let mut alen: String = "".to_string();

    for c in substr.chars() {
        if c == ']' {
            break;
        }

        alen.push(c);
    }
    return alen;
}

fn count_array_init_len(ival: &str) -> usize {
    return ival.chars().filter(|c| *c == ',').count() + 1;
}

fn get_slice_basetype(arrtype: &str) -> String {
    return arrtype[1..].to_string();
}

fn as_type_array(
    ln_no: u64,
    varname: &str,
    arrtype: &str,
    init_val: Option<String>,
    is_mutable: bool,
) -> bool {
    let assigned: bool;
    let btype: String;
    let mut alen: String;
    let array_sz: u8;
    let is_uint: bool;
    let mut len_specified: bool = false;
    let mut uval: usize = 0;
    let mut initlen: usize = 0;
    let mut is_undef: bool = false;
    let mutable_elems: bool = true;
    let in_main_fn: bool;

    if outputs::get_active_fn() == "main" {
        in_main_fn = true;
    } else {
        in_main_fn = false;
    }

    btype = get_array_basetype(arrtype);
    alen = get_array_length(arrtype);

    // see if the length is a unit value
    if alen != "" {
        match alen.parse::<usize>() {
            Ok(val) => {
                uval = val;
                is_uint = true;
                len_specified = true;
            }
            Err(_) => {
                is_uint = false;
            }
        }
    } else {
        is_uint = false;
    }

    if !len_specified {
        match init_val {
            Some(ref ival) => {
                if ival == "undef" {
                    errmsg(
                        ln_no,
                        &format!("Undefined arrays must have a length specified"),
                    );
                    return true;
                } else {
                    let ival_ss = ival[1..ival.len() - 1].to_string();
                    // strip out any contained spaces within the array values
                    let ival_ss_trim = ival_ss.replace(" ", "");
                    initlen = count_array_init_len(&ival_ss_trim);
                }
            }
            None => {
                errmsg(
                    ln_no,
                    &format!("Arrays must have at least a length specified or initial value"),
                );
                return true;
            }
        }
        uval = initlen;
        alen = format!("{}", initlen);
    } else {
        match init_val {
            Some(ref ival) => {
                if ival != "undef" {
                    let ival_ss = ival[1..ival.len() - 1].to_string();
                    // strip out any contained spaces within the array values
                    let ival_ss_trim = ival_ss.replace(" ", "");
                    initlen = count_array_init_len(&ival_ss_trim);
                }
            }
            None => {}
        }
    }
    let basetype_str = &btype[..];
    match basetype_str {
        "u8" => {}
        "u16" => {}
        "u24" => {}
        _ => {
            errmsg(
                ln_no,
                &format!("Unsupported base type `{}` in array.", btype),
            );
            return true;
        }
    }

    if uval <= 0xFF + 1 {
        array_sz = 8;
        match init_val {
            Some(ival) => {
                if ival == "undef" {
                    is_undef = true;
                    outputs::lines_vardecl_push(&format!(
                        "    arr8__{},{} {}",
                        btype, alen, varname
                    ));
                    outputs::lines_vardef_push(&format!("    set_length__arr8 .{} 0", varname));
                } else {
                    let ival_ss = ival[1..ival.len() - 1].to_string();
                    // strip out any contained spaces within the array values
                    let ival_ss_trim = ival_ss.replace(" ", "");
                    // let ival_len = count_array_init_len(&ival_ss_trim);

                    if !in_main_fn {
                        outputs::lines_vardecl_push(&format!(
                            "    arr8__{},{} _init_{} = {}",
                            btype, initlen, varname, ival_ss_trim
                        ));
                        outputs::lines_vardef_push(&format!(
                            "    clone__arr8 .{} ._init_{}",
                            varname, varname
                        ));
                    }
                    outputs::lines_vardecl_push(&format!(
                        "    arr8__{},{} {} = {}",
                        btype, alen, varname, ival_ss_trim
                    ));
                }
                assigned = true;
            }
            None => {
                assigned = false;
                outputs::lines_vardecl_push(&format!("    arr8__{},{} {}", btype, alen, varname));
                // outputs::lines_vardef_push(&format!("    set_length__arr8 .{} 0",
                //     varname));
            }
        }
    } else if uval <= 0xFFFF + 1 {
        array_sz = 16;
        match init_val {
            Some(ival) => {
                if ival == "undef" {
                    is_undef = true;
                    outputs::lines_vardecl_push(&format!(
                        "    arr16__{},{} {}",
                        btype, alen, varname
                    ));
                    outputs::lines_vardef_push(&format!("    set_length__arr16 .{} 0", varname));
                } else {
                    let ival_ss = ival[1..ival.len() - 1].to_string();
                    // strip out any contained spaces within the array values
                    let ival_ss_trim = ival_ss.replace(" ", "");
                    // let ival_len = count_array_init_len(&ival_ss_trim);

                    if !in_main_fn {
                        outputs::lines_vardecl_push(&format!(
                            "    arr16__{},{} _init_{} = {}",
                            btype, initlen, varname, ival_ss_trim
                        ));
                        outputs::lines_vardef_push(&format!(
                            "    clone__arr16 .{} ._init_{}",
                            varname, varname
                        ));
                    }
                    outputs::lines_vardecl_push(&format!(
                        "    arr16__{},{} {} = {}",
                        btype, alen, varname, ival_ss_trim
                    ));
                }
                assigned = true;
            }
            None => {
                assigned = false;
                outputs::lines_vardecl_push(&format!("    arr16__{},{} {}", btype, alen, varname));
                // outputs::lines_vardef_push(&format!("    set_length__arr16 .{} 0",
                //     varname));
            }
        }
    } else {
        errmsg(
            ln_no,
            &format!("Array length `{}` beyond maximum supported value.", alen),
        );
        return true;
    }

    if is_undef {
        // not actively initialized; must have an array size
        if !len_specified {
            errmsg(
                ln_no,
                &format!("Undefined arrays must have an array length specified"),
            );
            return true;
        }
    } else if !assigned {
        // not actively initialized; must have an array size
        if !is_uint {
            errmsg(ln_no, &format!("Array of unsupported length `{}`.", alen));
            return true;
        }
        if !len_specified {
            errmsg(
                ln_no,
                &format!("Array length is required if not assigning value(s)."),
            );
            return true;
        }
    }

    if outputs::push_binding(
        varname,
        ln_no,
        &format!("array,{},{},{}", array_sz, btype, alen),
        is_mutable,
        mutable_elems,
        is_undef,
    ) {
        return true;
    }

    let evtype: String = match assigned {
        false => "decl".to_string(),
        true => "decl/def".to_string(),
    };
    outputs::push_var_bind_event(varname, ln_no, &evtype);

    return false;
}

fn as_type_slice(
    ln_no: u64,
    varname: &str,
    arrtype: &str,
    _init_val: Option<String>,
    is_mutable: bool,
) -> bool {
    let btype: String;
    let mutable_elems: bool = false;
    let is_undef: bool = false;

    btype = get_slice_basetype(arrtype);

    let basetype_str = &btype[..];
    match basetype_str {
        "i8" => {}
        "i16" => {}
        "i24" => {}
        //--------------------------------------------------------------------//
        "bool" => {}
        "char" => {}
        "u8" => {}
        "u16" => {}
        "u24" => {}
        //--------------------------------------------------------------------//
        "str" => {}
        _ => {
            errmsg(
                ln_no,
                &format!("Unsupported base type `{}` in array.", btype),
            );
            return true;
        }
    }

    outputs::lines_vardecl_push(&format!("    var__slice16__{} {}", basetype_str, varname));

    if outputs::push_binding(
        varname,
        ln_no,
        &format!("slice,{}", btype),
        is_mutable,
        mutable_elems,
        is_undef,
    ) {
        return true;
    }

    let evtype: String = "decl".to_string();

    outputs::push_var_bind_event(varname, ln_no, &evtype);

    return false;
}

fn as_type_str(
    ln_no: u64,
    varname: &str,
    strtype: &str,
    init_val: Option<String>,
    is_mutable: bool,
) -> bool {
    let assigned: bool;
    let mut alen: String;
    let array_sz: u8;
    let is_uint: bool;
    let mut len_specified: bool = false;
    let mut uval: usize = 0;
    let mut initlen: usize = 0;
    let mut is_undef: bool = false;
    let mutable_elems: bool = true;
    let in_main_fn: bool;

    if outputs::get_active_fn() == "main" {
        in_main_fn = true;
    } else {
        in_main_fn = false;
    }

    alen = get_array_length(strtype);

    // see if the length is a unit value
    if alen != "" {
        match alen.parse::<usize>() {
            Ok(val) => {
                uval = val;
                is_uint = true;
                len_specified = true;
            }
            Err(_) => {
                is_uint = false;
            }
        }
    } else {
        is_uint = false;
    }

    if !len_specified {
        match init_val {
            Some(ref ival) => {
                if ival == "undef" {
                    errmsg(
                        ln_no,
                        &format!("Undefined strings must have a length specified"),
                    );
                    return true;
                } else {
                    initlen = ival.len() - 2;
                }
            }
            None => {
                errmsg(
                    ln_no,
                    &format!("Strings must have at least a length specified or initial value"),
                );
                return true;
            }
        }
        uval = initlen;
        alen = format!("{}", initlen);
    } else {
        match init_val {
            Some(ref ival) => {
                if ival != "undef" {
                    initlen = ival.len() - 2;
                }
            }
            None => {}
        }
    }

    if uval <= 0xFF + 1 {
        array_sz = 8;
        match init_val {
            Some(ival) => {
                if ival == "undef" {
                    is_undef = true;
                    outputs::lines_vardecl_push(&format!("    var__str8,{} {}", alen, varname));
                    outputs::lines_vardef_push(&format!("    set_length__arr8 .{} 0", varname));
                } else {
                    if !in_main_fn {
                        outputs::lines_vardecl_push(&format!(
                            "    var__str8,{} _init_{} = {}",
                            initlen, varname, ival
                        ));
                        outputs::lines_vardef_push(&format!(
                            "    clone__str8 .{} ._init_{}",
                            varname, varname
                        ));
                    }
                    outputs::lines_vardecl_push(&format!(
                        "    var__str8,{} {} = {}",
                        alen, varname, ival
                    ));
                }
                assigned = true;
            }
            None => {
                assigned = false;
                outputs::lines_vardecl_push(&format!("    var__str8,{} {}", alen, varname));
                // outputs::lines_vardef_push(&format!("    set_length__arr8 .{} 0",
                //     varname));
            }
        }
    } else if uval <= 0xFFFF + 1 {
        array_sz = 16;
        match init_val {
            Some(ref ival) => {
                if ival == "undef" {
                    is_undef = true;
                    outputs::lines_vardecl_push(&format!("    var__str16,{} {}", alen, varname));
                    outputs::lines_vardef_push(&format!("    set_length__arr16 .{} 0", varname));
                } else {
                    if !in_main_fn {
                        outputs::lines_vardecl_push(&format!(
                            "    var__str16,{} _init_{} = {}",
                            initlen, varname, ival
                        ));
                        outputs::lines_vardef_push(&format!(
                            "    clone__str16 .{} ._init_{}",
                            varname, varname
                        ));
                    }
                    outputs::lines_vardecl_push(&format!(
                        "    var__str16,{} {} = {}",
                        alen, varname, ival
                    ));
                }
                assigned = true;
            }
            None => {
                assigned = false;
                outputs::lines_vardecl_push(&format!("    var__str16,{} {}", alen, varname));
                // outputs::lines_vardef_push(&format!("    set_length__arr16 .{} 0",
                //     varname));
            }
        }
    } else {
        errmsg(
            ln_no,
            &format!("String length `{}` beyond maximum supported value.", alen),
        );
        return true;
    }

    if is_undef {
        // not actively initialized; must have an array size
        if !len_specified {
            errmsg(
                ln_no,
                &format!("Undefined strings must have a length specified"),
            );
            return true;
        }
    } else if !assigned {
        // not actively initialized; must have an array size
        if !is_uint {
            errmsg(ln_no, &format!("String of unsupported length `{}`.", alen));
            return true;
        }
        if !len_specified {
            errmsg(
                ln_no,
                &format!("String length is required if not assigning value(s)."),
            );
            return true;
        }
    }

    if outputs::push_binding(
        varname,
        ln_no,
        &format!("str,{},{}", array_sz, alen),
        is_mutable,
        mutable_elems,
        is_undef,
    ) {
        return true;
    }

    let evtype: String = match assigned {
        false => "decl".to_string(),
        true => "decl/def".to_string(),
    };
    outputs::push_var_bind_event(varname, ln_no, &evtype);

    return false;
}

fn as_type_bool(ln_no: u64, varname: &str, init_val: Option<String>, is_mutable: bool) -> bool {
    let assigned: bool;
    let mutable_elems: bool = true;
    let mut is_undef: bool = false;

    outputs::lines_vardecl_push(&format!("    var__bool {}", varname));

    match init_val {
        Some(ival) => {
            let ival_str = &ival[..];
            match ival_str {
                "false" => {
                    outputs::lines_vardef_push(&format!(
                        "    equals__bool_bool .{} {}",
                        varname, ival
                    ));
                }
                "true" => {
                    outputs::lines_vardef_push(&format!(
                        "    equals__bool_bool .{} {}",
                        varname, ival
                    ));
                }
                "undef" => {
                    is_undef = true;
                }
                _ => {
                    errmsg(ln_no, &format!("Failed to parse bool value `{}`.", ival));
                    return true;
                }
            }
            assigned = true;
        }
        None => {
            assigned = false;
        }
    }

    if outputs::push_binding(varname, ln_no, "bool", is_mutable, mutable_elems, is_undef) {
        return true;
    }

    let evtype: String = match assigned {
        false => "decl".to_string(),
        true => "decl/def".to_string(),
    };
    outputs::push_var_bind_event(varname, ln_no, &evtype);

    return false;
}

fn as_type_file(ln_no: u64, varname: &str, _init_val: Option<String>, is_mutable: bool) -> bool {
    let is_undef: bool = true;
    let mutable_elems: bool = true;

    outputs::lines_vardecl_push(&format!("    var__file {}", varname));

    if outputs::push_binding(varname, ln_no, "file", is_mutable, mutable_elems, is_undef) {
        return true;
    }

    let evtype: String = "decl/def".to_string();

    outputs::push_var_bind_event(varname, ln_no, &evtype);

    return false;
}

fn get_ptr_basetype(ptrtype: &str) -> Option<String> {
    let mut btype: String = "".to_string();

    for c in ptrtype.chars() {
        if c == '@' {
            return Some(btype);
        }
        btype.push(c);
    }
    return None;
}

fn as_type_ptr(
    ln_no: u64,
    varname: &str,
    ptrtype_str: &str,
    init_val: Option<String>,
    is_mutable: bool,
) -> bool {
    let assigned: bool;
    let mutable_elems: bool = true;
    let mut is_undef: bool = false;

    let ptrtype = match get_ptr_basetype(ptrtype_str) {
        Some(btype) => btype,
        None => {
            errmsg(
                ln_no,
                &format!("Unable to determine basetype of pointer `{}`.", ptrtype_str),
            );
            return true;
        }
    };

    match init_val {
        Some(ival) => {
            match fn_args::get_u16_value_str(ln_no, &ival, false) {
                Some(u16val) => {
                    outputs::lines_vardef_push(&format!(
                        "    equals__ptr_u16 .{} {}",
                        varname, u16val
                    ));
                }
                None => {
                    if ival == "undef" {
                        is_undef = true;
                    } else {
                        errmsg(ln_no, &format!("Failed to get u16 value of `{}`.", ival));
                        return true;
                    }
                }
            }
            assigned = true;
        }
        None => {
            assigned = false;
        }
    }

    outputs::lines_vardecl_push(&format!("    ptr__{} {}", &ptrtype, varname));

    if outputs::push_binding(
        varname,
        ln_no,
        &format!("{}:ptr", &ptrtype),
        is_mutable,
        mutable_elems,
        is_undef,
    ) {
        return true;
    }

    let evtype: String = match assigned {
        false => "decl".to_string(),
        true => "decl/def".to_string(),
    };
    outputs::push_var_bind_event(varname, ln_no, &evtype);

    return false;
}

fn as_type_char(ln_no: u64, varname: &str, init_val: Option<String>, is_mutable: bool) -> bool {
    let assigned: bool;
    let mutable_elems: bool = true;
    let mut is_undef: bool = false;

    outputs::lines_vardecl_push(&format!("    var__char {}", varname));

    match init_val {
        Some(ival) => {
            match fn_args::get_char_value_str(ln_no, &ival, false) {
                Some(cval) => {
                    outputs::lines_vardef_push(&format!(
                        "    equals__char_char .{} {}",
                        varname, cval
                    ));
                }
                None => {
                    if ival == "undef" {
                        is_undef = true;
                    } else {
                        errmsg(ln_no, &format!("Failed to get u8 value of `{}`.", ival));
                        return true;
                    }
                }
            }
            assigned = true;
        }
        None => {
            assigned = false;
        }
    }

    if outputs::push_binding(varname, ln_no, "char", is_mutable, mutable_elems, is_undef) {
        return true;
    }

    let evtype: String = match assigned {
        false => "decl".to_string(),
        true => "decl/def".to_string(),
    };
    outputs::push_var_bind_event(varname, ln_no, &evtype);

    return false;
}

fn as_type_i8(ln_no: u64, varname: &str, init_val: Option<String>, is_mutable: bool) -> bool {
    let assigned: bool;
    let mutable_elems: bool = true;
    let mut is_undef: bool = false;

    outputs::lines_vardecl_push(&format!("    var__i8 {}", varname));

    match init_val {
        Some(ival) => {
            match fn_args::get_i8_value_str(ln_no, &ival, false) {
                Some(i8val) => {
                    outputs::lines_vardef_push(&format!(
                        "    equals__i8_i8 .{} {}",
                        varname, i8val
                    ));
                }
                None => {
                    if ival == "undef" {
                        is_undef = true;
                    } else {
                        errmsg(ln_no, &format!("Failed to get i8 value of `{}`.", ival));
                        return true;
                    }
                }
            }
            assigned = true;
        }
        None => {
            assigned = false;
        }
    }

    if outputs::push_binding(varname, ln_no, "i8", is_mutable, mutable_elems, is_undef) {
        return true;
    }

    let evtype: String = match assigned {
        false => "decl".to_string(),
        true => "decl/def".to_string(),
    };
    outputs::push_var_bind_event(varname, ln_no, &evtype);

    return false;
}

fn as_type_i16(ln_no: u64, varname: &str, init_val: Option<String>, is_mutable: bool) -> bool {
    let assigned: bool;
    let mutable_elems: bool = true;
    let mut is_undef: bool = false;

    outputs::lines_vardecl_push(&format!("    var__i16 {}", varname));

    match init_val {
        Some(ival) => {
            match fn_args::get_i16_value_str(ln_no, &ival, false) {
                Some(u16val) => {
                    outputs::lines_vardef_push(&format!(
                        "    equals__i16_i16 .{} {}",
                        varname, u16val
                    ));
                }
                None => {
                    if ival == "undef" {
                        is_undef = true;
                    } else {
                        errmsg(ln_no, &format!("Failed to get i16 value of `{}`.", ival));
                        return true;
                    }
                }
            }
            assigned = true;
        }
        None => {
            assigned = false;
        }
    }

    if outputs::push_binding(varname, ln_no, "i16", is_mutable, mutable_elems, is_undef) {
        return true;
    }

    let evtype: String = match assigned {
        false => "decl".to_string(),
        true => "decl/def".to_string(),
    };
    outputs::push_var_bind_event(varname, ln_no, &evtype);

    return false;
}

fn as_type_i24(ln_no: u64, varname: &str, init_val: Option<String>, is_mutable: bool) -> bool {
    let assigned: bool;
    let mutable_elems: bool = true;
    let mut is_undef: bool = false;

    outputs::lines_vardecl_push(&format!("    var__i24 {}", varname));

    match init_val {
        Some(ival) => {
            match fn_args::get_i24_value_str(ln_no, &ival, false) {
                Some(i24val) => {
                    outputs::lines_vardef_push(&format!(
                        "    equals__i24_i24 .{} {}",
                        varname, i24val
                    ));
                }
                None => {
                    if ival == "undef" {
                        is_undef = true;
                    } else {
                        errmsg(ln_no, &format!("Failed to get i24 value of `{}`.", ival));
                        return true;
                    }
                }
            }
            assigned = true;
        }
        None => {
            assigned = false;
        }
    }

    if outputs::push_binding(varname, ln_no, "i24", is_mutable, mutable_elems, is_undef) {
        return true;
    }

    let evtype: String = match assigned {
        false => "decl".to_string(),
        true => "decl/def".to_string(),
    };
    outputs::push_var_bind_event(varname, ln_no, &evtype);

    return false;
}

fn as_type_u8(ln_no: u64, varname: &str, init_val: Option<String>, is_mutable: bool) -> bool {
    let assigned: bool;
    let mutable_elems: bool = true;
    let mut is_undef: bool = false;

    outputs::lines_vardecl_push(&format!("    var__u8 {}", varname));

    match init_val {
        Some(ival) => {
            match fn_args::get_u8_value_str(ln_no, &ival, false) {
                Some(u8val) => {
                    outputs::lines_vardef_push(&format!(
                        "    equals__u8_u8 .{} {}",
                        varname, u8val
                    ));
                }
                None => {
                    if ival == "undef" {
                        is_undef = true;
                    } else {
                        errmsg(ln_no, &format!("Failed to get u8 value of `{}`.", ival));
                        return true;
                    }
                }
            }
            assigned = true;
        }
        None => {
            assigned = false;
        }
    }

    if outputs::push_binding(varname, ln_no, "u8", is_mutable, mutable_elems, is_undef) {
        return true;
    }

    let evtype: String = match assigned {
        false => "decl".to_string(),
        true => "decl/def".to_string(),
    };
    outputs::push_var_bind_event(varname, ln_no, &evtype);

    return false;
}

fn as_type_u16(ln_no: u64, varname: &str, init_val: Option<String>, is_mutable: bool) -> bool {
    let assigned: bool;
    let mutable_elems: bool = true;
    let mut is_undef: bool = false;

    outputs::lines_vardecl_push(&format!("    var__u16 {}", varname));

    match init_val {
        Some(ival) => {
            match fn_args::get_u16_value_str(ln_no, &ival, false) {
                Some(u16val) => {
                    outputs::lines_vardef_push(&format!(
                        "    equals__u16_u16 .{} {}",
                        varname, u16val
                    ));
                }
                None => {
                    if ival == "undef" {
                        is_undef = true;
                    } else {
                        errmsg(ln_no, &format!("Failed to get u16 value of `{}`.", ival));
                        return true;
                    }
                }
            }
            assigned = true;
        }
        None => {
            assigned = false;
        }
    }

    if outputs::push_binding(varname, ln_no, "u16", is_mutable, mutable_elems, is_undef) {
        return true;
    }

    let evtype: String = match assigned {
        false => "decl".to_string(),
        true => "decl/def".to_string(),
    };
    outputs::push_var_bind_event(varname, ln_no, &evtype);

    return false;
}

fn as_type_u24(ln_no: u64, varname: &str, init_val: Option<String>, is_mutable: bool) -> bool {
    let assigned: bool;
    let mutable_elems: bool = true;
    let mut is_undef: bool = false;

    outputs::lines_vardecl_push(&format!("    var__u24 {}", varname));

    match init_val {
        Some(ival) => {
            match fn_args::get_u24_value_str(ln_no, &ival, false) {
                Some(u24val) => {
                    outputs::lines_vardef_push(&format!(
                        "    equals__u24_u24 .{} {}",
                        varname, u24val
                    ));
                }
                None => {
                    if ival == "undef" {
                        is_undef = true;
                    } else {
                        errmsg(ln_no, &format!("Failed to get u24 value of `{}`.", ival));
                        return true;
                    }
                }
            }
            assigned = true;
        }
        None => {
            assigned = false;
        }
    }

    if outputs::push_binding(varname, ln_no, "u24", is_mutable, mutable_elems, is_undef) {
        return true;
    }

    let evtype: String = match assigned {
        false => "decl".to_string(),
        true => "decl/def".to_string(),
    };
    outputs::push_var_bind_event(varname, ln_no, &evtype);

    return false;
}

fn vartype_is_arr(vtype: &str) -> bool {
    if vtype.starts_with("[") && vtype.contains("]") {
        return true;
    }
    return false;
}

fn vartype_is_slice(vtype: &str) -> bool {
    if vtype.starts_with("~") {
        return true;
    }
    return false;
}

fn vartype_is_str(vtype: &str) -> bool {
    if vtype.starts_with("[") && vtype.ends_with("]str") {
        return true;
    } else if vtype == "str" {
        return true;
    }
    return false;
}

fn init_is_undef(init_part: &LinePart) -> bool {
    let value: String;
    let value_len: usize;
    let value_raw: LinePart;

    value_raw = init_part.get_next();
    value_len = value_raw.next.len() - 1;

    if value_raw.next.chars().nth(value_len) != Some(';') {
        return false;
    }
    value = value_raw.next[..value_len].to_string();

    if value == "undef" {
        return true;
    }
    return false;
}

pub fn now(part: LinePart, line: &str) -> bool {
    //
    let defined: bool;
    let varname: String;
    let varname_len: usize;
    let mut varname_raw: LinePart;
    let is_mutable: bool;

    let colon_raw: LinePart;

    let equals_raw: LinePart;

    let mut vartype: String;
    let vartype_len: usize;
    let vartype_raw: LinePart;

    let value: String;
    let value_len: usize;
    let value_raw: LinePart;

    let init_value: Option<String>;

    if outputs::get_fn_nondef_lns_started_in_active_fn() {
        errmsg(
            part.ln_no,
            &format!("Let statements cannot follow non-let statements within a function."),
        );
        return true;
    }

    // Check for a valid line terminator. `;/?`
    let ln_term: String = match line_part::get_line_terminator(line) {
        Some(t) => t,
        None => {
            errmsg(
                part.ln_no,
                &format!("Statements must end with a terminator; generally a `;`."),
            );
            return true;
        }
    };
    if !ln_term.starts_with(";") {
        errmsg(
            part.ln_no,
            &format!("This statement can't fail; must use a `;` terminator."),
        );
        return true;
    }

    varname_raw = part.get_next();

    if varname_raw.next == "mut" {
        is_mutable = true;
        varname_raw = varname_raw.get_next();
    } else {
        is_mutable = false;
    }
    varname_len = varname_raw.next.len() - 1;

    if varname_raw.next.chars().nth(varname_len) == Some(':') {
        varname = varname_raw.next[..varname_len].to_string();

        vartype_raw = varname_raw.get_next();
        vartype = vartype_raw.next.to_string();
    } else {
        varname = varname_raw.next.to_string();

        colon_raw = varname_raw.get_next();
        if colon_raw.next == ":" {
            vartype_raw = colon_raw.get_next();
            vartype = vartype_raw.next.to_string();
        } else {
            if colon_raw.next.chars().nth(0) == Some(':') {
                errmsg(
                    part.ln_no,
                    &format!(
                        "Let declartion must have space between colon and type; not `{}`.",
                        colon_raw.next
                    ),
                );
                return true;
            } else {
                errmsg(
                    part.ln_no,
                    &format!("Let declaration is missing a colon after varname."),
                );
                return true;
            }
        }
    }

    vartype_len = vartype.len() - 1;
    if vartype.chars().nth(vartype_len) == Some(';') {
        vartype = (vartype[..vartype_len]).to_string();
        defined = false;
    } else {
        defined = true;
    }

    if defined {
        equals_raw = vartype_raw.get_next();

        if equals_raw.next.chars().nth(0) == Some('=') {
            if equals_raw.next != "=" {
                errmsg(
                    part.ln_no,
                    &format!("Let declaration must have space between `=` and value."),
                );
                return true;
            }
        }

        if init_is_undef(&equals_raw) {
            init_value = Some("undef".to_string());
        } else if vartype == "str" || vartype.ends_with("]str") {
            //----------------------------------------------------------------//
            // Walk through the line finding the start and end quote location //
            //----------------------------------------------------------------//
            let mut escaped_char: bool = false;
            let mut end_copy: bool = false;
            let mut start_copy: bool = true;
            let mut copy_chars: bool = false;
            let mut value_str: String = "".to_string();

            for c in part.rem.chars() {
                if end_copy {
                    if c != ';' {
                        errmsg(
                            part.ln_no,
                            &format!("Let declaration is missing a trailing semicolon."),
                        );
                        return true;
                    }
                    break;
                }
                if start_copy {
                    if c == '"' {
                        copy_chars = true;
                        start_copy = false;
                    }
                } else {
                    if !escaped_char {
                        match c {
                            '\\' => {
                                escaped_char = true;
                            }
                            '"' => {
                                // end of the string
                                end_copy = true
                            }
                            _ => {}
                        }
                        if c == '\\' {
                            escaped_char = true;
                        }
                    }
                }

                if copy_chars {
                    value_str.push(c)
                }
            }

            value = value_str.clone();
            init_value = Some(value);
        } else if vartype_is_arr(&vartype) {
            //----------------------------------------------------------------//
            // Walk through the line finding the open and close brackets.     //
            //----------------------------------------------------------------//
            let mut end_copy: bool;
            let mut start_copy: bool;
            let mut copy_chars: bool;
            let mut value_str: String = "".to_string();

            // println!("vartype is array = `{}`", vartype);
            // println!("part.rem         = `{}`", part.rem);
            // println!("vartype_raw.rem  = `{}`", vartype_raw.rem);

            // let final_part = vartype_raw.rem[start..].to_string();
            let final_part = vartype_raw.rem[0..].to_string();
            // println!("final_part = `{}`", final_part);
            let mut expect_equals = true;
            start_copy = true;
            end_copy = false;
            copy_chars = false;
            for c in final_part.chars() {
                if end_copy {
                    if c == ' ' {
                        continue;
                    }
                    if c != ';' {
                        errmsg(
                            part.ln_no,
                            &format!("Let declaration is missing a trailing semicolon."),
                        );
                        return true;
                    }
                    break;
                }
                if expect_equals {
                    if c == ' ' || c == '\t' {
                        continue;
                    } else if c == '=' {
                        expect_equals = false;
                    } else if c == ';' {
                        // println!("Undefined array!!!");
                        break;
                    } else {
                        errmsg(
                            part.ln_no,
                            &format!("Let declaration must have equals or semicolon after type."),
                        );
                        return true;
                    }
                }
                if start_copy {
                    if c == '[' {
                        copy_chars = true;
                        start_copy = false;
                    }
                } else {
                    if c == ']' {
                        end_copy = true;
                    }
                }

                if copy_chars {
                    value_str.push(c)
                }
            }

            value = value_str.clone();
            init_value = Some(value);
            //
        } else if vartype_is_slice(&vartype) {
            init_value = None;
        } else if vartype == "file" {
            init_value = None;
        } else {
            value_raw = equals_raw.get_next();
            value_len = value_raw.next.len() - 1;

            if value_raw.next.chars().nth(value_len) != Some(';') {
                errmsg(
                    part.ln_no,
                    &format!("Let declaration is missing a trailing semicolon."),
                );
                return true;
            }
            value = value_raw.next[..value_len].to_string();
            init_value = Some(value);
        }
    } else {
        init_value = None;
    }

    let vartype_str = &vartype[..];
    if vartype_is_str(&vartype) {
        return as_type_str(part.ln_no, &varname, &vartype, init_value, is_mutable);
    } else if vartype_is_slice(&vartype) {
        // this is a slice declaration
        return as_type_slice(part.ln_no, &varname, &vartype, init_value, is_mutable);
    } else if vartype_is_arr(&vartype) {
        // this is an array declaration/definition
        return as_type_array(part.ln_no, &varname, &vartype, init_value, is_mutable);
    }

    if vartype_str.ends_with("@") || vartype_str.ends_with("@;") {
        return as_type_ptr(part.ln_no, &varname, &vartype_str, init_value, is_mutable);
    }

    match vartype_str {
        "bool" => {
            return as_type_bool(part.ln_no, &varname, init_value, is_mutable);
        }
        "char" => {
            return as_type_char(part.ln_no, &varname, init_value, is_mutable);
        }
        "file" => {
            return as_type_file(part.ln_no, &varname, init_value, is_mutable);
        }
        "i8" => {
            return as_type_i8(part.ln_no, &varname, init_value, is_mutable);
        }
        "i16" => {
            return as_type_i16(part.ln_no, &varname, init_value, is_mutable);
        }
        "i24" => {
            return as_type_i24(part.ln_no, &varname, init_value, is_mutable);
        }
        "u8" => {
            return as_type_u8(part.ln_no, &varname, init_value, is_mutable);
        }
        "u16" => {
            return as_type_u16(part.ln_no, &varname, init_value, is_mutable);
        }
        "u24" => {
            return as_type_u24(part.ln_no, &varname, init_value, is_mutable);
        }
        _ => {
            errmsg(
                part.ln_no,
                &format!("Unhandled vartype `{}` provided to let.", vartype),
            );
            return true;
        }
    }
}
