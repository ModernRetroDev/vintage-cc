use crate::vhl::evalpart;
use crate::vhl::outputs;

use crate::vhl::errmsg::errmsg;
use crate::vhl::line_part::LinePart;

pub fn now(part: LinePart) -> bool {
    let mut next: LinePart;
    let loop_label: Option<String>;

    next = part.clone();
    if next.next == "loop" {
    } else if next.next == "loop{" {
        errmsg(
            part.ln_no,
            &format!("There must be at least one space between `loop` keyword and `{{`."),
        );
        return true;
    } else {
        errmsg(part.ln_no, &format!("Expected `loop` got `{}`.", next.next));
        return true;
    }

    next = next.get_next();
    if next.next != "{" {
        errmsg(
            part.ln_no,
            &format!("Loop keywords must be immediately followed by a `{{`."),
        );
        return true;
    }

    next = next.get_next();
    if next.next == "" {
        loop_label = None;
    } else if !next.next.starts_with("@") {
        errmsg(
            part.ln_no,
            &format!(
                "Loop labels must start with an `@` char; got `{}`.",
                next.next.chars().nth(0).unwrap()
            ),
        );
        return true;
    } else if evalpart::is_valid_loop_label(&next.next) {
        loop_label = Some(next.next[1..].to_string());
    } else {
        errmsg(
            part.ln_no,
            &format!("Invalid loop label provided; got `{}`.", &next.next),
        );
        return true;
    }

    match loop_label {
        Some(label) => {
            outputs::blktypes_push(&format!("loop:{}", label));
            outputs::push_bind_event(part.ln_no, &format!("loop:{}", label));
        }
        None => {
            outputs::blktypes_push("loop");
            outputs::push_bind_event(part.ln_no, "loop");
        }
    }

    outputs::lines_main_push(&format!("    # loop {}", part.rem));
    outputs::lines_main_push("    loop");
    outputs::lines_main_push("");

    return false;
}
