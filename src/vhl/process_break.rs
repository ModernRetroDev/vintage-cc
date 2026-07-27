use crate::vhl::outputs;

use crate::vhl::errmsg::errmsg;
use crate::vhl::line_part::LinePart;

pub fn now(part: LinePart) -> bool {
    let mut next: LinePart;
    let loop_label: Option<String>;

    next = part.clone();
    if next.next == "break;" {
        loop_label = None;
    } else if next.next == "break" {
        next = next.get_next();
        if next.next == ";" {
            loop_label = None;
        } else if next.next.starts_with("@") {
            if next.next.ends_with(";") {
                let stop = next.next.len() - 1;
                loop_label = Some(next.next[1..stop].to_string());
            } else {
                errmsg(
                    part.ln_no,
                    &format!("Function call is missing a trailing semicolon."),
                );
                return true;
            }

            if !outputs::blktypes_has_named_loop(&loop_label.as_ref().unwrap()) {
                errmsg(
                    part.ln_no,
                    &format!(
                        "BREAK: Can't break named loop `{}`, as it isn't active.",
                        loop_label.unwrap()
                    ),
                );
                return true;
            }
        } else {
            errmsg(
                part.ln_no,
                &format!(
                    "Loop labels must start with an `@` char; got `{}`.",
                    next.next.chars().nth(0).unwrap()
                ),
            );
            return true;
        }
    } else {
        errmsg(
            part.ln_no,
            &format!("Expected `break` got `{}`.", next.next),
        );
        return true;
    }

    //------------------------------------------------------------------------//
    // Make sure that we are within at least one loop construct.              //
    //------------------------------------------------------------------------//
    if !outputs::blktypes_has_loop() {
        errmsg(
            part.ln_no,
            &format!("Keyword `break` can not be used outside of a loop."),
        );
        return true;
    }

    outputs::lines_main_push(&format!("    # break {}", part.rem));
    match loop_label {
        Some(label) => {
            outputs::lines_main_push(&format!("    goto loop_{}", label));
            outputs::push_bind_event(part.ln_no, &format!("break:{label}"));
        }
        None => {
            outputs::lines_main_push("    break");
            outputs::push_bind_event(part.ln_no, "break");
        }
    }
    outputs::lines_main_push("");

    return false;
}
