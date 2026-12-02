use crate::vhl::check;
use crate::vhl::outputs;

use crate::vhl::errmsg::errmsg;
use crate::vhl::errmsg::VError;
use crate::vhl::line_part::LinePart;

pub fn now(part: LinePart, line: &str) -> Result<(), VError> {
    //
    let global_blk_name: String;
    let varname: String;
    let varname_len: usize;
    let mut varname_raw: LinePart;
    let global_ref: bool = true;
    let is_mutable: bool;
    let is_undef: bool = false;

    if outputs::get_active_fn() == "" {
        return errmsg(
            part.ln_no,
            &format!("Statement `glob` not allowed outside functions; did you mean `global`?"),
        );
    }

    if outputs::get_fn_nondef_lns_started_in_active_fn() {
        return errmsg(
            part.ln_no,
            &format!("Let statements cannot follow non-let statements within a function."),
        );
    }

    // Check for a valid line terminator. `;/?`
    check::line_termination(false, line, part.ln_no)?;

    varname_raw = part.get_next()?;

    if varname_raw.next == "mut" {
        is_mutable = true;
        varname_raw = varname_raw.get_next()?;
    } else {
        is_mutable = false;
    }
    varname_len = varname_raw.next.len() - 1;

    let final_char = match varname_raw.next.chars().nth(varname_len) {
        Some(nth) => nth,
        None => {
            return errmsg(
                part.ln_no,
                &format!("Failed to get final character from varname."),
            );
        }
    };

    if final_char == ':' {
        return errmsg(
            part.ln_no,
            &format!("Types are not specified when indicating global usage."),
        );
    } else if final_char == ';' {
        varname = (varname_raw.next[..varname_len]).to_string();
    } else {
        return errmsg(
            part.ln_no,
            &format!(
                "Expected varname terminated with `;`, got `{}`.",
                final_char
            ),
        );
    }

    let mut varname_only = varname.clone();
    if varname.contains("::") {
        let vname_parts: Vec<&str> = varname.split("::").collect();
        global_blk_name = vname_parts[0].to_string();
        varname_only = vname_parts[1].to_string();
    } else {
        global_blk_name = "_".to_string();
    }

    if !outputs::globalblk_is_defined(&global_blk_name) {
        return errmsg(
            part.ln_no,
            &format!(
                "Specified global block `{}` does not exist.",
                &global_blk_name
            ),
        );
    }

    let glob_vartype = match outputs::get_global_vartype(&global_blk_name, &varname_only) {
        Some(vt) => vt,
        None => {
            if global_blk_name == "_" {
                return errmsg(
                    part.ln_no,
                    &format!(
                        "Cannot reference `{}`; no unnamed global block was defined.",
                        varname_only
                    ),
                );
            } else {
                return errmsg(
                    part.ln_no,
                    &format!(
                        "Specified global `{}::{}` does not exist.",
                        &global_blk_name, &varname_only
                    ),
                );
            }
        }
    };

    if glob_vartype == "" {
        return errmsg(
            part.ln_no,
            &format!("Specified global variable `{}` does not exist.", &varname),
        );
    }

    let glob_is_mut = match outputs::get_global_is_mutable(&global_blk_name, &varname_only) {
        Some(vt) => vt,
        None => {
            return errmsg(
                part.ln_no,
                &format!("Specified global variable `{}` does not exist.", &varname),
            );
        }
    };

    if !glob_is_mut && is_mutable {
        return errmsg(
            part.ln_no,
            &format!(
                "Cannot create mutable reference to immutable global variable `{}`",
                &varname
            ),
        );
    }

    let mutable_elems = is_mutable;

    outputs::push_binding(
        &varname,
        part.ln_no,
        &glob_vartype,
        is_mutable,
        mutable_elems,
        global_ref,
        Some(&global_blk_name),
        is_undef,
    )?;

    // for globals, assume they are always defined
    outputs::push_var_bind_event(&varname, part.ln_no, "decl/def");
    outputs::mark_global_as_used(part.ln_no, &global_blk_name, &varname);

    return Ok(());
}
