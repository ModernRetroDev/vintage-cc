use crate::vhl::array;
use crate::vhl::check;
use crate::vhl::fn_args;
use crate::vhl::get;
use crate::vhl::outputs;

use crate::vhl::errmsg::errmsg;
use crate::vhl::line_part::LinePart;

fn is_str_var(varname: &str) -> bool {
    match outputs::get_vartype(varname) {
        Some(vtype) => {
            if vtype.starts_with("str,8") || vtype.starts_with("str,16") {
                return true;
            } else if vtype == "str" {
                return true;
            }
        }
        None => {}
    }
    return false;
}

fn is_slice_var(varname: &str) -> bool {
    match outputs::get_vartype(varname) {
        Some(vtype) => {
            if vtype.starts_with("slice,") {
                return true;
            } else if vtype == "str" {
                return true;
            }
        }
        None => {}
    }
    return false;
}

fn is_for_loop(part: LinePart) -> Option<bool> {
    let mut next: LinePart;
    let mut eval_parts: Vec<String> = Vec::new();

    next = part.clone();
    if next.next != "for" {
        errmsg(part.ln_no, &format!("Expected `for` got `{}`.", next.next));
        return None;
    }

    loop {
        next = next.get_next();
        if next.next == "" {
            break;
        }
        if next.next == "{" {
            break;
        } else if next.next.ends_with("{") {
            errmsg(
                part.ln_no,
                &format!("There must be at least one space between loopable and `{{`."),
            );
            return None;
        }

        eval_parts.push(next.next.clone());
    }

    if eval_parts.len() != 3 {
        return Some(false);
    }

    let mut vtype = outputs::get_vartype(&eval_parts[0]);
    if vtype.is_some() || eval_parts[0] == "_" {
        // looks good thus far
    } else {
        errmsg(
            part.ln_no,
            &format!("FOR: Expected variable or `_`; got `{}`.", eval_parts[0]),
        );
        return None;
    }

    if eval_parts[1] != "in" {
        return Some(false);
    }

    vtype = outputs::get_vartype(&eval_parts[2]);
    if vtype.is_some() {
        return Some(true);
    }

    return Some(false);
}

fn is_for_all_loop(part: LinePart) -> Option<bool> {
    let mut next: LinePart;
    let mut eval_parts: Vec<String> = Vec::new();

    next = part.clone();
    if next.next != "for" {
        errmsg(part.ln_no, &format!("Expected `for` got `{}`.", next.next));
        return None;
    }

    loop {
        next = next.get_next();
        if next.next == "" {
            break;
        }
        if next.next == "{" {
            break;
        } else if next.next.ends_with("{") {
            errmsg(
                part.ln_no,
                &format!("There must be at least one space between loopable and `{{`."),
            );
            return None;
        }

        eval_parts.push(next.next.clone());
    }

    if eval_parts.len() != 4 {
        return Some(false);
    }

    let mut vtype = outputs::get_vartype(&eval_parts[0]);
    if vtype.is_some() || eval_parts[0] == "_" {
        // looks good thus far
    } else {
        errmsg(
            part.ln_no,
            &format!("FOR: Expected variable or `_`; got `{}`.", eval_parts[0]),
        );
        return None;
    }

    if eval_parts[1] != "in" {
        return Some(false);
    }

    if eval_parts[2] == "all" {
        errmsg(
            part.ln_no,
            &format!("FOR: Expected `[all]`; got `{}`.", eval_parts[2]),
        );
        return None;
    }
    if eval_parts[2] != "[all]" {
        return Some(false);
    }

    vtype = outputs::get_vartype(&eval_parts[3]);
    if vtype.is_some() {
        return Some(true);
    }

    return Some(false);
}

fn is_enumerated_for_loop(part: LinePart) -> Option<bool> {
    let mut next: LinePart;
    let mut eval_parts: Vec<String> = Vec::new();

    next = part.clone();
    if next.next != "for" {
        errmsg(
            part.ln_no,
            &format!("FOR: Expected `for` got `{}`.", next.next),
        );
        return None;
    }

    loop {
        next = next.get_next();
        if next.next == "" {
            break;
        }
        if next.next == "{" {
            break;
        } else if next.next.ends_with("{") {
            errmsg(
                part.ln_no,
                &format!("There must be at least one space between loopable and `{{`."),
            );
            return None;
        }

        eval_parts.push(next.next.clone());
    }

    if eval_parts.len() != 5 {
        return Some(false);
    }

    if eval_parts[2] != "in" {
        return Some(false);
    }

    if eval_parts[3] == "enumerate" {
        errmsg(
            part.ln_no,
            &format!("FOR: Expected `[enumerate]`; got `{}`.", eval_parts[3]),
        );
        return None;
    }
    if eval_parts[3] != "[enumerate]" {
        return Some(false);
    }

    let mut vtype = outputs::get_vartype(&eval_parts[4]);
    if vtype.is_some() {
        return Some(true);
    }

    let mut ind_var: String = eval_parts[0].clone();
    if ind_var.ends_with(",") {
        ind_var = ind_var[..ind_var.len() - 1].to_string();
    }

    vtype = outputs::get_vartype(&ind_var);
    if vtype.is_some() || ind_var == "_" {
        // looks good thus far
    } else {
        errmsg(
            part.ln_no,
            &format!(
                "FOR: Expected index variable or `_`; got `{}`.",
                eval_parts[0]
            ),
        );
        return None;
    }

    let loopnext_var: String = eval_parts[1].clone();

    vtype = outputs::get_vartype(&loopnext_var);
    if vtype.is_some() || loopnext_var == "_" {
        // looks good thus far
    } else {
        errmsg(
            part.ln_no,
            &format!(
                "FOR: Expected loop_next variable or `_`; got `{}`.",
                eval_parts[0]
            ),
        );
        return None;
    }

    return Some(false);
}

fn is_enumerated_for_all_loop(part: LinePart) -> Option<bool> {
    let mut next: LinePart;
    let mut eval_parts: Vec<String> = Vec::new();

    next = part.clone();
    if next.next != "for" {
        errmsg(part.ln_no, &format!("Expected `for` got `{}`.", next.next));
        return None;
    }

    loop {
        next = next.get_next();
        if next.next == "" {
            break;
        }
        if next.next == "{" {
            break;
        } else if next.next.ends_with("{") {
            errmsg(
                part.ln_no,
                &format!("There must be at least one space between loopable and `{{`."),
            );
            return None;
        }

        eval_parts.push(next.next.clone());
    }

    if eval_parts.len() != 5 {
        return Some(false);
    }

    if eval_parts[2] != "in" {
        return Some(false);
    }

    if eval_parts[3] == "enumerate,all" {
        errmsg(
            part.ln_no,
            &format!("FOR: Expected `[enumerate,all]`; got `{}`.", eval_parts[3]),
        );
        return None;
    }
    if eval_parts[3] == "all,enumerate" {
        errmsg(
            part.ln_no,
            &format!("FOR: Expected `[all,enumerate]`; got `{}`.", eval_parts[3]),
        );
        return None;
    }

    if eval_parts[3] == "[enumerate,all]" || eval_parts[3] == "[all,enumerate]" {
    } else {
        return Some(false);
    }

    let mut vtype = outputs::get_vartype(&eval_parts[4]);
    if vtype.is_some() {
        return Some(true);
    }

    let mut ind_var: String = eval_parts[0].clone();
    if ind_var.ends_with(",") {
        ind_var = ind_var[..ind_var.len() - 1].to_string();
    }

    vtype = outputs::get_vartype(&ind_var);
    if vtype.is_some() || ind_var == "_" {
        // looks good thus far
    } else {
        errmsg(
            part.ln_no,
            &format!(
                "FOR: Expected index variable or `_`; got `{}`.",
                eval_parts[0]
            ),
        );
        return None;
    }

    let loopnext_var: String = eval_parts[1].clone();

    vtype = outputs::get_vartype(&loopnext_var);
    if vtype.is_some() || loopnext_var == "_" {
        // looks good thus far
    } else {
        errmsg(
            part.ln_no,
            &format!(
                "FOR: Expected loop_next variable or `_`; got `{}`.",
                eval_parts[0]
            ),
        );
        return None;
    }

    return Some(false);
}

fn as_for_loop(part: LinePart, all: bool) -> bool {
    let get_loopable_next: bool;
    let vtype_loopable_next: String;
    let basetype_loopable: String;
    let loopable_next: String;
    let loopable_varname: String;
    let index_type: String;
    let vtype_opt: Option<String>;
    let mut loop_label: Option<String> = None;
    let mut next: LinePart;
    let mut eval_parts: Vec<String> = Vec::new();

    next = part.clone();
    if next.next != "for" {
        errmsg(part.ln_no, &format!("Expected `for` got `{}`.", next.next));
        return true;
    }

    outputs::lines_main_push(&format!("    # for {}", part.rem));

    loop {
        next = next.get_next();
        if next.next == "" {
            break;
        }
        if next.next == "{" {
            // check for a loop label
            next = next.get_next();

            if next.next == "" {
                // In this case, the `{` was the final entry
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
            break;
        } else if next.next.ends_with("{") {
            errmsg(
                part.ln_no,
                &format!("There must be at least one space between loopable and `{{`."),
            );
            return true;
        }

        eval_parts.push(next.next.clone());
    }

    if all {
        if eval_parts.len() != 4 {
            errmsg(
                part.ln_no,
                &format!("FOR: Expected 4 eval parts; got `{}`.", eval_parts.len()),
            );
            return true;
        }
    } else {
        if eval_parts.len() != 3 {
            errmsg(
                part.ln_no,
                &format!("FOR: Expected 3 eval parts; got `{}`.", eval_parts.len()),
            );
            return true;
        }
    }

    loopable_next = eval_parts[0].clone();
    vtype_opt = outputs::get_vartype(&loopable_next);
    if loopable_next == "_" {
        get_loopable_next = false;
        vtype_loopable_next = "_".to_string();
    } else {
        match vtype_opt {
            Some(vt) => {
                vtype_loopable_next = vt.clone();
            }
            None => {
                errmsg(
                    part.ln_no,
                    &format!("FOR: Expected variable or `_`; got `{}`.", loopable_next),
                );
                return true;
            }
        }
        get_loopable_next = true;
    }

    if eval_parts[1] != "in" {
        errmsg(
            part.ln_no,
            &format!("FOR: Expected `in`; got `{}`.", eval_parts[1]),
        );
        return true;
    }

    if all {
        loopable_varname = eval_parts[3].clone();
    } else {
        loopable_varname = eval_parts[2].clone();
        outputs::push_var_bind_event(&loopable_varname, part.ln_no, "locked:loop");
    }

    let loopable_varname_res: String;
    match fn_args::resolve_varname(part.ln_no, &loopable_varname) {
        Some(res) => {
            loopable_varname_res = res.clone();
        }
        None => {
            errmsg(
                part.ln_no,
                &format!("Unable to resolve variable name for {}.", loopable_varname),
            );
            return true;
        }
    }

    match loop_label {
        Some(label) => {
            if all {
                outputs::blktypes_push(&format!("loop:{label}"));
            } else {
                outputs::blktypes_push(&format!("lockloop;{loopable_varname}:{label}"));
            }
            outputs::push_bind_event(part.ln_no, &format!("forloop:{label}"));
        }
        None => {
            if all {
                outputs::blktypes_push("loop");
            } else {
                outputs::blktypes_push(&format!("lockloop;{loopable_varname}"));
            }
            outputs::push_bind_event(part.ln_no, "forloop");
        }
    }

    //------------------------------------------------------------------------//
    // Make sure the loopable variable is actually loopable.                  //
    //------------------------------------------------------------------------//
    basetype_loopable = match get::indexable_base_type(part.ln_no, &loopable_varname) {
        Some(btype) => btype,
        None => return true,
    };

    if get_loopable_next {
        if vtype_loopable_next != basetype_loopable {
            errmsg(
                part.ln_no,
                &format!(
                    "FOR: Loopable next variable `{}` must be type `{}`; got `{}`.",
                    loopable_next, basetype_loopable, vtype_loopable_next
                ),
            );
            return true;
        }

        if check::set_bind_def(&loopable_next, part.ln_no) {
            return true;
        }
    }
    //------------------------------------------------------------------------//
    // If things are still okay at this point; we should be good to go.       //
    //------------------------------------------------------------------------//
    outputs::push_var_bind_event(&loopable_varname, part.ln_no, "use");

    if is_str_var(&loopable_varname) {
        let str_vtype: String = outputs::get_vartype(&loopable_varname).unwrap();
        if str_vtype.starts_with("str,8") {
            index_type = "u8".to_string();
        } else {
            index_type = "u16".to_string();
        }
        outputs::loop_ctr_types_push(&index_type);
    } else if is_slice_var(&loopable_varname) {
        // always u16
        index_type = "u16".to_string();
        outputs::loop_ctr_types_push("u16");
    } else {
        match array::get_array_index_size(part.ln_no, &loopable_varname) {
            Some(ind_size) => {
                outputs::loop_ctr_types_push(&ind_size);
                match &ind_size[..] {
                    "u8" => {
                        index_type = ind_size.clone();
                    }
                    "u16" => {
                        index_type = ind_size.clone();
                    }
                    _ => {
                        errmsg(
                            part.ln_no,
                            &format!("FOR: unsupported index type `{}`.", ind_size),
                        );
                        return true;
                    }
                };
            }
            None => {
                errmsg(
                    part.ln_no,
                    &format!(
                        "FOR: unable to determine index type for `{}`.",
                        loopable_varname
                    ),
                );
                return true;
            }
        }
    }

    let eq_fn: String;
    let get_alloc_fn: String;
    let get_len_fn: String;
    let loop_len_var: String;
    let eval_fn: String;
    let increment_fn: String;

    match &index_type[..] {
        "u8" => {
            eq_fn = "equals__u8_u8".to_string();
            get_alloc_fn = "get_alloc__arr8".to_string();
            get_len_fn = "get_length__arr8".to_string();
            eval_fn = "eval_eq__u8".to_string();
            loop_len_var = "_loop_len_u8".to_string();
            increment_fn = "increment__u8".to_string();
        }
        "u16" => {
            eq_fn = "equals__u16_u16".to_string();
            get_alloc_fn = "get_alloc__arr16".to_string();
            get_len_fn = "get_length__arr16".to_string();
            eval_fn = "eval_eq__u16".to_string();
            loop_len_var = "_loop_len_u16".to_string();
            increment_fn = "increment__u16".to_string();
        }
        _ => {
            errmsg(
                part.ln_no,
                &format!("FOR: unsupported index type for `{}`.", loopable_varname),
            );
            return true;
        }
    };

    let lpvar_eq_fn: String = match &basetype_loopable[..] {
        "char" => "equals__u8_u8ptr".to_string(),
        "u8" => "equals__u8_u8ptr".to_string(),
        "u16" => "equals__u16_u16ptr".to_string(),
        "u24" => "equals__u24_u24ptr".to_string(),
        _ => {
            errmsg(
                part.ln_no,
                &format!(
                    "FOR: Unsupported basetype loopable `{}`.",
                    basetype_loopable
                ),
            );
            return true;
        }
    };

    let temp_loop_ctr_var: String = outputs::get_loop_ctr_tempvar().unwrap();

    outputs::lines_main_push(&format!("    {} .{} 0", eq_fn, temp_loop_ctr_var));
    //------------------------------------------------------------------------//
    // now set the value of loopable_next (if desired)                        //
    //------------------------------------------------------------------------//
    let mut resolved_arg: String = "".to_string();
    if get_loopable_next {
        let as_unsafe: bool = true;
        let indexed_var: String = format!("{}[{}]", &loopable_varname, &temp_loop_ctr_var);

        resolved_arg = match get::value_ptr(part.ln_no, &indexed_var, true, as_unsafe) {
            Some(temp_var) => temp_var,
            None => return true,
        };
    }

    if all {
        outputs::lines_main_push(&format!(
            "    {} .{} .{}",
            get_alloc_fn, loop_len_var, loopable_varname_res
        ));
        outputs::lines_main_push("    loop");
    } else {
        outputs::lines_main_push("    loop");
        outputs::lines_main_push(&format!(
            "        {} .{} .{}",
            get_len_fn, loop_len_var, loopable_varname_res
        ));
    }

    outputs::set_cmpres_in_active_fn();
    outputs::lines_main_push(&format!(
        "        {} ._cmpres .{} .{}",
        eval_fn, loop_len_var, temp_loop_ctr_var
    ));
    outputs::lines_main_push("        if ._cmpres");
    outputs::lines_main_push("            break");
    outputs::lines_main_push("        endif");

    if get_loopable_next {
        outputs::lines_main_push(&format!(
            "        {} .{} .{}",
            lpvar_eq_fn, loopable_next, resolved_arg
        ));
        match &basetype_loopable[..] {
            "char" => {
                outputs::lines_main_push(&format!("        increment__ptr .{}", resolved_arg));
            }
            "u8" => {
                outputs::lines_main_push(&format!("        increment__ptr .{}", resolved_arg));
            }
            "u16" => {
                outputs::lines_main_push(&format!(
                    "        plus_equals__ptr_u8 .{} 2",
                    resolved_arg
                ));
            }
            "u24" => {
                outputs::lines_main_push(&format!(
                    "        plus_equals__ptr_u8 .{} 3",
                    resolved_arg
                ));
            }
            _ => {
                errmsg(
                    part.ln_no,
                    &format!(
                        "FOR: Unsupported basetype loopable `{}`.",
                        basetype_loopable
                    ),
                );
                return true;
            }
        }
    }

    outputs::lines_main_push(&format!("        {} .{}", increment_fn, temp_loop_ctr_var));
    outputs::lines_main_push("");

    return false;
}

fn as_enumerated_for_loop(part: LinePart, all: bool) -> bool {
    let get_loopable_next: bool;
    let get_loopable_index: bool;
    let vtype_loopable_index: String;
    let vtype_loopable_next: String;
    let basetype_loopable: String;
    let index_type: String;
    let loopable_next: String;
    let loopable_varname: String;
    let mut loopable_index: String;
    let mut loop_label: Option<String> = None;
    let mut vtype_opt: Option<String>;
    let mut next: LinePart;
    let mut eval_parts: Vec<String> = Vec::new();

    next = part.clone();
    if next.next != "for" {
        errmsg(part.ln_no, &format!("Expected `for` got `{}`.", next.next));
        return true;
    }

    outputs::lines_main_push(&format!("    # for {}", part.rem));

    loop {
        next = next.get_next();
        if next.next == "" {
            break;
        }
        if next.next == "{" {
            // check for a loop label
            next = next.get_next();

            if next.next == "" {
                // In this case, the `{` was the final entry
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
            break;
        } else if next.next.ends_with("{") {
            errmsg(
                part.ln_no,
                &format!("There must be at least one space between loopable and `{{`."),
            );
            return true;
        }

        eval_parts.push(next.next.clone());
    }

    if eval_parts.len() != 5 {
        errmsg(
            part.ln_no,
            &format!("FOR: expected 5 eval parts; got `{}`.", eval_parts.len()),
        );
        return true;
    }

    loopable_index = eval_parts[0].clone();
    if loopable_index.ends_with(",") {
        loopable_index = loopable_index[..loopable_index.len() - 1].to_string();
        if loopable_index.ends_with(",") {
            errmsg(
                part.ln_no,
                &format!(
                    "FOR: Too many commas following loopindex_var `{}`.",
                    loopable_index
                ),
            );
            return true;
        }
    }
    vtype_opt = outputs::get_vartype(&loopable_index);
    if loopable_index == "_" {
        get_loopable_index = false;
        vtype_loopable_index = "_".to_string();
    } else {
        match vtype_opt {
            Some(vt) => {
                vtype_loopable_index = vt.clone();
            }
            None => {
                errmsg(
                    part.ln_no,
                    &format!("FOR: Expected variable or `_`; got `{}`.", loopable_index),
                );
                return true;
            }
        }
        get_loopable_index = true;
    }

    loopable_next = eval_parts[1].clone();
    vtype_opt = outputs::get_vartype(&loopable_next);
    if loopable_next == "_" {
        get_loopable_next = false;
        vtype_loopable_next = "_".to_string();
    } else {
        match vtype_opt {
            Some(vt) => {
                vtype_loopable_next = vt.clone();
            }
            None => {
                errmsg(
                    part.ln_no,
                    &format!("FOR: Expected variable or `_`; got `{}`.", loopable_next),
                );
                return true;
            }
        }
        get_loopable_next = true;
    }

    if eval_parts[2] != "in" {
        errmsg(
            part.ln_no,
            &format!("FOR: Expected `in`; got `{}`.", eval_parts[2]),
        );
        return true;
    }

    loopable_varname = eval_parts[4].clone();

    match loop_label {
        Some(label) => {
            if all {
                outputs::blktypes_push(&format!("loop:{label}"));
            } else {
                outputs::blktypes_push(&format!("lockloop;{loopable_varname}:{label}"));
            }
            outputs::push_bind_event(part.ln_no, &format!("forloop:{label}"));
        }
        None => {
            if all {
                outputs::blktypes_push("loop");
            } else {
                outputs::blktypes_push(&format!("lockloop;{loopable_varname}"));
            }
            outputs::push_bind_event(part.ln_no, "forloop");
        }
    }

    //------------------------------------------------------------------------//
    // Make sure the loopable variable is actually loopable.                  //
    //------------------------------------------------------------------------//
    basetype_loopable = match get::indexable_base_type(part.ln_no, &loopable_varname) {
        Some(btype) => btype,
        None => return true,
    };

    if get_loopable_next {
        if vtype_loopable_next != basetype_loopable {
            errmsg(
                part.ln_no,
                &format!(
                    "FOR: Loopable next variable `{}` must be type `{}`; got `{}`.",
                    loopable_next, basetype_loopable, vtype_loopable_next
                ),
            );
            return true;
        }

        if check::set_bind_def(&loopable_next, part.ln_no) {
            return true;
        }
    }

    //------------------------------------------------------------------------//
    // If things are still okay at this point; we should be good to go.       //
    //------------------------------------------------------------------------//
    outputs::push_var_bind_event(&loopable_varname, part.ln_no, "use");

    if is_str_var(&loopable_varname) {
        let str_vtype: String = outputs::get_vartype(&loopable_varname).unwrap();
        if str_vtype.starts_with("str,8") {
            index_type = "u8".to_string();
        } else {
            index_type = "u16".to_string();
        }
        outputs::loop_ctr_types_push(&index_type);
    } else if is_slice_var(&loopable_varname) {
        // always u16
        index_type = "u16".to_string();
        outputs::loop_ctr_types_push("u16");
    } else {
        match array::get_array_index_size(part.ln_no, &loopable_varname) {
            Some(ind_size) => {
                outputs::loop_ctr_types_push(&ind_size);
                match &ind_size[..] {
                    "u8" => {
                        index_type = ind_size.clone();
                    }
                    "u16" => {
                        index_type = ind_size.clone();
                    }
                    _ => {
                        errmsg(
                            part.ln_no,
                            &format!("FOR: unsupported index type `{}`.", ind_size),
                        );
                        return true;
                    }
                };
            }
            None => {
                errmsg(
                    part.ln_no,
                    &format!(
                        "FOR: unable to determine index type for `{}`.",
                        loopable_varname
                    ),
                );
                return true;
            }
        }
    }

    if get_loopable_index {
        if vtype_loopable_index != index_type {
            errmsg(
                part.ln_no,
                &format!(
                    "FOR: Loopable index variable `{}` must be type `{}`; got `{}`.",
                    loopable_index, index_type, vtype_loopable_index
                ),
            );
            return true;
        }

        if check::set_bind_def(&loopable_index, part.ln_no) {
            return true;
        }
    }

    let eq_fn: String;
    let get_alloc_fn: String;
    let get_len_fn: String;
    let loop_len_var: String;
    let eval_fn: String;
    let increment_fn: String;

    match &index_type[..] {
        "u8" => {
            eq_fn = "equals__u8_u8".to_string();
            get_alloc_fn = "get_alloc__arr8".to_string();
            get_len_fn = "get_length__arr8".to_string();
            eval_fn = "eval_eq__u8".to_string();
            loop_len_var = "_loop_len_u8".to_string();
            increment_fn = "increment__u8".to_string();
        }
        "u16" => {
            eq_fn = "equals__u16_u16".to_string();
            get_alloc_fn = "get_alloc__arr16".to_string();
            get_len_fn = "get_length__arr16".to_string();
            eval_fn = "eval_eq__u16".to_string();
            loop_len_var = "_loop_len_u16".to_string();
            increment_fn = "increment__u16".to_string();
        }
        _ => {
            errmsg(
                part.ln_no,
                &format!("FOR: unsupported index type for `{}`.", loopable_varname),
            );
            return true;
        }
    };

    let lpvar_eq_fn: String = match &basetype_loopable[..] {
        "char" => "equals__u8_u8ptr".to_string(),
        "u8" => "equals__u8_u8ptr".to_string(),
        "u16" => "equals__u16_u16ptr".to_string(),
        "u24" => "equals__u24_u24ptr".to_string(),
        _ => {
            errmsg(
                part.ln_no,
                &format!(
                    "FOR: Unsupported basetype loopable `{}`.",
                    basetype_loopable
                ),
            );
            return true;
        }
    };

    let temp_loop_ctr_var: String = outputs::get_loop_ctr_tempvar().unwrap();

    outputs::lines_main_push(&format!("    {} .{} 0", eq_fn, temp_loop_ctr_var));
    //------------------------------------------------------------------------//
    // now set the value of loopable_next (if desired)                        //
    //------------------------------------------------------------------------//
    let mut resolved_arg: String = "".to_string();
    if get_loopable_next {
        let as_unsafe: bool = true;
        let indexed_var: String = format!("{}[{}]", &loopable_varname, &temp_loop_ctr_var);

        resolved_arg = match get::value_ptr(part.ln_no, &indexed_var, true, as_unsafe) {
            Some(temp_var) => temp_var,
            None => return true,
        };
    }

    if all {
        outputs::lines_main_push(&format!(
            "    {} .{} .{}",
            get_alloc_fn, loop_len_var, loopable_varname
        ));
        outputs::lines_main_push("    loop");
    } else {
        outputs::push_var_bind_event(&loopable_varname, part.ln_no, "locked:loop");
        outputs::lines_main_push("    loop");
        outputs::lines_main_push(&format!(
            "        {} .{} .{}",
            get_len_fn, loop_len_var, loopable_varname
        ));
    }

    outputs::set_cmpres_in_active_fn();
    outputs::lines_main_push(&format!(
        "        {} ._cmpres .{} .{}",
        eval_fn, loop_len_var, temp_loop_ctr_var
    ));
    outputs::lines_main_push("        if ._cmpres");
    outputs::lines_main_push("            break");
    outputs::lines_main_push("        endif");
    //------------------------------------------------------------------------//
    // now set the value of loopable_next (if desired)                        //
    //------------------------------------------------------------------------//
    if get_loopable_next {
        outputs::lines_main_push(&format!(
            "        {} .{} .{}",
            lpvar_eq_fn, loopable_next, resolved_arg
        ));
        match &basetype_loopable[..] {
            "char" => {
                outputs::lines_main_push(&format!("        increment__ptr .{}", resolved_arg));
            }
            "u8" => {
                outputs::lines_main_push(&format!("        increment__ptr .{}", resolved_arg));
            }
            "u16" => {
                outputs::lines_main_push(&format!(
                    "        plus_equals__ptr_u8 .{} 2",
                    resolved_arg
                ));
            }
            "u24" => {
                outputs::lines_main_push(&format!(
                    "        plus_equals__ptr_u8 .{} 3",
                    resolved_arg
                ));
            }
            _ => {
                errmsg(
                    part.ln_no,
                    &format!(
                        "FOR: Unsupported basetype loopable `{}`.",
                        basetype_loopable
                    ),
                );
                return true;
            }
        }
    }
    //------------------------------------------------------------------------//
    // now set the value of loopable_index (if desired)                       //
    //------------------------------------------------------------------------//
    if get_loopable_index {
        outputs::lines_main_push(&format!(
            "        {} .{} .{}",
            eq_fn, loopable_index, temp_loop_ctr_var
        ));
    }

    outputs::lines_main_push(&format!("        {} .{}", increment_fn, temp_loop_ctr_var));
    outputs::lines_main_push("");

    return false;
}

pub fn now(part: LinePart) -> bool {
    let next: LinePart;

    next = part.clone();
    if next.next != "for" {
        errmsg(part.ln_no, &format!("Expected `for` got `{}`.", next.next));
        return true;
    }

    match is_for_loop(part.clone()) {
        Some(unmodified) => {
            if unmodified {
                return as_for_loop(part.clone(), false);
            }
        }
        None => {
            return true;
        }
    }

    match is_for_all_loop(part.clone()) {
        Some(unmodified) => {
            if unmodified {
                return as_for_loop(part.clone(), true);
            }
        }
        None => {
            return true;
        }
    }

    match is_enumerated_for_loop(part.clone()) {
        Some(enumerated) => {
            if enumerated {
                return as_enumerated_for_loop(part.clone(), false);
            }
        }
        None => {
            // there was an error in checking for an enumerated loop
            return true;
        }
    }

    match is_enumerated_for_all_loop(part.clone()) {
        Some(enumerated) => {
            if enumerated {
                return as_enumerated_for_loop(part.clone(), true);
            }
        }
        None => {
            // there was an error in checking for an enumerated loop
            return true;
        }
    }

    return false;
}
