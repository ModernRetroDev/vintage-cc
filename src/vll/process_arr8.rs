use crate::vll::fn_args;
use crate::vll::outputs;

use crate::vll::line_part::LinePart;

use crate::vll::errmsg::errmsg;
use crate::vll::errmsg::VError;

fn as_type_i8(part: LinePart) -> Result<(), VError> {
    let globname: String;
    let len_sz: usize;
    let arr8_decl = part.next.clone();
    let varname = part.get_next().next;
    let subsequent = part.get_next().get_next();
    let init_len: u8;
    let mut i8_bytes: Vec<u8> = Vec::new();

    globname = format!("arr8__{}__{}", outputs::get_active_block(), varname);

    // `arr8__i8,` <- clip off first 9 chars
    let len_str = &arr8_decl[9..];
    match len_str.parse::<usize>() {
        Ok(sz) => {
            len_sz = sz;
        }
        Err(_) => {
            return errmsg(
                part.ln_no,
                &format!("arr8__i8 provided invalid length `{}`.", len_str),
            );
        }
    }
    if len_sz > 0xFF {
        return errmsg(
            part.ln_no,
            &format!(
                "arr8__i8 with excessive length (i.e., > 0xFF); got `{}`.",
                len_str
            ),
        );
    }

    if subsequent.next != "=" {
        init_len = 0;
        for _ in 0..len_sz {
            i8_bytes.push(0);
        }
    } else {
        init_len = len_sz as u8;
        let values = subsequent.get_next().next;
        let values_split = values.split(',');
        for value_str in values_split {
            let value_part = LinePart {
                ln_no: part.ln_no,
                next: value_str.to_string(),
                rem: "".to_string(),
            };
            if !fn_args::is_type_i8(&value_part) {
                return errmsg(
                    part.ln_no,
                    &format!("Expected an i8 type; got `{}` instead.", value_str),
                );
            }
            match fn_args::get_i8_value_str(&value_part) {
                Some(val_str) => {
                    let i8_byte: u8;
                    if val_str.starts_with("#") {
                        i8_byte = val_str[1..].parse().unwrap();
                    } else {
                        return errmsg(
                            part.ln_no,
                            &format!(
                                "Initialization must be done using literals; got `{}`",
                                value_str
                            ),
                        );
                    }
                    i8_bytes.push(i8_byte);
                }
                None => {
                    return errmsg(
                        part.ln_no,
                        &format!("Failed to get i8 value of `{}`", value_str),
                    );
                }
            };
        }
        if i8_bytes.len() != len_sz {
            return errmsg(
                part.ln_no,
                &format!(
                    "arr8__i8 value length mismatch; expected `{}` values, got `{}`.",
                    len_sz,
                    i8_bytes.len()
                ),
            );
        }
    }

    outputs::set_arr8_index(&globname);
    outputs::arr8names_append(&globname);
    outputs::arr8types_append("u8");
    outputs::arr8values_append(i8_bytes);
    outputs::arr8len0_append(init_len);

    return Ok(());
}

fn as_type_i16(part: LinePart) -> Result<(), VError> {
    let globname: String;
    let len_sz: usize;
    let arr8_decl = part.next.clone();
    let varname = part.get_next().next;
    let subsequent = part.get_next().get_next();
    let init_len: u8;
    let mut i16_bytes: Vec<u8> = Vec::new();

    globname = format!("arr8__{}__{}", outputs::get_active_block(), varname);

    // `arr8__i16,` <- clip off first 10 chars
    let len_str = &arr8_decl[10..];
    match len_str.parse::<usize>() {
        Ok(sz) => {
            len_sz = sz;
        }
        Err(_) => {
            return errmsg(
                part.ln_no,
                &format!("arr8__i16 provided invalid length `{}`.", len_str),
            );
        }
    }
    if len_sz > 0xFF {
        return errmsg(
            part.ln_no,
            &format!(
                "arr8__i16 with excessive length (i.e., > 0xFF); got `{}`.",
                len_str
            ),
        );
    }

    if subsequent.next != "=" {
        init_len = 0;
        for _ in 0..len_sz {
            i16_bytes.push(0); // lo-byte
            i16_bytes.push(0); // hi-byte
        }
    } else {
        init_len = len_sz as u8;
        let values = subsequent.get_next().next;
        let values_split = values.split(',');
        for value_str in values_split {
            let value_part = LinePart {
                ln_no: part.ln_no,
                next: value_str.to_string(),
                rem: "".to_string(),
            };
            if !fn_args::is_type_i16(&value_part) {
                return errmsg(
                    part.ln_no,
                    &format!("Expected a i16 type; got `{}` instead.", value_str),
                );
            }
            match fn_args::get_i16_value_str(&value_part) {
                Some(val_str) => {
                    if val_str.starts_with("#") {
                        let u16_btye_lo: u8 = u8::from_str_radix(&val_str[1..3], 16).unwrap();
                        let u16_btye_hi: u8 = u8::from_str_radix(&val_str[3..], 16).unwrap();
                        i16_bytes.push(u16_btye_lo);
                        i16_bytes.push(u16_btye_hi);
                    } else {
                        return errmsg(
                            part.ln_no,
                            &format!(
                                "Initialization must be done using literals; got `{}`",
                                value_str
                            ),
                        );
                    }
                }
                None => {
                    return errmsg(
                        part.ln_no,
                        &format!("Failed to get i16 value of `{}`", value_str),
                    );
                }
            };
        }
    }

    outputs::set_arr8_index(&globname);
    outputs::arr8names_append(&globname);
    outputs::arr8types_append("u16");
    outputs::arr8values_append(i16_bytes);
    outputs::arr8len0_append(init_len);

    return Ok(());
}

fn as_type_i24(part: LinePart) -> Result<(), VError> {
    let globname: String;
    let len_sz: usize;
    let arr8_decl = part.next.clone();
    let varname = part.get_next().next;
    let subsequent = part.get_next().get_next();
    let init_len: u8;
    let mut i24_bytes: Vec<u8> = Vec::new();

    globname = format!("arr8__{}__{}", outputs::get_active_block(), varname);

    // `arr8__i24,` <- clip off first 10 chars
    let len_str = &arr8_decl[10..];
    match len_str.parse::<usize>() {
        Ok(sz) => {
            len_sz = sz;
        }
        Err(_) => {
            return errmsg(
                part.ln_no,
                &format!("arr8__i24 provided invalid length `{}`.", len_str),
            );
        }
    }
    if len_sz > 0xFF {
        return errmsg(
            part.ln_no,
            &format!(
                "arr8__i24 with excessive length (i.e., > 0xFF); got `{}`.",
                len_str
            ),
        );
    }

    if subsequent.next != "=" {
        init_len = 0;
        for _ in 0..len_sz {
            i24_bytes.push(0); // lo-byte
            i24_bytes.push(0); // mid-byte
            i24_bytes.push(0); // hi-byte
        }
    } else {
        init_len = len_sz as u8;
        let values = subsequent.get_next().next;
        let values_split = values.split(',');
        for value_str in values_split {
            let value_part = LinePart {
                ln_no: part.ln_no,
                next: value_str.to_string(),
                rem: "".to_string(),
            };
            if !fn_args::is_type_i24(&value_part) {
                return errmsg(
                    part.ln_no,
                    &format!("Expected an i24 type; got `{}` instead.", value_str),
                );
            }
            match fn_args::get_i24_value_str(&value_part) {
                Some(val_str) => {
                    if val_str.starts_with("#") {
                        let u24_btye_lo: u8 = u8::from_str_radix(&val_str[1..3], 16).unwrap();
                        let u24_btye_mid: u8 = u8::from_str_radix(&val_str[3..5], 16).unwrap();
                        let u24_btye_hi: u8 = u8::from_str_radix(&val_str[5..], 16).unwrap();
                        i24_bytes.push(u24_btye_lo);
                        i24_bytes.push(u24_btye_mid);
                        i24_bytes.push(u24_btye_hi);
                    } else {
                        return errmsg(
                            part.ln_no,
                            &format!(
                                "Initialization must be done using literals; got `{}`",
                                value_str
                            ),
                        );
                    }
                }
                None => {
                    return errmsg(
                        part.ln_no,
                        &format!("Failed to get i24 value of `{}`", value_str),
                    );
                }
            };
        }

        if i24_bytes.len() / 3 != len_sz {
            return errmsg(
                part.ln_no,
                &format!(
                    "arr8__i24 value length mismatch; expected `{}` values, got `{}`.",
                    len_sz,
                    i24_bytes.len()
                ),
            );
        }
    }

    outputs::set_arr8_index(&globname);
    outputs::arr8names_append(&globname);
    outputs::arr8types_append("u24");
    outputs::arr8values_append(i24_bytes);
    outputs::arr8len0_append(init_len);

    return Ok(());
}

fn as_type_u8(part: LinePart) -> Result<(), VError> {
    let globname: String;
    let len_sz: usize;
    let arr8_decl = part.next.clone();
    let varname = part.get_next().next;
    let subsequent = part.get_next().get_next();
    let init_len: u8;
    let mut u8_bytes: Vec<u8> = Vec::new();

    globname = format!("arr8__{}__{}", outputs::get_active_block(), varname);

    // `arr8__u8,` <- clip off first 9 chars
    let len_str = &arr8_decl[9..];
    match len_str.parse::<usize>() {
        Ok(sz) => {
            len_sz = sz;
        }
        Err(_) => {
            return errmsg(
                part.ln_no,
                &format!("arr8__u8 provided invalid length `{}`.", len_str),
            );
        }
    }
    if len_sz > 0xFF {
        return errmsg(
            part.ln_no,
            &format!(
                "arr8__u8 with excessive length (i.e., > 0xFF); got `{}`.",
                len_str
            ),
        );
    }

    if subsequent.next != "=" {
        init_len = 0;
        for _ in 0..len_sz {
            u8_bytes.push(0);
        }
    } else {
        init_len = len_sz as u8;
        let values = subsequent.get_next().next;
        let values_split = values.split(',');
        for value_str in values_split {
            let value_part = LinePart {
                ln_no: part.ln_no,
                next: value_str.to_string(),
                rem: "".to_string(),
            };
            if !fn_args::is_type_u8(&value_part) {
                return errmsg(
                    part.ln_no,
                    &format!("Expected a u8 type; got `{}` instead.", value_str),
                );
            }
            match fn_args::get_u8_value_str(&value_part) {
                Some(val_str) => {
                    let u8_byte: u8;
                    if val_str.starts_with("#") {
                        u8_byte = val_str[1..].parse().unwrap();
                    } else {
                        return errmsg(
                            part.ln_no,
                            &format!(
                                "Initialization must be done using literals; got `{}`",
                                value_str
                            ),
                        );
                    }
                    u8_bytes.push(u8_byte);
                }
                None => {
                    return errmsg(
                        part.ln_no,
                        &format!("Failed to get u8 value of `{}`", value_str),
                    );
                }
            };
        }
        if u8_bytes.len() != len_sz {
            return errmsg(
                part.ln_no,
                &format!(
                    "arr8__u8 value length mismatch; expected `{}` values, got `{}`.",
                    len_sz,
                    u8_bytes.len()
                ),
            );
        }
    }

    outputs::set_arr8_index(&globname);
    outputs::arr8names_append(&globname);
    outputs::arr8types_append("u8");
    outputs::arr8values_append(u8_bytes);
    outputs::arr8len0_append(init_len);

    return Ok(());
}

fn as_type_u16(part: LinePart) -> Result<(), VError> {
    let globname: String;
    let len_sz: usize;
    let arr8_decl = part.next.clone();
    let varname = part.get_next().next;
    let subsequent = part.get_next().get_next();
    let init_len: u8;
    let mut u16_bytes: Vec<u8> = Vec::new();

    globname = format!("arr8__{}__{}", outputs::get_active_block(), varname);

    // `arr8__u16,` <- clip off first 10 chars
    let len_str = &arr8_decl[10..];
    match len_str.parse::<usize>() {
        Ok(sz) => {
            len_sz = sz;
        }
        Err(_) => {
            return errmsg(
                part.ln_no,
                &format!("arr8__u16 provided invalid length `{}`.", len_str),
            );
        }
    }
    if len_sz > 0xFF {
        return errmsg(
            part.ln_no,
            &format!(
                "arr8__u16 with excessive length (i.e., > 0xFF); got `{}`.",
                len_str
            ),
        );
    }

    if subsequent.next != "=" {
        init_len = 0;
        for _ in 0..len_sz {
            u16_bytes.push(0); // lo-byte
            u16_bytes.push(0); // hi-byte
        }
    } else {
        init_len = len_sz as u8;
        let values = subsequent.get_next().next;
        let values_split = values.split(',');
        for value_str in values_split {
            let value_part = LinePart {
                ln_no: part.ln_no,
                next: value_str.to_string(),
                rem: "".to_string(),
            };
            if !fn_args::is_type_u16(&value_part) {
                return errmsg(
                    part.ln_no,
                    &format!("Expected a u16 type; got `{}` instead.", value_str),
                );
            }
            match fn_args::get_u16_value_str(&value_part) {
                Some(val_str) => {
                    if val_str.starts_with("#") {
                        let value: u16 = val_str[1..].parse().unwrap();
                        let u16_btye_lo: u8 = (value & 0x00FF).try_into().unwrap();
                        let u16_btye_hi: u8 = ((value & 0xFF00) >> 8).try_into().unwrap();
                        u16_bytes.push(u16_btye_lo);
                        u16_bytes.push(u16_btye_hi);
                    } else {
                        return errmsg(
                            part.ln_no,
                            &format!(
                                "Initialization must be done using literals; got `{}`",
                                value_str
                            ),
                        );
                    }
                }
                None => {
                    return errmsg(
                        part.ln_no,
                        &format!("Failed to get u16 value of `{}`", value_str),
                    );
                }
            };
        }
    }

    outputs::set_arr8_index(&globname);
    outputs::arr8names_append(&globname);
    outputs::arr8types_append("u16");
    outputs::arr8values_append(u16_bytes);
    outputs::arr8len0_append(init_len);

    return Ok(());
}

fn as_type_u24(part: LinePart) -> Result<(), VError> {
    let globname: String;
    let len_sz: usize;
    let arr8_decl = part.next.clone();
    let varname = part.get_next().next;
    let subsequent = part.get_next().get_next();
    let init_len: u8;
    let mut u24_bytes: Vec<u8> = Vec::new();

    globname = format!("arr8__{}__{}", outputs::get_active_block(), varname);

    // `arr8__u24,` <- clip off first 10 chars
    let len_str = &arr8_decl[10..];
    match len_str.parse::<usize>() {
        Ok(sz) => {
            len_sz = sz;
        }
        Err(_) => {
            return errmsg(
                part.ln_no,
                &format!("arr8__u24 provided invalid length `{}`.", len_str),
            );
        }
    }
    if len_sz > 0xFF {
        return errmsg(
            part.ln_no,
            &format!(
                "arr8__u24 with excessive length (i.e., > 0xFF); got `{}`.",
                len_str
            ),
        );
    }

    if subsequent.next != "=" {
        init_len = 0;
        for _ in 0..len_sz {
            u24_bytes.push(0); // lo-byte
            u24_bytes.push(0); // mid-byte
            u24_bytes.push(0); // hi-byte
        }
    } else {
        init_len = len_sz as u8;
        let values = subsequent.get_next().next;
        let values_split = values.split(',');
        for value_str in values_split {
            let value_part = LinePart {
                ln_no: part.ln_no,
                next: value_str.to_string(),
                rem: "".to_string(),
            };
            if !fn_args::is_type_u24(&value_part) {
                return errmsg(
                    part.ln_no,
                    &format!("Expected a u24 type; got `{}` instead.", value_str),
                );
            }
            match fn_args::get_u24_value_str(&value_part) {
                Some(val_str) => {
                    if val_str.starts_with("#") {
                        let value: u32 = val_str[1..].parse().unwrap();
                        let u24_btye_lo: u8 = (value & 0x0000FF).try_into().unwrap();
                        let u24_btye_mid: u8 = ((value & 0x00FF00) >> 8).try_into().unwrap();
                        let u24_btye_hi: u8 = ((value & 0xFF0000) >> 16).try_into().unwrap();
                        u24_bytes.push(u24_btye_lo);
                        u24_bytes.push(u24_btye_mid);
                        u24_bytes.push(u24_btye_hi);
                    } else {
                        return errmsg(
                            part.ln_no,
                            &format!(
                                "Initialization must be done using literals; got `{}`",
                                value_str
                            ),
                        );
                    }
                }
                None => {
                    return errmsg(
                        part.ln_no,
                        &format!("Failed to get u24 value of `{}`", value_str),
                    );
                }
            };
        }

        if u24_bytes.len() / 3 != len_sz {
            return errmsg(
                part.ln_no,
                &format!(
                    "arr8__u24 value length mismatch; expected `{}` values, got `{}`.",
                    len_sz,
                    u24_bytes.len()
                ),
            );
        }
    }

    outputs::set_arr8_index(&globname);
    outputs::arr8names_append(&globname);
    outputs::arr8types_append("u24");
    outputs::arr8values_append(u24_bytes);
    outputs::arr8len0_append(init_len);

    return Ok(());
}

pub fn now(part: LinePart) -> Result<(), VError> {
    let active_blk: String;
    let active_fn: String;

    active_blk = outputs::get_active_global_blk();
    active_fn = outputs::get_active_fn();

    if active_blk.len() != 0 {
    } else if active_fn.len() != 0 {
    } else {
        return errmsg(part.ln_no, "arr8 set outside of function/global.");
    }

    if part.next.starts_with("arr8__i8,") {
        return as_type_i8(part);
    } else if part.next.starts_with("arr8__i16,") {
        return as_type_i16(part);
    } else if part.next.starts_with("arr8__i24,") {
        return as_type_i24(part);
    } else if part.next.starts_with("arr8__u8,") {
        return as_type_u8(part);
    } else if part.next.starts_with("arr8__u16,") {
        return as_type_u16(part);
    } else if part.next.starts_with("arr8__u24,") {
        return as_type_u24(part);
    } else {
        return errmsg(
            part.ln_no,
            &format!("Unhandled array8 type: `{}`.", part.next),
        );
    }
}
