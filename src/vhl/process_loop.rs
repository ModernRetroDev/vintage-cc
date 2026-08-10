use crate::vhl::check;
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
