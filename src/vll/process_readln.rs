use crate::vll::builtins;
use crate::vll::check;
use crate::vll::get;
use crate::vll::outputs;

use crate::vll::line_part::LinePart;

use crate::vll::errmsg::errmsg;
use crate::vll::errmsg::VError;

pub fn now(part: LinePart) -> Result<(), VError> {
    let str_var = part.get_next().next;
    let str_var_part = part.get_next();
    let str_var_res: String;

    builtins::mark_as_used(&part.next);

    check::is_varname(str_var_part)?;
    str_var_res = get::var_fullname(&str_var);

    //------------------------------------------------------------------------//
    // Extract the variable name                                              //
    //------------------------------------------------------------------------//
    let var_type = outputs::get_vartype(&str_var_res).unwrap();
    if var_type == "str8" || var_type == "str16" {
        // these are okay
    } else {
        return errmsg(
            part.ln_no,
            &format!(
                "Expected a `str` type; got `{}`, which is type `{}`",
                str_var, var_type
            ),
        );
    }

    let err_var_res = get::errvar_fullname();

    outputs::mainfn_append(&format!("   ; readln {}", str_var));

    outputs::mainfn_append(&format!("   lda #<{}", str_var_res));
    outputs::mainfn_append("   sta ZP_PTR_1");
    outputs::mainfn_append(&format!("   lda #>{}", str_var_res));
    outputs::mainfn_append("   sta ZP_PTR_1+1");
    outputs::mainfn_append("   jsr _readln");
    outputs::mainfn_append(&format!("   sta {err_var_res}"));
    outputs::mainfn_append("");

    return Ok(());
}
