use crate::vhl::errmsg::errmsg;
use crate::vhl::errmsg::VError;
use crate::vhl::outputs;

pub fn resolve_line(ln_no: u64, line: &str) -> Result<String, VError> {
    let mut resolved: String = "".to_string();
    let mut context: String = "search".to_string();
    let mut escaped: bool = false;
    let mut defstr: String = "".to_string();

    if !line.contains("#") {
        return Ok(line.to_string());
    }

    for c in line.chars() {
        match &context[..] {
            "search" => {
                // Searching for a preproc definition or string
                if c == '#' {
                    context = "in_def".to_string();
                } else if c == '"' {
                    context = "in_string".to_string();
                    resolved.push(c);
                } else if c == '\'' {
                    context = "in_quote".to_string();
                    resolved.push(c);
                } else {
                    resolved.push(c);
                }
                continue;
            }
            "in_def" => {
                if c == '_' || c.is_uppercase() || c.is_digit(10) {
                    defstr.push(c);
                    continue;
                } else {
                    if !outputs::preproc_def_exists(&defstr) {
                        _ = errmsg(
                            ln_no,
                            &format!("Definition name `#{}` does not exist.", &defstr),
                        );
                        return Err(VError::Handled);
                    } else {
                        match outputs::preproc_get_def_str(&defstr) {
                            Some(defval) => {
                                resolved.push_str(&defval);
                                defstr = "".to_string();
                            }
                            None => {
                                _ = errmsg(
                                    ln_no,
                                    &format!("Unable to resolve definition `#{}`.", &defstr),
                                );
                                return Err(VError::Handled);
                            }
                        }
                    }

                    if c == '#' {
                        context = "in_def".to_string();
                    } else if c == '"' {
                        context = "in_string".to_string();
                    } else if c == '\'' {
                        context = "in_quote".to_string();
                    } else {
                        context = "search".to_string();
                        resolved.push(c);
                    }
                    continue;
                }
            }
            "in_string" => {
                if escaped {
                    escaped = false;
                } else {
                    if c == '\\' {
                        escaped = true;
                    } else if c == '"' {
                        // end of the string
                        context = "search".to_string();
                    }
                }
                resolved.push(c);
                continue;
            }
            "in_quote" => {
                if escaped {
                    escaped = false;
                } else {
                    if c == '\\' {
                        escaped = true;
                    } else if c == '\'' {
                        // end of the quote
                        context = "search".to_string();
                    }
                }
                resolved.push(c);
                continue;
            }
            _ => {}
        }
    }

    return Ok(resolved);
}

fn defname_matches_defblk(defname: &str) -> bool {
    let defblk: String = outputs::get_active_defblk();
    if defblk == "" {
        return true;
    }

    let prefix: String = format!("{}__", defblk);
    return defname.starts_with(&prefix);
}

fn defname_is_valid(defname: &str) -> bool {
    let defblk: String = outputs::get_active_defblk();
    let prefix: String;
    let mut ctr: u8 = 0;
    let mut uscored: bool = false;

    if defblk == "" {
        prefix = "".to_string();
    } else {
        prefix = format!("{}__", defblk);
    }

    let prefix_len = prefix.len();

    let substr: String = defname[prefix_len..].to_string();

    for c in substr.chars() {
        if ctr == 0 {
            if c == '_' || c.is_digit(10) {
                return false;
            }
            if !c.is_uppercase() {
                return false;
            }
            ctr += 1;
            continue;
        }

        if c == '_' {
            if uscored {
                return false;
            }
            uscored = true;
        } else if c.is_uppercase() || c.is_digit(10) {
            uscored = false;
        } else {
            return false;
        }

        ctr += 1;
    }

    return true;
}

fn get_defname(line: &str) -> String {
    let mut leading: bool = true;
    let mut defname: String = "".to_string();

    for c in line.chars() {
        if leading {
            if c == ' ' || c == '\t' {
                continue;
            } else {
                defname.push(c);
                leading = false;
            }
        } else {
            if c == ' ' || c == '\t' {
                break;
            } else {
                defname.push(c);
            }
        }
    }
    return defname;
}

fn get_defvalue(line: &str) -> String {
    let mut leading: bool = true;
    let mut get_value: bool = false;
    let mut defvalue: String = "".to_string();

    for c in line.chars() {
        if get_value {
            if leading {
                if c == ' ' || c == '\t' {
                    continue;
                } else {
                    defvalue.push(c);
                    leading = false;
                }
            } else {
                if c == ' ' || c == '\t' {
                    break;
                } else {
                    defvalue.push(c);
                }
            }
        } else {
            if leading {
                if c == ' ' || c == '\t' {
                    continue;
                } else {
                    leading = false;
                }
            } else {
                if c == ' ' || c == '\t' {
                    get_value = true;
                    leading = true;
                    continue;
                }
            }
        }
    }
    defvalue = defvalue.trim().to_string();

    return defvalue;
}

fn defvalue_includes_def(defvalue: &str) -> bool {
    if defvalue.contains("#") {
        println!("[TODO]: Make sure that defs don't include other defs");
    }
    return false;
}

pub fn load_def(ln_no: u64, line: &str) -> Result<(), VError> {
    let defname: String = get_defname(line);

    //------------------------------------------------------------------------//
    // Make sure the defname has the correct defblk prefix.                   //
    //------------------------------------------------------------------------//
    if !defname_matches_defblk(&defname) {
        let prefix: String = format!("{}__", outputs::get_active_defblk());
        return errmsg(
            ln_no,
            &format!(
                "Invalid definition `{}`; must start with `{}`.",
                &defname, prefix
            ),
        );
    }

    //------------------------------------------------------------------------//
    // Make sure the defname is otherwise syntactically correct.              //
    //------------------------------------------------------------------------//
    if !defname_is_valid(&defname) {
        return errmsg(
            ln_no,
            &format!("Invalid name `{}` used in definition.", &defname),
        );
    }

    //------------------------------------------------------------------------//
    // Make sure the defname isn't already in use.                            //
    //------------------------------------------------------------------------//
    if outputs::preproc_def_exists(&defname) {
        return errmsg(
            ln_no,
            &format!("Definition name `{}` is already in use.", &defname),
        );
    }

    let defvalue: String = get_defvalue(line);
    if defvalue_includes_def(&defvalue) {
        return errmsg(
            ln_no,
            &format!("Definitions can not contain other definitions."),
        );
    }

    outputs::defblk_push(&defname, &defvalue);

    return Ok(());
}
