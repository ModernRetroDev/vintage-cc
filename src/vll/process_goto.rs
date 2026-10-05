use crate::vll::outputs;

use crate::vll::line_part::LinePart;

use crate::vll::errmsg::errmsg;
use crate::vll::errmsg::VError;

pub fn now(part: LinePart) -> Result<(), VError> {
    let globname: String;
    let labelname: String;

    if part.next != "goto" {
        return errmsg(
            part.ln_no,
            &format!("Expected `goto`; got `{}`.", part.next),
        );
    }

    labelname = part.get_next().next;

    globname = format!("label__{}__{}", outputs::get_active_fn(), labelname);

    println!("TODO[VLL]: Double check that label is actually defined!");

    outputs::mainfn_append(&format!("   ; goto {}", labelname));
    outputs::mainfn_append(&format!("   jmp {}", globname));

    return Ok(());
}
