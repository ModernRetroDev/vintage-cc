use crate::vll::get;
use crate::vll::outputs;

use crate::vll::line_part::LinePart;

fn as_type_i8(part: LinePart) -> bool {
    let thisvar = part.get_next().next;
    let thisvar_part = part.get_next();
    let thisvar_res: String;

    // read in the variable name
    if !thisvar_part.is_varname() {
        println!(
            "ERROR: ln:{} Expected varname, got `{}`",
            part.ln_no, thisvar
        );
        return true;
    }
    thisvar_res = get::var_fullname(&thisvar);

    let vtype = outputs::get_vartype(&thisvar_res).unwrap();
    if vtype != "i8" {
        println!(
            "WARNING: ln:{} Expected an i8 type; got `{}`, which is type `{}`",
            part.ln_no, thisvar, vtype
        )
    }

    outputs::mainfn_append(&format!("   ; increment__i8 {thisvar}"));
    outputs::mainfn_append(&format!("   lda {thisvar_res}"));
    outputs::mainfn_append("   clc ; clear carry");
    outputs::mainfn_append("   adc #1");
    outputs::mainfn_append(&format!("   sta {thisvar_res}"));
    outputs::mainfn_append("");

    return false;
}

fn as_type_i16(part: LinePart) -> bool {
    let thisvar = part.get_next().next;
    let thisvar_part = part.get_next();
    let thisvar_res: String;

    // read in the variable name
    if !thisvar_part.is_varname() {
        println!(
            "ERROR: ln:{} Expected varname, got `{}`",
            part.ln_no, thisvar
        );
        return true;
    }
    thisvar_res = get::var_fullname(&thisvar);

    let vtype = outputs::get_vartype(&thisvar_res).unwrap();
    if vtype != "i16" {
        println!(
            "WARNING: ln:{} Expected an i16 type; got `{}`, which is type `{}`",
            part.ln_no, thisvar, vtype
        )
    }

    outputs::mainfn_append(&format!("   ; increment__i16 {thisvar}"));
    outputs::mainfn_append(&format!("   lda {thisvar_res}"));
    outputs::mainfn_append("   clc ; clear carry");
    outputs::mainfn_append("   adc #1");
    outputs::mainfn_append(&format!("   sta {thisvar_res}"));
    //
    outputs::mainfn_append(&format!("   lda {thisvar_res}+1"));
    outputs::mainfn_append("   adc #0");
    outputs::mainfn_append(&format!("   sta {thisvar_res}+1"));
    outputs::mainfn_append("");

    return false;
}

fn as_type_i24(part: LinePart) -> bool {
    let thisvar = part.get_next().next;
    let thisvar_part = part.get_next();
    let thisvar_res: String;

    // read in the variable name
    if !thisvar_part.is_varname() {
        println!(
            "ERROR: ln:{} Expected varname, got `{}`",
            part.ln_no, thisvar
        );
        return true;
    }
    thisvar_res = get::var_fullname(&thisvar);

    let vtype = outputs::get_vartype(&thisvar_res).unwrap();
    if vtype != "i24" {
        println!(
            "WARNING: ln:{} Expected an i24 type; got `{}`, which is type `{}`",
            part.ln_no, thisvar, vtype
        )
    }

    outputs::mainfn_append(&format!("   ; increment__i24 {thisvar}"));
    outputs::mainfn_append(&format!("   lda {thisvar_res}"));
    outputs::mainfn_append("   clc ; clear carry");
    outputs::mainfn_append("   adc #1");
    outputs::mainfn_append(&format!("   sta {thisvar_res}"));
    //
    outputs::mainfn_append(&format!("   lda {thisvar_res}+1"));
    outputs::mainfn_append("   adc #0");
    outputs::mainfn_append(&format!("   sta {thisvar_res}+1"));
    //
    outputs::mainfn_append(&format!("   lda {thisvar_res}+2"));
    outputs::mainfn_append("   adc #0");
    outputs::mainfn_append(&format!("   sta {thisvar_res}+2"));
    outputs::mainfn_append("");

    return false;
}

fn as_type_ptr(part: LinePart) -> bool {
    let thisvar = part.get_next().next;
    let thisvar_part = part.get_next();
    let thisvar_res: String;

    // read in the variable name
    if !thisvar_part.is_varname() {
        println!(
            "ERROR: ln:{} Expected varname, got `{}`",
            part.ln_no, thisvar
        );
        return true;
    }
    thisvar_res = get::var_fullname(&thisvar);

    let vtype = outputs::get_vartype(&thisvar_res).unwrap();
    if !vtype.ends_with(":ptr") {
        println!(
            "WARNING: ln:{} Expected a ptr type; got `{}`, which is type `{}`",
            part.ln_no, thisvar, vtype
        )
    }

    outputs::mainfn_append(&format!("   ; increment__ptr {thisvar}"));
    outputs::mainfn_append(&format!("   lda {thisvar_res}"));
    outputs::mainfn_append("   clc ; clear carry");
    outputs::mainfn_append("   adc #1");
    outputs::mainfn_append(&format!("   sta {thisvar_res}"));
    //
    outputs::mainfn_append(&format!("   lda {thisvar_res}+1"));
    outputs::mainfn_append("   adc #0");
    outputs::mainfn_append(&format!("   sta {thisvar_res}+1"));
    outputs::mainfn_append("");

    return false;
}

fn as_type_u8(part: LinePart) -> bool {
    let thisvar = part.get_next().next;
    let thisvar_part = part.get_next();
    let thisvar_res: String;

    // read in the variable name
    if !thisvar_part.is_varname() {
        println!(
            "ERROR: ln:{} Expected varname, got `{}`",
            part.ln_no, thisvar
        );
        return true;
    }
    thisvar_res = get::var_fullname(&thisvar);

    let vtype = outputs::get_vartype(&thisvar_res).unwrap();
    if vtype != "u8" {
        println!(
            "WARNING: ln:{} Expected a u8 type; got `{}`, which is type `{}`",
            part.ln_no, thisvar, vtype
        )
    }

    outputs::mainfn_append(&format!("   ; increment__u8 {thisvar}"));
    outputs::mainfn_append(&format!("   lda {thisvar_res}"));
    outputs::mainfn_append("   clc ; clear carry");
    outputs::mainfn_append("   adc #1");
    outputs::mainfn_append(&format!("   sta {thisvar_res}"));
    outputs::mainfn_append("");

    return false;
}

fn as_type_u16(part: LinePart) -> bool {
    let thisvar = part.get_next().next;
    let thisvar_part = part.get_next();
    let thisvar_res: String;

    // read in the variable name
    if !thisvar_part.is_varname() {
        println!(
            "ERROR: ln:{} Expected varname, got `{}`",
            part.ln_no, thisvar
        );
        return true;
    }
    thisvar_res = get::var_fullname(&thisvar);

    let vtype = outputs::get_vartype(&thisvar_res).unwrap();
    if vtype != "u16" {
        println!(
            "WARNING: ln:{} Expected a u16 type; got `{}`, which is type `{}`",
            part.ln_no, thisvar, vtype
        )
    }

    outputs::mainfn_append(&format!("   ; increment__u16 {thisvar}"));
    outputs::mainfn_append(&format!("   lda {thisvar_res}"));
    outputs::mainfn_append("   clc ; clear carry");
    outputs::mainfn_append("   adc #1");
    outputs::mainfn_append(&format!("   sta {thisvar_res}"));
    //
    outputs::mainfn_append(&format!("   lda {thisvar_res}+1"));
    outputs::mainfn_append("   adc #0");
    outputs::mainfn_append(&format!("   sta {thisvar_res}+1"));
    outputs::mainfn_append("");

    return false;
}

fn as_type_u24(part: LinePart) -> bool {
    let thisvar = part.get_next().next;
    let thisvar_part = part.get_next();
    let thisvar_res: String;

    // read in the variable name
    if !thisvar_part.is_varname() {
        println!(
            "ERROR: ln:{} Expected varname, got `{}`",
            part.ln_no, thisvar
        );
        return true;
    }
    thisvar_res = get::var_fullname(&thisvar);

    let vtype = outputs::get_vartype(&thisvar_res).unwrap();
    if vtype != "u24" {
        println!(
            "WARNING: ln:{} Expected a u24 type; got `{}`, which is type `{}`",
            part.ln_no, thisvar, vtype
        )
    }

    outputs::mainfn_append(&format!("   ; increment__u24 {thisvar}"));
    outputs::mainfn_append(&format!("   lda {thisvar_res}"));
    outputs::mainfn_append("   clc ; clear carry");
    outputs::mainfn_append("   adc #1");
    outputs::mainfn_append(&format!("   sta {thisvar_res}"));
    //
    outputs::mainfn_append(&format!("   lda {thisvar_res}+1"));
    outputs::mainfn_append("   adc #0");
    outputs::mainfn_append(&format!("   sta {thisvar_res}+1"));
    //
    outputs::mainfn_append(&format!("   lda {thisvar_res}+2"));
    outputs::mainfn_append("   adc #0");
    outputs::mainfn_append(&format!("   sta {thisvar_res}+2"));
    outputs::mainfn_append("");

    return false;
}

pub fn now(part: LinePart) -> bool {
    match &part.next[..] {
        //--------------------------------------------------------------------//
        "increment__i8" => {
            return as_type_i8(part);
        }
        "increment__i16" => {
            return as_type_i16(part);
        }
        "increment__i24" => {
            return as_type_i24(part);
        }
        //--------------------------------------------------------------------//
        "increment__ptr" => {
            return as_type_ptr(part);
        }
        //--------------------------------------------------------------------//
        "increment__u8" => {
            return as_type_u8(part);
        }
        "increment__u16" => {
            return as_type_u16(part);
        }
        "increment__u24" => {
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
