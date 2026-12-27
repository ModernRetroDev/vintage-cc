use crate::vll::outputs;

static mut UNIQUE_EVAL_CTR: u32 = 0;
static mut UNIQUE_IFBLK_CTR: u32 = 0;
static mut UNIQUE_LOOPBLK_CTR: u32 = 0;
static mut UNIQUE_STR8_CTR: u32 = 0;
static mut UNIQUE_STR16_CTR: u32 = 0;

pub fn arr8_fullname(v: &str) -> String {
    if v.starts_with("..") {
        let glob_v = v[2..].to_string();
        let parts = glob_v.split(".");
        let mut ctr: u8 = 0;
        let mut gblk_name: String = "".to_string();
        let mut var_name: String = "".to_string();

        for part in parts.clone().into_iter() {
            if ctr == 0 {
                gblk_name = part.to_string();
            } else if ctr == 1 {
                var_name = part.to_string();
            }

            ctr += 1;
        }
        return format!("arr8____GLOB__{}__{}", gblk_name, var_name);
    }
    return format!(
        "arr8__{}__{}",
        outputs::get_active_fn(),
        v.trim_start_matches(".")
    );
}

pub fn arr16_fullname(v: &str) -> String {
    return format!(
        "arr16__{}__{}",
        outputs::get_active_fn(),
        v.trim_start_matches(".")
    );
}

pub fn str8_fullname(v: &str) -> String {
    return format!(
        "var__{}__{}",
        outputs::get_active_fn(),
        v.trim_start_matches(".")
    );
}

pub fn str16_fullname(v: &str) -> String {
    return format!(
        "var__{}__{}",
        outputs::get_active_fn(),
        v.trim_start_matches(".")
    );
}

pub fn errvar_fullname() -> String {
    let active_fn = outputs::get_active_fn();
    let varname: String = "_error".to_string();

    return format!("var__{}__{}", active_fn, varname);
}

pub fn terminate_fullname() -> String {
    let active_fn = outputs::get_active_fn();
    let varname: String = "_terminate".to_string();

    return format!("var__{}__{}", active_fn, varname);
}

pub fn var_fullname_opt(v: &str, dot_prefix: bool) -> String {
    if !dot_prefix {
        let gblk_name = outputs::get_active_global_blk();
        if gblk_name != "" {
            let vtype: String = match outputs::var_is_ptr(&gblk_name, &v) {
                true => "ptr".to_string(),
                false => "var".to_string(),
            };

            return format!("{}____GLOB__{}__{}", vtype, gblk_name, v);
        }
    }

    if v.starts_with("..") {
        let glob_v = v[2..].to_string();
        let parts = glob_v.split(".");
        let mut ctr: u8 = 0;
        let mut gblk_name: String = "".to_string();
        let mut var_name: String = "".to_string();

        for part in parts.clone().into_iter() {
            if ctr == 0 {
                gblk_name = part.to_string();
            } else if ctr == 1 {
                var_name = part.to_string();
            }

            ctr += 1;
        }
        let vtype: String = match outputs::var_is_ptr(&gblk_name, &var_name) {
            true => "ptr".to_string(),
            false => "var".to_string(),
        };

        return format!("{}____GLOB__{}__{}", vtype, gblk_name, var_name);
    } else {
        match v.matches(".").count() {
            1 => {
                let active_fn = outputs::get_active_fn();
                let varname: String = v.trim_start_matches(".").to_string();

                let vtype: String = match outputs::var_is_ptr(&active_fn, &varname) {
                    true => "ptr".to_string(),
                    false => "var".to_string(),
                };
                return format!("{}__{}__{}", vtype, active_fn, varname);
            }
            2 => {
                let mut fn_name: String = "".to_string();
                let mut var_name: String = "".to_string();
                let mut ctr: u8 = 0;
                let parts = v.split(".");

                for part in parts.clone().into_iter() {
                    if ctr == 1 {
                        fn_name = part.to_string();
                    } else if ctr == 2 {
                        var_name = part.to_string();
                    }

                    ctr += 1;
                }
                let vtype: String = match outputs::var_is_ptr(&fn_name, &var_name) {
                    true => "ptr".to_string(),
                    false => "var".to_string(),
                };

                return format!("{}__{}__{}", vtype, fn_name, var_name);
            }
            _ => {
                return "".to_string();
            }
        }
    }
}

pub fn var_fullname(v: &str) -> String {
    return var_fullname_opt(v, true);
}

pub fn unique_eval_label() -> String {
    let eval_no: u32;

    unsafe {
        eval_no = UNIQUE_EVAL_CTR;
        UNIQUE_EVAL_CTR += 1;
    }

    return format!("eval_0x{:04X}", eval_no);
}

pub fn unique_str8_varname() -> String {
    let str8_no: u32;

    unsafe {
        str8_no = UNIQUE_STR8_CTR;
        UNIQUE_STR8_CTR += 1;
    }

    return format!("str8_0x{:04X}", str8_no);
}

pub fn unique_str16_varname() -> String {
    let str16_no: u32;

    unsafe {
        str16_no = UNIQUE_STR16_CTR;
        UNIQUE_STR16_CTR += 1;
    }

    return format!("str16_0x{:04X}", str16_no);
}

pub fn unique_ifblk_name() -> String {
    let ifblk_no: u32;

    unsafe {
        ifblk_no = UNIQUE_IFBLK_CTR;
        UNIQUE_IFBLK_CTR += 1;
    }

    return format!("if_0x{:04X}", ifblk_no);
}

pub fn unique_loopblk_name() -> String {
    let loopblk_no: u32;

    unsafe {
        loopblk_no = UNIQUE_LOOPBLK_CTR;
        UNIQUE_LOOPBLK_CTR += 1;
    }

    return format!("loop_0x{:04X}", loopblk_no);
}
