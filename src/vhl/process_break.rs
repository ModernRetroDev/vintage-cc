use crate::vhl::check;
use crate::vhl::outputs;

use crate::vhl::errmsg::errmsg;
use crate::vhl::errmsg::VError;
use crate::vhl::line_part;
use crate::vhl::line_part::LinePart;

pub fn now(part: LinePart, line: &str) -> Result<(), VError> {
    let loop_label: Option<String>;

    // Check for a valid line terminator. `;/?`
    let ln_term: String = match line_part::get_line_terminator(line) {
        Some(t) => t,
        None => {
            return errmsg(
                part.ln_no,
                &format!("Statements must end with a terminator; generally a `;`."),
            );
        }
    };
    if ln_term != ";" {
        return errmsg(
            part.ln_no,
            &format!("This statement can't recoverably fail; must use a `;` terminator."),
        );
    }

    if part.next == "break;" {
        loop_label = None;
    } else {
        let mut label_str = part.rem.clone();
        label_str = label_str.trim().to_string();
        label_str = label_str[..label_str.len() - 1].to_string();
        label_str = label_str.trim().to_string();

        check::loop_label_is_valid(&label_str, part.ln_no, false)?;

        if !outputs::blktypes_has_named_loop(&label_str) {
            return errmsg(
                part.ln_no,
                &format!(
                    "Can't break named loop `{}`, as it isn't active.",
                    label_str
                ),
            );
        }

        loop_label = Some(label_str);
    }

    //------------------------------------------------------------------------//
    // Make sure that we are within at least one loop construct.              //
    //------------------------------------------------------------------------//
    if !outputs::blktypes_has_loop() {
        return errmsg(
            part.ln_no,
            &format!("Keyword `break` can not be used outside of a loop."),
        );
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

    return Ok(());
}
