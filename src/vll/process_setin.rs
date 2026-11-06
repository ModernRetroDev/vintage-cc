use crate::vll::builtins;
use crate::vll::check;
use crate::vll::get;
use crate::vll::outputs;

use crate::vll::line_part::LinePart;

use crate::vll::errmsg::errmsg;
use crate::vll::errmsg::VError;

fn as_type_default(_part: LinePart) -> Result<(), VError> {
    match &outputs::get_platform()[..] {
        "f256k" => {
            outputs::mainfn_append("   ; setin__default");
            outputs::mainfn_append("   lda #VINTAGE_IO_TARGET__STDIN");
            outputs::mainfn_append("   sta VINTAGE_IO_TARGET");
            outputs::mainfn_append("");
        }
        _ => {
            outputs::mainfn_append("   ; setin__default");
            outputs::mainfn_append("   jsr CLRCHN");
            outputs::mainfn_append("");
        }
    }

    return Ok(());
}

fn as_type_file(part: LinePart) -> Result<(), VError> {
    let file_var = part.get_next().next;
    let file_var_part = part.get_next();
    let file_var_res: String;

    builtins::mark_as_used(&part.next);

    // read in the file variable name
    check::is_varname(file_var_part)?;
    file_var_res = get::var_fullname(&file_var);

    let err_var_res = get::errvar_fullname();

    outputs::mainfn_append(&format!("   ; setin__file {}", file_var));
    outputs::mainfn_append(&format!("   lda #<{}", file_var_res));
    outputs::mainfn_append("   sta ZP_PTR_1");
    outputs::mainfn_append(&format!("   lda #>{}", file_var_res));
    outputs::mainfn_append("   sta ZP_PTR_1+1");
    outputs::mainfn_append("   jsr _setin__file");
    outputs::mainfn_append(&format!("   sta {err_var_res}"));
    outputs::mainfn_append("");

    return Ok(());
}

pub fn now(part: LinePart) -> Result<(), VError> {
    if part.next == "setin__default" {
        return as_type_default(part);
    } else if part.next == "setin__file" {
        return as_type_file(part);
    } else {
        return errmsg(
            part.ln_no,
            &format!("Unhandled builtin function variant `{}`.", part.next),
        );
    }
}
