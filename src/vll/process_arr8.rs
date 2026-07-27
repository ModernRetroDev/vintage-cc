use crate::vll::outputs;

use crate::vll::line_part::LinePart;

fn as_type_u8(part: LinePart) -> bool {
    let globname: String;
    let len_sz: usize;
    let arr8_decl = part.next.clone();
    let varname = part.get_next().next;
    let subsequent = part.get_next().get_next();
    let init_len: u8;
    let mut u8_bytes: Vec<u8> = Vec::new();

    globname = format!("arr8__{}__{}", outputs::get_active_fn(), varname);

    // `arr8__u8,` <- clip off first 9 chars
    let len_str = &arr8_decl[9..];
    match len_str.parse::<usize>() {
        Ok(sz) => {
            len_sz = sz;
        }
        Err(_) => {
            println!(
                "ERROR: ln:{} arr8__u8 provided invalid length `{}`.",
                part.ln_no, len_str
            );
            return true;
        }
    }
    if len_sz > 0xFF {
        println!(
            "ERROR: ln:{} arr8__u8 with excessive length (i.e., > 0xFF); got `{}`.",
            part.ln_no, len_str
        );
        return true;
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
            match value_str.parse::<u8>() {
                Ok(value) => {
                    u8_bytes.push(value);
                }
                Err(_) => {
                    println!(
                        "ERROR: ln:{} arr8__u8 invalid value provided `{}`.",
                        part.ln_no, value_str
                    );
                    return true;
                }
            }
        }
        if u8_bytes.len() != len_sz {
            println!(
                "ERROR/TODO: ln:{} arr8__u8 value length mismatch; expected `{}` values, got `{}`.",
                part.ln_no,
                len_sz,
                u8_bytes.len()
            );
            return true;
        }
    }

    outputs::set_arr8_index(&globname);
    outputs::arr8names_append(&globname);
    outputs::arr8types_append("u8");
    outputs::arr8values_append(u8_bytes);
    outputs::arr8len0_append(init_len);

    return false;
}

fn as_type_u16(part: LinePart) -> bool {
    let globname: String;
    let len_sz: usize;
    let arr8_decl = part.next.clone();
    let varname = part.get_next().next;
    let subsequent = part.get_next().get_next();
    let init_len: u8;
    let mut u16_bytes: Vec<u8> = Vec::new();

    globname = format!("arr8__{}__{}", outputs::get_active_fn(), varname);

    // `arr8__u16,` <- clip off first 10 chars
    let len_str = &arr8_decl[10..];
    match len_str.parse::<usize>() {
        Ok(sz) => {
            len_sz = sz;
        }
        Err(_) => {
            println!(
                "ERROR: ln:{} arr8__u16 provided invalid length `{}`.",
                part.ln_no, len_str
            );
            return true;
        }
    }
    if len_sz > 0xFF {
        println!(
            "ERROR: ln:{} arr8__u16 with excessive length (i.e., > 0xFF); got `{}`.",
            part.ln_no, len_str
        );
        return true;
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
            match value_str.parse::<u16>() {
                Ok(value) => {
                    let u16_btye_lo: u8 = (value & 0x00FF).try_into().unwrap();
                    let u16_btye_hi: u8 = ((value & 0xFF00) >> 8).try_into().unwrap();
                    u16_bytes.push(u16_btye_lo);
                    u16_bytes.push(u16_btye_hi);
                }
                Err(_) => {
                    println!(
                        "ERROR: ln:{} arr8__u16 invalid value provided `{}`.",
                        part.ln_no, value_str
                    );
                    return true;
                }
            }
        }
        if u16_bytes.len() >> 1 != len_sz {
            println!(
                "ERROR/TODO: ln:{} arr8__u16 value length mismatch; expected `{}` values, got `{}`.",
                part.ln_no, len_sz, u16_bytes.len());
            return true;
        }
    }

    outputs::set_arr8_index(&globname);
    outputs::arr8names_append(&globname);
    outputs::arr8types_append("u16");
    outputs::arr8values_append(u16_bytes);
    outputs::arr8len0_append(init_len);

    return false;
}

fn as_type_u24(part: LinePart) -> bool {
    let globname: String;
    let len_sz: usize;
    let arr8_decl = part.next.clone();
    let varname = part.get_next().next;
    let subsequent = part.get_next().get_next();
    let init_len: u8;
    let mut u24_bytes: Vec<u8> = Vec::new();

    globname = format!("arr8__{}__{}", outputs::get_active_fn(), varname);

    // `arr8__u24,` <- clip off first 10 chars
    let len_str = &arr8_decl[10..];
    match len_str.parse::<usize>() {
        Ok(sz) => {
            len_sz = sz;
        }
        Err(_) => {
            println!(
                "ERROR: ln:{} arr8__u24 provided invalid length `{}`.",
                part.ln_no, len_str
            );
            return true;
        }
    }
    if len_sz > 0xFF {
        println!(
            "ERROR: ln:{} arr8__u24 with excessive length (i.e., > 0xFF); got `{}`.",
            part.ln_no, len_str
        );
        return true;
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
            match value_str.parse::<u32>() {
                Ok(value) => {
                    if value > 0xFFFFFF {
                        println!(
                            "ERROR: ln:{} arr8__u24 invalid value provided `{}`.",
                            part.ln_no, value_str
                        );
                        return true;
                    }

                    let u24_btye_lo: u8 = (value & 0x0000FF).try_into().unwrap();
                    let u24_btye_mid: u8 = ((value & 0x00FF00) >> 8).try_into().unwrap();
                    let u24_btye_hi: u8 = ((value & 0xFF0000) >> 16).try_into().unwrap();
                    u24_bytes.push(u24_btye_lo);
                    u24_bytes.push(u24_btye_mid);
                    u24_bytes.push(u24_btye_hi);
                }
                Err(_) => {
                    println!(
                        "ERROR: ln:{} arr8__u24 invalid value provided `{}`.",
                        part.ln_no, value_str
                    );
                    return true;
                }
            }
        }
        if u24_bytes.len() / 3 != len_sz {
            println!(
                "ERROR/TODO: ln:{} arr8__u24 value length mismatch; expected `{}` values, got `{}`.",
                part.ln_no, len_sz, u24_bytes.len());
            return true;
        }
    }

    outputs::set_arr8_index(&globname);
    outputs::arr8names_append(&globname);
    outputs::arr8types_append("u24");
    outputs::arr8values_append(u24_bytes);
    outputs::arr8len0_append(init_len);

    return false;
}

pub fn now(part: LinePart) -> bool {
    let active_fn: String;

    active_fn = outputs::get_active_fn();
    if active_fn.len() == 0 {
        println!("ERROR: ln:{} arr8 set outside of function.", part.ln_no);
        return true;
    }

    if part.next.starts_with("arr8__u8,") {
        return as_type_u8(part);
    } else if part.next.starts_with("arr8__u16,") {
        return as_type_u16(part);
    } else if part.next.starts_with("arr8__u24,") {
        return as_type_u24(part);
    } else {
        println!(
            "ERROR: ln:{} Unhandled array8 type: `{}`.",
            part.ln_no, part.next
        );
        return true;
    }
}
