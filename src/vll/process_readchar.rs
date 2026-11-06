use crate::vll::builtins;
use crate::vll::check;
use crate::vll::get;
use crate::vll::outputs;

use crate::vll::line_part::LinePart;

use crate::vll::errmsg::errmsg;
use crate::vll::errmsg::VError;

pub fn now(part: LinePart) -> Result<(), VError> {
    let a_char_var = part.get_next().next;
    let a_char_var_part = part.get_next();
    let a_char_var_res: String;

    builtins::mark_as_used(&part.next);

    check::is_varname(a_char_var_part)?;
    a_char_var_res = get::var_fullname(&a_char_var);

    //------------------------------------------------------------------------//
    // Extract the variable name                                              //
    //------------------------------------------------------------------------//
    let var_type = outputs::get_vartype(&a_char_var_res).unwrap();
    if var_type != "char" {
        return errmsg(
            part.ln_no,
            &format!(
                "Expected a `char` type; got `{}`, which is type `{}`",
                a_char_var, var_type
            ),
        );
    }

    let err_var_res = get::errvar_fullname();

    outputs::mainfn_append(&format!("   ; readchar {}", a_char_var));
    outputs::mainfn_append("   jsr _readchar");
    outputs::mainfn_append(&format!("   stx {a_char_var_res}"));
    outputs::mainfn_append(&format!("   sta {err_var_res}"));
    outputs::mainfn_append("");

    return Ok(());
}
