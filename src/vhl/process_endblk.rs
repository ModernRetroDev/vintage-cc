use crate::vhl::outputs;

use crate::vhl::errmsg::errmsg;
use crate::vhl::errmsg::VError;
use crate::vhl::line_part::LinePart;
use crate::vhl::process_if_rpn;

pub fn now(part: LinePart, line: &str) -> Result<(), VError> {
    let mut is_else: bool = false;
    let mut is_elif: bool = false;
    let mut next: LinePart;

    // check if this endblock line is actually `} else {`
    next = part.get_next()?;
    if next.next == "else" {
        next = next.get_next()?;
        if next.next == "{" {
            is_else = true;
        } else if next.next == "if" {
            is_elif = true;
        }
    }

    if outputs::defblk_is_active() {
        outputs::set_active_defblk("~");
        return Ok(());
    } else if outputs::globalblk_is_active() {
        outputs::set_active_globalblk("~", 0);
        return Ok(());
    }

    match outputs::blktypes_pop() {
        Some(blktype) => {
            let blktype_str = &blktype[..];
            match blktype_str {
                "fn" => {
                    if is_else {
                        return errmsg(
                            part.ln_no,
                            &format!("An else block can not follow a fn block."),
                        );
                    }

                    let active_fn: String = outputs::get_active_fn();
                    if outputs::required_fn_rets_is_nonzero(&active_fn) {
                        if !outputs::fn_has_trailing_return(&active_fn) {
                            return errmsg(
                                part.ln_no,
                                &format!(
                                    "FN `{}` is missing a final return statement.",
                                    &active_fn
                                ),
                            );
                        }
                    }
                    outputs::push_bind_event(part.ln_no, "endfn");
                    outputs::set_active_fn("", 0, false);
                }
                "if" => {
                    if is_else {
                        // an if block is ending and an else block beginning
                        outputs::blktypes_push("else");
                        outputs::push_bind_event(part.ln_no, "else");

                        outputs::lines_main_push("    # } else {");
                        outputs::lines_main_push("    else");
                    } else if is_elif {
                        // an if block is ending and an else block beginning
                        outputs::blktypes_push("else");

                        outputs::lines_main_push("    # } else if ... {");
                        outputs::lines_main_push("    else");
                        return process_if_rpn::now(part, line);
                    } else {
                        // an if block is ending; no follow-up block
                        outputs::push_bind_event(part.ln_no, "endif");
                        outputs::lines_main_push("    endif");
                        outputs::lines_main_push("");
                    }
                }
                "elif" => {
                    if is_else {
                        // an elif block is ending and an else block beginning
                        outputs::blktypes_push("else");
                        outputs::push_bind_event(part.ln_no, "else");

                        outputs::lines_main_push("    else");
                        outputs::lines_main_push("    # } else {");
                    } else if is_elif {
                        // an if block is ending and an else block beginning
                        outputs::blktypes_push("else");

                        outputs::lines_main_push("    # else if");
                        outputs::lines_main_push("    else");
                        return process_if_rpn::now(part, line);
                    } else {
                        // an if block is ending; no follow-up block
                        let mut endif_ctr: u8 = 1;
                        loop {
                            match outputs::blktypes_peek() {
                                Some(btype) => {
                                    if btype == "else" {
                                        outputs::blktypes_pop();
                                        endif_ctr += 1;
                                    } else {
                                        break;
                                    }
                                }
                                None => {
                                    break;
                                }
                            }
                        }

                        outputs::push_bind_event(part.ln_no, "endif");
                        outputs::lines_main_push(&format!("    endif {}", endif_ctr));
                        outputs::lines_main_push("");
                    }
                }
                "else" => {
                    if is_else {
                        return errmsg(
                            part.ln_no,
                            &format!("An else block can not follow an else block."),
                        );
                    }
                    let mut endif_ctr: u8 = 1;
                    loop {
                        match outputs::blktypes_peek() {
                            Some(btype) => {
                                if btype == "else" {
                                    outputs::blktypes_pop();
                                    endif_ctr += 1;
                                } else {
                                    break;
                                }
                            }
                            None => {
                                break;
                            }
                        }
                    }

                    outputs::push_bind_event(part.ln_no, "endif");
                    if endif_ctr > 1 {
                        outputs::lines_main_push(&format!("    endif {}", endif_ctr));
                        outputs::lines_main_push("");
                    } else {
                        outputs::lines_main_push("    endif");
                        outputs::lines_main_push("");
                    }
                }
                "loop" => {
                    _ = outputs::loop_ctr_types_pop();
                    outputs::push_bind_event(part.ln_no, "endloop");
                    outputs::lines_main_push("    endloop");
                    outputs::lines_main_push("");
                }
                _ => {
                    if blktype_str.starts_with("lockloop;") {
                        let lockvar0 = blktype_str.find(';').unwrap() + 1;
                        if blktype_str.contains(":") {
                            let loop_label0 = blktype_str.find(':').unwrap() + 1;
                            let lockvar = &blktype_str[lockvar0..loop_label0 - 2];
                            _ = outputs::loop_ctr_types_pop();
                            outputs::push_bind_event(part.ln_no, "endloop");
                            outputs::push_var_bind_event(&lockvar, part.ln_no, "unlock");
                            outputs::lines_main_push("    endloop");
                            outputs::lines_main_push(&format!(
                                "    label loop_{}",
                                &blktype_str[loop_label0..]
                            ));
                            outputs::lines_main_push("");
                        } else {
                            let lockvar = &blktype_str[lockvar0..];
                            _ = outputs::loop_ctr_types_pop();
                            outputs::push_bind_event(part.ln_no, "endloop");
                            outputs::push_var_bind_event(&lockvar, part.ln_no, "unlock");
                            outputs::lines_main_push("    endloop");
                            outputs::lines_main_push("");
                        }
                    } else if blktype_str.starts_with("loop:") {
                        _ = outputs::loop_ctr_types_pop();
                        outputs::push_bind_event(part.ln_no, "endloop");
                        outputs::lines_main_push("    endloop");
                        outputs::lines_main_push(&format!("    label loop_{}", &blktype_str[5..]));
                        outputs::lines_main_push("");
                    } else {
                        return errmsg(
                            part.ln_no,
                            &format!("Unhandled blktype `{}` at block end.", blktype_str),
                        );
                    }
                }
            }
        }
        None => {
            return errmsg(part.ln_no, &format!("Unmatched block end character `}}`."));
        }
    }

    return Ok(());
}
