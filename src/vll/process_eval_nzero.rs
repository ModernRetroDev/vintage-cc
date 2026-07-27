use crate::vll::builtins;
use crate::vll::fn_args;
use crate::vll::get;
use crate::vll::outputs;

use crate::vll::line_part::LinePart;

fn as_type_i8(part: LinePart) -> bool {
    let retvar = part.get_next().next;
    let retvar_part = part.get_next();
    let lhs = retvar_part.get_next().next;
    let lhs_part = retvar_part.get_next();
    let lhs_isvar: bool;
    let lhs_res: String;
    let retvar_res: String;

    builtins::mark_as_used("eval_nzero__u8");

    if !retvar_part.is_varname() {
        println!(
            "ERROR: ln:{} Expected varname, got `{}`",
            part.ln_no, retvar
        );
        return true;
    }
    retvar_res = get::var_fullname(&retvar);

    lhs_isvar = lhs_part.is_varname();

    if !fn_args::is_type_i8(&lhs_part) {
        println!(
            "ERROR: ln:{} Expected an i8 type; got `{}`",
            part.ln_no, lhs
        );
        return true;
    }
    match fn_args::get_i8_value_str(&lhs_part) {
        Some(val_str) => {
            lhs_res = val_str;
        }
        None => {
            println!(
                "ERROR: ln:{} Failed to get i8 value of `{}`",
                part.ln_no, lhs_part.next
            );
            return true;
        }
    };

    outputs::mainfn_append(&format!("   ; eval_nzero__i8 {} {}", retvar, lhs));

    if !lhs_isvar {
        let lhs_val = lhs.parse::<i64>().unwrap();
        if lhs_val != 0 {
            outputs::mainfn_append("   lda #1; always true");
        } else {
            outputs::mainfn_append("   lda #0; always false");
        }
        outputs::mainfn_append(&format!("   sta {}", retvar_res));
        outputs::mainfn_append("");
        return false;
    }

    outputs::mainfn_append(&format!("   lda {}", lhs_res));
    outputs::mainfn_append(&format!("   jsr _eval_nzero__u8"));
    outputs::mainfn_append(&format!("   sta {}", retvar_res));
    outputs::mainfn_append("");

    return false;
}

fn as_type_i16(part: LinePart) -> bool {
    let retvar = part.get_next().next;
    let retvar_part = part.get_next();
    let lhs = retvar_part.get_next().next;
    let lhs_part = retvar_part.get_next();
    let lhs_isvar: bool;
    let lhs_res: String;
    let retvar_res: String;

    builtins::mark_as_used("eval_nzero__u16");

    if !retvar_part.is_varname() {
        println!(
            "ERROR: ln:{} Expected varname, got `{}`",
            part.ln_no, retvar
        );
        return true;
    }
    retvar_res = get::var_fullname(&retvar);

    lhs_isvar = lhs_part.is_varname();

    if !fn_args::is_type_i16(&lhs_part) {
        println!(
            "ERROR: ln:{} Expected an i16 type; got `{}`",
            part.ln_no, lhs
        );
        return true;
    }
    match fn_args::get_i16_value_str(&lhs_part) {
        Some(val_str) => {
            lhs_res = val_str;
        }
        None => {
            println!(
                "ERROR: ln:{} Failed to get i16 value of `{}`",
                part.ln_no, lhs_part.next
            );
            return true;
        }
    };

    outputs::mainfn_append(&format!("   ; eval_nzero__i16 {retvar} {lhs}"));

    if !lhs_isvar {
        let lhs_val = lhs.parse::<i64>().unwrap();
        if lhs_val != 0 {
            outputs::mainfn_append("   lda #1; always true");
        } else {
            outputs::mainfn_append("   lda #0; always false");
        }
        outputs::mainfn_append(&format!("   sta {retvar_res}"));
        outputs::mainfn_append("");
        return false;
    }
    // else: lhs is a variable
    outputs::mainfn_append(&format!("   lda {lhs_res}"));
    outputs::mainfn_append(&format!("   ldx {lhs_res}+1"));
    outputs::mainfn_append("   jsr _eval_nzero__u16");
    outputs::mainfn_append(&format!("   sta {retvar_res}"));
    outputs::mainfn_append("");

    return false;
}

fn as_type_i24(part: LinePart) -> bool {
    let retvar = part.get_next().next;
    let retvar_part = part.get_next();
    let lhs = retvar_part.get_next().next;
    let lhs_part = retvar_part.get_next();
    let lhs_isvar: bool;
    let lhs_res: String;
    let retvar_res: String;

    builtins::mark_as_used("eval_nzero__u24");

    if !retvar_part.is_varname() {
        println!(
            "ERROR: ln:{} Expected varname, got `{}`",
            part.ln_no, retvar
        );
        return true;
    }
    retvar_res = get::var_fullname(&retvar);

    lhs_isvar = lhs_part.is_varname();

    if !fn_args::is_type_i24(&lhs_part) {
        println!(
            "ERROR: ln:{} Expected an i24 type; got `{}`",
            part.ln_no, lhs
        );
        return true;
    }
    match fn_args::get_i24_value_str(&lhs_part) {
        Some(val_str) => {
            lhs_res = val_str;
        }
        None => {
            println!(
                "ERROR: ln:{} Failed to get i24 value of `{}`",
                part.ln_no, lhs_part.next
            );
            return true;
        }
    };

    outputs::mainfn_append(&format!("   ; eval_nzero__i24 {retvar} {lhs}"));

    if !lhs_isvar {
        let lhs_val = lhs.parse::<i64>().unwrap();
        if lhs_val != 0 {
            outputs::mainfn_append("   lda #1; always true");
        } else {
            outputs::mainfn_append("   lda #0; always false");
        }
        outputs::mainfn_append(&format!("   sta {}", retvar_res));
        outputs::mainfn_append("");
        return false;
    }
    // else: lhs is a variable
    outputs::mainfn_append(&format!("   lda {lhs_res}"));
    outputs::mainfn_append(&format!("   ldx {lhs_res}+1"));
    outputs::mainfn_append(&format!("   ldy {lhs_res}+2"));
    outputs::mainfn_append("   jsr _eval_nzero__u24");
    outputs::mainfn_append(&format!("   sta {retvar_res}"));
    outputs::mainfn_append("");

    return false;
}

fn as_type_u8(part: LinePart) -> bool {
    let retvar = part.get_next().next;
    let retvar_part = part.get_next();
    let lhs = retvar_part.get_next().next;
    let lhs_part = retvar_part.get_next();
    let lhs_isvar: bool;
    let lhs_res: String;
    let retvar_res: String;

    builtins::mark_as_used(&part.next);

    if !retvar_part.is_varname() {
        println!(
            "ERROR: ln:{} Expected varname, got `{}`",
            part.ln_no, retvar
        );
        return true;
    }
    retvar_res = get::var_fullname(&retvar);

    lhs_isvar = lhs_part.is_varname();

    if !fn_args::is_type_u8(&lhs_part) {
        println!("ERROR: ln:{} Expected a u8 type; got `{}`", part.ln_no, lhs);
        return true;
    }
    match fn_args::get_u8_value_str(&lhs_part) {
        Some(val_str) => {
            lhs_res = val_str;
        }
        None => {
            println!(
                "ERROR: ln:{} Failed to get u8 value of `{}`",
                part.ln_no, lhs_part.next
            );
            return true;
        }
    };

    outputs::mainfn_append(&format!("   ; eval_nzero__u8 {} {}", retvar, lhs));

    if !lhs_isvar {
        let lhs_val = lhs.parse::<i64>().unwrap();
        if lhs_val != 0 {
            outputs::mainfn_append("   lda #1; always true");
        } else {
            outputs::mainfn_append("   lda #0; always false");
        }
        outputs::mainfn_append(&format!("   sta {}", retvar_res));
        outputs::mainfn_append("");
        return false;
    }

    outputs::mainfn_append(&format!("   lda {}", lhs_res));
    outputs::mainfn_append(&format!("   jsr _eval_nzero__u8"));
    outputs::mainfn_append(&format!("   sta {}", retvar_res));
    outputs::mainfn_append("");

    return false;
}

fn as_type_u16(part: LinePart) -> bool {
    let retvar = part.get_next().next;
    let retvar_part = part.get_next();
    let lhs = retvar_part.get_next().next;
    let lhs_part = retvar_part.get_next();
    let lhs_isvar: bool;
    let lhs_res: String;
    let retvar_res: String;

    builtins::mark_as_used(&part.next);

    if !retvar_part.is_varname() {
        println!(
            "ERROR: ln:{} Expected varname, got `{}`",
            part.ln_no, retvar
        );
        return true;
    }
    retvar_res = get::var_fullname(&retvar);

    lhs_isvar = lhs_part.is_varname();

    if !fn_args::is_type_u16(&lhs_part) {
        println!(
            "ERROR: ln:{} Expected a u16 type; got `{}`",
            part.ln_no, lhs
        );
        return true;
    }
    match fn_args::get_u16_value_str(&lhs_part) {
        Some(val_str) => {
            lhs_res = val_str;
        }
        None => {
            println!(
                "ERROR: ln:{} Failed to get u16 value of `{}`",
                part.ln_no, lhs_part.next
            );
            return true;
        }
    };

    outputs::mainfn_append(&format!("   ; eval_nzero__u16 {retvar} {lhs}"));

    if !lhs_isvar {
        let lhs_val = lhs.parse::<i64>().unwrap();
        if lhs_val != 0 {
            outputs::mainfn_append("   lda #1; always true");
        } else {
            outputs::mainfn_append("   lda #0; always false");
        }
        outputs::mainfn_append(&format!("   sta {retvar_res}"));
        outputs::mainfn_append("");
        return false;
    }
    // else: lhs is a variable
    outputs::mainfn_append(&format!("   lda {lhs_res}"));
    outputs::mainfn_append(&format!("   ldx {lhs_res}+1"));
    outputs::mainfn_append("   jsr _eval_nzero__u16");
    outputs::mainfn_append(&format!("   sta {retvar_res}"));
    outputs::mainfn_append("");

    return false;
}

fn as_type_u24(part: LinePart) -> bool {
    let retvar = part.get_next().next;
    let retvar_part = part.get_next();
    let lhs = retvar_part.get_next().next;
    let lhs_part = retvar_part.get_next();
    let lhs_isvar: bool;
    let lhs_res: String;
    let retvar_res: String;

    builtins::mark_as_used(&part.next);

    if !retvar_part.is_varname() {
        println!(
            "ERROR: ln:{} Expected varname, got `{}`",
            part.ln_no, retvar
        );
        return true;
    }
    retvar_res = get::var_fullname(&retvar);

    lhs_isvar = lhs_part.is_varname();

    if !fn_args::is_type_u24(&lhs_part) {
        println!(
            "ERROR: ln:{} Expected a u24 type; got `{}`",
            part.ln_no, lhs
        );
        return true;
    }
    match fn_args::get_u24_value_str(&lhs_part) {
        Some(val_str) => {
            lhs_res = val_str;
        }
        None => {
            println!(
                "ERROR: ln:{} Failed to get u24 value of `{}`",
                part.ln_no, lhs_part.next
            );
            return true;
        }
    };

    outputs::mainfn_append(&format!("   ; eval_nzero__u24 {retvar} {lhs}"));

    if !lhs_isvar {
        let lhs_val = lhs.parse::<i64>().unwrap();
        if lhs_val != 0 {
            outputs::mainfn_append("   lda #1; always true");
        } else {
            outputs::mainfn_append("   lda #0; always false");
        }
        outputs::mainfn_append(&format!("   sta {}", retvar_res));
        outputs::mainfn_append("");
        return false;
    }
    // else: lhs is a variable
    outputs::mainfn_append(&format!("   lda {lhs_res}"));
    outputs::mainfn_append(&format!("   ldx {lhs_res}+1"));
    outputs::mainfn_append(&format!("   ldy {lhs_res}+2"));
    outputs::mainfn_append("   jsr _eval_nzero__u24");
    outputs::mainfn_append(&format!("   sta {retvar_res}"));
    outputs::mainfn_append("");

    return false;
}

pub fn now(part: LinePart) -> bool {
    match &part.next[..] {
        //--------------------------------------------------------------------//
        "eval_nzero__i8" => {
            return as_type_i8(part);
        }
        "eval_nzero__i16" => {
            return as_type_i16(part);
        }
        "eval_nzero__i24" => {
            return as_type_i24(part);
        }
        //--------------------------------------------------------------------//
        "eval_nzero__u8" => {
            return as_type_u8(part);
        }
        "eval_nzero__u16" => {
            return as_type_u16(part);
        }
        "eval_nzero__u24" => {
            return as_type_u24(part);
        }
        //--------------------------------------------------------------------//
        _ => {
            println!(
                "ERROR: ln:{} Unhandled builtin function variant `{}`.",
                part.ln_no, part.next
            );
            return true;
        }
    }
}
