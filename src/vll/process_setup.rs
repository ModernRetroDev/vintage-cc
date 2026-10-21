use crate::vll::builtins;
use crate::vll::check;
use crate::vll::get;
use crate::vll::outputs;

use crate::vll::line_part::LinePart;

use crate::vll::errmsg::errmsg;
use crate::vll::errmsg::VError;

fn as_type_file(part: LinePart) -> Result<(), VError> {
    let retvar = part.get_next().next;
    let retvar_part = part.get_next();
    let retvar_res: String;
    let fmode = retvar_part.get_next().next;
    let fmode_part = retvar_part.get_next();
    let fmode_res: String;
    let fchan: String;
    let fchan_part: LinePart;
    let fchan_res: String;
    let fname: String;
    let fname_part: LinePart;
    let fname_res: String;
    let value_str: String;
    let mut str_bytes: Vec<u8> = Vec::new();

    builtins::mark_as_used(&part.next);

    // read in the file variable name
    check::is_varname(retvar_part.clone())?;
    retvar_res = get::var_fullname(&retvar);

    // read in the file mode
    if fmode_part.is_varname() {
        fmode_res = get::var_fullname(&fmode);
        fchan = fmode_part.get_next().next;
        fchan_part = fmode_part.get_next();
    } else {
        let achar = retvar_part.get_next_char();
        match achar {
            Some(val) => {
                fmode_res = char::from(val).to_string();
                fchan = fmode_part.get_next().next;
                fchan_part = fmode_part.get_next_after_char();
            }
            None => {
                return errmsg(part.ln_no, "Malformed char.");
            }
        }
    }

    // read in the file channel
    check::is_varname(fchan_part.clone())?;
    fchan_res = get::var_fullname(&fchan);
    fname = fchan_part.get_next().next;
    fname_part = fchan_part.get_next();

    // read in the file name
    if fname_part.is_varname() {
        // we are referencing a variable... resolve name
        fname_res = get::var_fullname(&fname);
    } else {
        // else; we need to make and store this str8 data
        match fmode_part.get_next_str() {
            Some(next_part) => {
                value_str = next_part.next;
            }
            None => {
                return errmsg(part.ln_no, "Malformed string.");
            }
        }
        fname_res = get::unique_str8_varname();

        outputs::set_var_index(&fname_res);
        outputs::varnames_append(&fname_res);
        outputs::vartypes_append("str8");

        let stop = value_str.len() - 1;
        let str_data = &value_str[1..stop];
        for byte in str_data.bytes() {
            str_bytes.push(byte);
        }

        outputs::varvalues_append(str_bytes);
    }

    // READ = 0; WRITE = 1
    let fmode_u8: u8 = match &fmode_res[..] {
        "r" => 0,
        "w" => 1,
        _ => {
            return errmsg(
                part.ln_no,
                &format!("Unsupported file mode `{}`.", fmode_res),
            );
        }
    };

    outputs::mainfn_append(&format!("   ; setup__file {} {} {}", retvar, fmode, fname));
    outputs::mainfn_append(&format!("   lda #<{}", retvar_res));
    outputs::mainfn_append("   sta ZP_PTR_1");
    outputs::mainfn_append(&format!("   lda #>{}", retvar_res));
    outputs::mainfn_append("   sta ZP_PTR_1+1");
    //
    outputs::mainfn_append(&format!("   lda #<{}", fname_res));
    outputs::mainfn_append("   sta ZP_PTR_2");
    outputs::mainfn_append(&format!("   lda #>{}", fname_res));
    outputs::mainfn_append("   sta ZP_PTR_2+1");
    //
    outputs::mainfn_append(&format!("   lda {}", fchan_res));
    outputs::mainfn_append(&format!("   sta r1"));
    //
    outputs::mainfn_append("   clc");
    outputs::mainfn_append("   adc #1");
    outputs::mainfn_append(&format!("   sta r0"));
    //
    outputs::mainfn_append("   jsr _setup__file");
    outputs::mainfn_append("");

    return Ok(());
}

pub fn now(part: LinePart) -> Result<(), VError> {
    if part.next == "setup__file" {
        return as_type_file(part);
    } else {
        return errmsg(
            part.ln_no,
            &format!("Unhandled builtin function variant `{}`.", part.next),
        );
    }
}
