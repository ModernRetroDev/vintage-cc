use crate::vll::builtins;
use crate::vll::get;
use crate::vll::outputs;

use crate::vll::line_part::LinePart;

use crate::vll::errmsg::errmsg;
use crate::vll::errmsg::VError;

fn as_type_file(part: LinePart) -> Result<(), VError> {
    let filevar = part.get_next().next;
    let filevar_part = part.get_next();
    let filevar_res: String;

    builtins::mark_as_used(&part.next);

    if !filevar_part.is_varname() {
        return errmsg(part.ln_no, &format!("Expected varname, got `{}`", filevar));
    }
    filevar_res = get::var_fullname(&filevar);

    //------------------------------------------------------------------------//
    // Extract the variable name                                              //
    //------------------------------------------------------------------------//
    let vartype = outputs::get_vartype(&filevar_res).unwrap();
    if vartype != "file" {
        return errmsg(
            part.ln_no,
            &format!(
                "Expected a file type; got `{}`, which is type `{}`",
                filevar, vartype
            ),
        );
    }

    let errvar_res = get::errvar_fullname();

    outputs::mainfn_append(&format!("   ; close__file {}", filevar));
    outputs::mainfn_append(&format!("   lda #<{}", filevar_res));
    outputs::mainfn_append("   sta ZP_PTR_1");
    outputs::mainfn_append(&format!("   lda #>{}", filevar_res));
    outputs::mainfn_append("   sta ZP_PTR_1+1");
    outputs::mainfn_append("   jsr _close__file");
    outputs::mainfn_append(&format!("   sta {errvar_res}"));
    outputs::mainfn_append("");

    return Ok(());
}

pub fn now(part: LinePart) -> Result<(), VError> {
    if part.next == "close__file" {
        return as_type_file(part);
    } else {
        return errmsg(
            part.ln_no,
            &format!("Unhandled builtin function variant `{}`.", part.next),
        );
    }
}
