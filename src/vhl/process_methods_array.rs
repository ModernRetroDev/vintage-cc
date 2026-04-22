use crate::vhl::outputs;

use crate::vhl::errmsg::errmsg;
use crate::vhl::line_part::LinePart;
use crate::vhl::methods;


pub fn init() {
    // len - get array length
    methods::declare_prototype("^array,8", "len", "_array8__len",
        // arg_names
        vec!(),
        // arg_types
        vec!(),
        // arg_is_opt
        vec!(),
        // ret_types
        vec!("u8".to_string()),
    );
    methods::declare_prototype("^array,16", "len", "_array16__len",
        // arg_names
        vec!(),
        // arg_types
        vec!(),
        // arg_is_opt
        vec!(),
        // ret_types
        vec!("u16".to_string()),
    );

    // cap - get array capacity
    methods::declare_prototype("^array,8", "cap", "_array8__cap",
        // arg_names
        vec!(),
        // arg_types
        vec!(),
        // arg_is_opt
        vec!(),
        // ret_types
        vec!("u8".to_string()),
    );
    methods::declare_prototype("^array,16", "cap", "_array16__cap",
        // arg_names
        vec!(),
        // arg_types
        vec!(),
        // arg_is_opt
        vec!(),
        // ret_types
        vec!("u16".to_string()),
    );
}

pub fn now(part: LinePart, _line: &str) -> bool {
    let methname: String = match methods::get_method_name(&part) {
        Some(m) => m,
        None    => {
            errmsg(part.ln_no, &format!(
                "Unable to get method name from method call."));
            return true;
        }
    };
    let varname: String = match methods::get_variable_name(&part) {
        Some(v) => v,
        None    => {
            errmsg(part.ln_no, &format!(
                "Unable to get variable name from method call."));
            return true;
        }
    };

    let methname_str = &methname[..];
    match methname_str {
        "len" => {
            //----------------------------------------------------------------//
            // len - get array length                                         //
            //----------------------------------------------------------------//
            let vtype: String = match outputs::get_vartype(&varname) {
                Some(typ) => {
                    typ.clone()
                },
                None => {
                    errmsg(part.ln_no, &format!(
                        "Unable to determine vartype of `{}`.", &varname));
                    return true;
                }
            };

            if vtype.starts_with("array,8,") {
                let retval: String = "_array8__len__ret_0".to_string();
                outputs::mark_temptype_in_active_fn(
                    &format!("var__u8 {}", retval));
                outputs::lines_main_push(
                    &format!("    get_length__arr8 .{} .{}", retval, varname));
                //
            } else if vtype.starts_with("array,16,") {
                let retval: String = "_array16__len__ret_0".to_string();
                outputs::mark_temptype_in_active_fn(
                    &format!("var__u16 {}", retval));
                outputs::lines_main_push(
                    &format!("    get_length__arr16 .{} .{}", retval, varname));
                //
            }
        },
        "cap" => {
            //----------------------------------------------------------------//
            // cap - get array capacity                                       //
            //----------------------------------------------------------------//
            let vtype: String = match outputs::get_vartype(&varname) {
                Some(typ) => {
                    typ.clone()
                },
                None => {
                    errmsg(part.ln_no, &format!(
                        "Unable to determine vartype of `{}`.", &varname));
                    return true;
                }
            };

            if vtype.starts_with("array,8,") {
                let retval: String = "_array8__cap__ret_0".to_string();
                outputs::mark_temptype_in_active_fn(
                    &format!("var__u8 {}", retval));
                outputs::lines_main_push(
                    &format!("    get_alloc__arr8 .{} .{}", retval, varname));
                //
            } else if vtype.starts_with("array,16,") {
                let retval: String = "_array16__cap__ret_0".to_string();
                outputs::mark_temptype_in_active_fn(
                    &format!("var__u16 {}", retval));
                outputs::lines_main_push(
                    &format!("    get_alloc__arr16 .{} .{}", retval, varname));
                //
            }
        },
        _ => {
            errmsg(part.ln_no, &format!(
                "Unsupported method `{}` for type array.", methname_str));
            return true;
        }
    }

    return false
}
