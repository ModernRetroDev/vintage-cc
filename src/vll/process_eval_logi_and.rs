use crate::vll::builtins;
use crate::vll::check;
use crate::vll::fn_args;
use crate::vll::get;
use crate::vll::outputs;

use crate::vll::line_part::LinePart;

use crate::vll::errmsg::errmsg;
use crate::vll::errmsg::VError;

fn as_types_8(part: LinePart) -> Result<(), VError> {
    let retvar = part.get_next().next;
    let retvar_part = part.get_next();
    let lhs = retvar_part.get_next().next;
    let lhs_part = retvar_part.get_next();
    let rhs = lhs_part.get_next().next;
    let rhs_part = lhs_part.get_next();
    let rhs_isvar: bool;
    let rhs_res: String;
    let lhs_isvar: bool;
    let lhs_res: String;
    let retvar_res: String;

    builtins::mark_as_used("eval_logi_and__8");

    lhs_isvar = lhs_part.is_varname();
    rhs_isvar = rhs_part.is_varname();

    check::is_varname(retvar_part)?;
    retvar_res = get::var_fullname(&retvar);

    if !(fn_args::is_type_u8(&lhs_part) || fn_args::is_type_i8(&lhs_part)) {
        return errmsg(part.ln_no, &format!("Expected an u8/i8 type; got `{lhs}`"));
    }
    if fn_args::is_type_u8(&lhs_part) {
        lhs_res = fn_args::get_u8_value_str(&lhs_part)?;
    } else {
        lhs_res = fn_args::get_i8_value_str(&lhs_part)?;
    }

    if !(fn_args::is_type_u8(&rhs_part) || fn_args::is_type_i8(&rhs_part)) {
        return errmsg(part.ln_no, &format!("Expected an u8/i8 type; got `{rhs}`"));
    }
    if fn_args::is_type_u8(&rhs_part) {
        rhs_res = fn_args::get_u8_value_str(&rhs_part)?;
    } else {
        rhs_res = fn_args::get_i8_value_str(&rhs_part)?;
    }

    outputs::mainfn_append(&format!("   ; eval_logi_and__8 {} {} {}", retvar, lhs, rhs));

    if !lhs_isvar && !rhs_isvar {
        if lhs_res != "#0" && rhs_res != "#0" {
            outputs::mainfn_append("   lda #1; always true");
        } else {
            outputs::mainfn_append("   lda #0; always false");
        }
        outputs::mainfn_append(&format!("   sta {}", retvar_res));
        outputs::mainfn_append("");
        return Ok(());
    }

    if lhs_isvar {
        outputs::mainfn_append(&format!("   ldx {}", lhs_res));
    } else {
        outputs::mainfn_append(&format!("   ldx #{}", lhs_res));
    }
    if rhs_isvar {
        outputs::mainfn_append(&format!("   ldy {}", rhs_res));
    } else {
        outputs::mainfn_append(&format!("   ldy #{}", rhs_res));
    }
    outputs::mainfn_append("   jsr _eval_logi_and__8");
    outputs::mainfn_append(&format!("   sta {retvar_res}"));
    outputs::mainfn_append("");

    return Ok(());
}

fn as_types_16(part: LinePart) -> Result<(), VError> {
    let retvar = part.get_next().next;
    let retvar_part = part.get_next();
    let lhs = retvar_part.get_next().next;
    let lhs_part = retvar_part.get_next();
    let rhs = lhs_part.get_next().next;
    let rhs_part = lhs_part.get_next();
    let rhs_isvar: bool;
    let rhs_res: String;
    let lhs_isvar: bool;
    let lhs_res: String;
    let retvar_res: String;

    builtins::mark_as_used("eval_logi_and__16");

    lhs_isvar = lhs_part.is_varname();
    rhs_isvar = rhs_part.is_varname();

    check::is_varname(retvar_part)?;
    retvar_res = get::var_fullname(&retvar);

    if !(fn_args::is_type_u16(&lhs_part) || fn_args::is_type_i16(&lhs_part)) {
        return errmsg(
            part.ln_no,
            &format!("Expected an u16/i16 type; got `{lhs}`"),
        );
    }
    if fn_args::is_type_u16(&lhs_part) {
        lhs_res = fn_args::get_u16_value_str(&lhs_part)?;
    } else {
        lhs_res = fn_args::get_i16_value_str(&lhs_part)?;
    }

    if !(fn_args::is_type_u16(&rhs_part) || fn_args::is_type_i16(&rhs_part)) {
        return errmsg(
            part.ln_no,
            &format!("Expected an u16/i16 type; got `{rhs}`"),
        );
    }
    if fn_args::is_type_u16(&rhs_part) {
        rhs_res = fn_args::get_u16_value_str(&rhs_part)?;
    } else {
        rhs_res = fn_args::get_i16_value_str(&rhs_part)?;
    }

    outputs::mainfn_append(&format!(
        "   ; eval_logi_and__16 {} {} {}",
        retvar, lhs, rhs
    ));

    if !lhs_isvar && !rhs_isvar {
        if lhs_res != "#0" && rhs_res != "#0" {
            outputs::mainfn_append("   lda #1; always true");
        } else {
            outputs::mainfn_append("   lda #0; always false");
        }
        outputs::mainfn_append(&format!("   sta {retvar_res}"));
        outputs::mainfn_append("");
        return Ok(());
    }

    if lhs_res.starts_with("#") {
        outputs::mainfn_append(&format!("   lda #<{}", &lhs_res[1..]));
        outputs::mainfn_append("   sta r0");
        //
        outputs::mainfn_append(&format!("   lda #>{}", &lhs_res[1..]));
        outputs::mainfn_append("   sta r0+1");
    } else {
        outputs::mainfn_append(&format!("   lda {lhs_res}"));
        outputs::mainfn_append("   sta r0");
        //
        outputs::mainfn_append(&format!("   lda {lhs_res}+1"));
        outputs::mainfn_append("   sta r0+1");
    }

    if rhs_res.starts_with("#") {
        outputs::mainfn_append(&format!("   lda #<{}", &rhs_res[1..]));
        outputs::mainfn_append("   sta r1");
        //
        outputs::mainfn_append(&format!("   lda #>{}", &rhs_res[1..]));
        outputs::mainfn_append("   sta r1+1");
    } else {
        outputs::mainfn_append(&format!("   lda {rhs_res}"));
        outputs::mainfn_append("   sta r1");
        //
        outputs::mainfn_append(&format!("   lda {rhs_res}+1"));
        outputs::mainfn_append("   sta r1+1");
    }

    outputs::mainfn_append("   jsr _eval_logi_and__16");
    outputs::mainfn_append(&format!("   sta {retvar_res}"));
    outputs::mainfn_append("");

    return Ok(());
}

fn as_types_24(part: LinePart) -> Result<(), VError> {
    let retvar = part.get_next().next;
    let retvar_part = part.get_next();
    let lhs = retvar_part.get_next().next;
    let lhs_part = retvar_part.get_next();
    let rhs = lhs_part.get_next().next;
    let rhs_part = lhs_part.get_next();
    let rhs_isvar: bool;
    let rhs_res: String;
    let lhs_isvar: bool;
    let lhs_res: String;
    let retvar_res: String;

    builtins::mark_as_used("eval_logi_and__24");

    lhs_isvar = lhs_part.is_varname();
    rhs_isvar = rhs_part.is_varname();

    check::is_varname(retvar_part)?;
    retvar_res = get::var_fullname(&retvar);

    if !(fn_args::is_type_u24(&lhs_part) || fn_args::is_type_i24(&lhs_part)) {
        return errmsg(
            part.ln_no,
            &format!("Expected an u24/i24 type; got `{lhs}`"),
        );
    }
    if fn_args::is_type_u24(&lhs_part) {
        lhs_res = fn_args::get_u24_value_str(&lhs_part)?;
    } else {
        lhs_res = fn_args::get_i24_value_str(&lhs_part)?;
    }

    if !(fn_args::is_type_u24(&rhs_part) || fn_args::is_type_i24(&rhs_part)) {
        return errmsg(
            part.ln_no,
            &format!("Expected an u24/i24 type; got `{rhs}`"),
        );
    }
    if fn_args::is_type_u24(&rhs_part) {
        rhs_res = fn_args::get_u24_value_str(&rhs_part)?;
    } else {
        rhs_res = fn_args::get_i24_value_str(&rhs_part)?;
    }

    outputs::mainfn_append(&format!(
        "   ; eval_logi_and__24 {} {} {}",
        retvar, lhs, rhs
    ));

    if !lhs_isvar && !rhs_isvar {
        if lhs_res != "#0" && rhs_res != "#0" {
            outputs::mainfn_append("   lda #1; always true");
        } else {
            outputs::mainfn_append("   lda #0; always false");
        }
        outputs::mainfn_append(&format!("   sta {retvar_res}"));
        outputs::mainfn_append("");
        return Ok(());
    }

    if lhs_res.starts_with("#") {
        let lhs_val = &lhs_res[1..].parse::<i64>().unwrap();
        let lhs_hexstr: String = format!("{:06X}", lhs_val);
        // b0 is the low byte
        let lhs_hex_b0 = &lhs_hexstr[4..6];
        // b1 is the med byte
        let lhs_hex_b1 = &lhs_hexstr[2..4];
        // b2 is the high byte
        let lhs_hex_b2 = &lhs_hexstr[0..2];

        outputs::mainfn_append(&format!("   lda #${lhs_hex_b0}"));
        outputs::mainfn_append("   sta r0");
        outputs::mainfn_append(&format!("   lda #${lhs_hex_b1}"));
        outputs::mainfn_append("   sta r0+1");
        outputs::mainfn_append(&format!("   lda #${lhs_hex_b2}"));
        outputs::mainfn_append("   sta r0+2");
    } else {
        outputs::mainfn_append(&format!("   lda {lhs_res}"));
        outputs::mainfn_append("   sta r0");
        outputs::mainfn_append(&format!("   lda {lhs_res}+1"));
        outputs::mainfn_append("   sta r0+1");
        outputs::mainfn_append(&format!("   lda {lhs_res}+2"));
        outputs::mainfn_append("   sta r0+2");
    }

    if rhs_res.starts_with("#") {
        let rhs_val = &rhs_res[1..].parse::<i64>().unwrap();
        let rhs_hexstr: String = format!("{:06X}", rhs_val);
        // b0 is the low byte
        let rhs_hex_b0 = &rhs_hexstr[4..6];
        // b1 is the med byte
        let rhs_hex_b1 = &rhs_hexstr[2..4];
        // b2 is the high byte
        let rhs_hex_b2 = &rhs_hexstr[0..2];

        outputs::mainfn_append(&format!("   lda #${rhs_hex_b0}"));
        outputs::mainfn_append("   sta r2");
        outputs::mainfn_append(&format!("   lda #${rhs_hex_b1}"));
        outputs::mainfn_append("   sta r2+1");
        outputs::mainfn_append(&format!("   lda #${rhs_hex_b2}"));
        outputs::mainfn_append("   sta r2+2");
    } else {
        outputs::mainfn_append(&format!("   lda {rhs_res}"));
        outputs::mainfn_append("   sta r2");
        outputs::mainfn_append(&format!("   lda {rhs_res}+1"));
        outputs::mainfn_append("   sta r2+1");
        outputs::mainfn_append(&format!("   lda {rhs_res}+2"));
        outputs::mainfn_append("   sta r2+2");
    }

    outputs::mainfn_append("   jsr _eval_logi_and__24");
    outputs::mainfn_append(&format!("   sta {retvar_res}"));
    outputs::mainfn_append("");

    return Ok(());
}

pub fn now(part: LinePart) -> Result<(), VError> {
    match &part.next[..] {
        "eval_logi_and__u8" | "eval_logi_and__i8" => {
            return as_types_8(part);
        }
        "eval_logi_and__u16" | "eval_logi_and__i16" => {
            return as_types_16(part);
        }
        "eval_logi_and__u24" | "eval_logi_and__i24" => {
            return as_types_24(part);
        }
        _ => {
            return errmsg(
                part.ln_no,
                &format!("Unhandled builtin function variant `{}`.", part.next),
            );
        }
    }
}
