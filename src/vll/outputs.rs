#![allow(static_mut_refs)]

use std::collections::HashMap;
use std::fs::File;
use std::io::Write;
use std::sync::{LazyLock, Mutex};

use crate::vll::builtins;
use crate::vll::get;

use crate::vll::errmsg::{errmsg_nofile, VError};

struct GlobalBlock {
    blk_name: String,
    _module_name: Option<String>,
    //
    arr8_indices: LazyLock<Mutex<HashMap<String, usize>>>,
    arr16_indices: LazyLock<Mutex<HashMap<String, usize>>>,
    str8_indices: LazyLock<Mutex<HashMap<String, usize>>>,
    str16_indices: LazyLock<Mutex<HashMap<String, usize>>>,
    slice16_indices: LazyLock<Mutex<HashMap<String, usize>>>,
    var_indices: LazyLock<Mutex<HashMap<String, usize>>>,
    //
    arr8_names: Vec<String>,
    arr8_types: Vec<String>,
    arr8_values: Vec<Vec<u8>>,
    arr8_len0: Vec<u8>,
    //
    arr16_names: Vec<String>,
    arr16_types: Vec<String>,
    arr16_values: Vec<Vec<u8>>,
    arr16_len0: Vec<u16>,
    //
    str8_names: Vec<String>,
    str8_values: Vec<Vec<u8>>,
    str8_len0: Vec<u8>,
    //
    str16_names: Vec<String>,
    str16_values: Vec<Vec<u8>>,
    str16_len0: Vec<u16>,
    //
    slice16_names: Vec<String>,
    slice16_types: Vec<String>,
    //
    var_names: Vec<String>,
    var_types: Vec<String>,
    var_values: Vec<Vec<u8>>,
    //
    lines_vardefs: Vec<String>,
    _lines_ptr_init: Vec<String>,
    lines_main: Vec<String>,
}

fn new_global_block(blk_name: &str) -> GlobalBlock {
    return GlobalBlock {
        blk_name: blk_name.to_string(),
        _module_name: None,
        //
        arr8_indices: LazyLock::new(|| Mutex::new(HashMap::new())),
        arr16_indices: LazyLock::new(|| Mutex::new(HashMap::new())),
        str8_indices: LazyLock::new(|| Mutex::new(HashMap::new())),
        str16_indices: LazyLock::new(|| Mutex::new(HashMap::new())),
        slice16_indices: LazyLock::new(|| Mutex::new(HashMap::new())),
        var_indices: LazyLock::new(|| Mutex::new(HashMap::new())),
        //
        arr8_names: Vec::new(),
        arr8_types: Vec::new(),
        arr8_values: Vec::new(),
        arr8_len0: Vec::new(),
        //
        arr16_names: Vec::new(),
        arr16_types: Vec::new(),
        arr16_values: Vec::new(),
        arr16_len0: Vec::new(),
        //
        str8_names: Vec::new(),
        str8_values: Vec::new(),
        str8_len0: Vec::new(),
        //
        str16_names: Vec::new(),
        str16_values: Vec::new(),
        str16_len0: Vec::new(),
        //
        slice16_names: Vec::new(),
        slice16_types: Vec::new(),
        //
        var_names: Vec::new(),
        var_types: Vec::new(),
        var_values: Vec::new(),
        //
        lines_vardefs: Vec::new(),
        _lines_ptr_init: Vec::new(),
        lines_main: Vec::new(),
    };
}

impl GlobalBlock {
    pub fn set_arr8_index(&mut self, arr8name: &str) {
        let len = self.arr8_names.len();
        self.arr8_indices
            .lock()
            .unwrap()
            .insert(arr8name.to_string(), len);
    }

    pub fn get_arr8type(&self, arr8name: &str) -> Option<String> {
        let mut ind: usize = 0;
        for globvar in self.arr8_names.clone() {
            if arr8name == &globvar {
                return Some(self.arr8_types[ind].to_string());
            }
            ind += 1
        }
        ind = 0;
        for globvar in self.var_names.clone() {
            if arr8name == &globvar {
                if self.var_types[ind] == "str8" {
                    return Some("char".to_string());
                }
            }
            ind += 1
        }
        return None;
    }

    pub fn set_arr16_index(&mut self, arr16name: &str) {
        let len = self.arr16_names.len();
        self.arr16_indices
            .lock()
            .unwrap()
            .insert(arr16name.to_string(), len);
    }

    pub fn get_arr16type(&self, arr16name: &str) -> Option<String> {
        let mut ind: usize = 0;
        for globvar in self.arr16_names.clone() {
            if arr16name == &globvar {
                return Some(self.arr16_types[ind].to_string());
            }
            ind += 1
        }
        ind = 0;
        for globvar in self.var_names.clone() {
            if arr16name == &globvar {
                if self.var_types[ind] == "str16" {
                    return Some("char".to_string());
                }
            }
            ind += 1
        }
        return None;
    }

    pub fn set_str8_index(&mut self, str8name: &str) {
        let len = self.str8_names.len();
        self.str8_indices
            .lock()
            .unwrap()
            .insert(str8name.to_string(), len);
    }

    pub fn set_str16_index(&mut self, str16name: &str) {
        let len = self.str16_names.len();
        self.str16_indices
            .lock()
            .unwrap()
            .insert(str16name.to_string(), len);
    }

    pub fn set_slice16_index(&mut self, slice_name: &str) {
        let len = self.slice16_names.len();
        self.slice16_indices
            .lock()
            .unwrap()
            .insert(slice_name.to_string(), len);
    }

    pub fn set_var_index(&mut self, varname: &str) {
        let len = self.var_names.len();
        self.var_indices
            .lock()
            .unwrap()
            .insert(varname.to_string(), len);
    }

    pub fn get_vartype(&self, varname: &str) -> Option<String> {
        let mut ind: usize = 0;

        for globvar in self.var_names.clone() {
            if varname == &globvar {
                return Some(self.var_types[ind].to_string());
            }
            ind += 1
        }

        return None;
    }

    pub fn get_basetype_any(&self, unres_vname: &str) -> Option<String> {
        let mut vname: String;

        vname = get::var_fullname(unres_vname);
        for (ind, globvar) in self.slice16_names.iter().enumerate() {
            if vname == &globvar[..] {
                return Some(self.slice16_types[ind].clone());
            }
        }

        vname = get::arr8_fullname(unres_vname);
        match self.get_arr8type(&vname) {
            Some(atype) => return Some(atype),
            None => {}
        }

        vname = get::arr16_fullname(unres_vname);
        match self.get_arr16type(&vname) {
            Some(atype) => return Some(atype),
            None => {}
        }

        vname = get::str8_fullname(unres_vname);
        for globvar in self.str8_names.clone() {
            if vname == globvar {
                return Some("char".to_string());
            }
        }

        vname = get::str16_fullname(unres_vname);
        for globvar in self.str16_names.clone() {
            if vname == globvar {
                return Some("char".to_string());
            }
        }

        return None;
    }

    pub fn get_vartype_any(&self, unres_vname: &str) -> Option<String> {
        let mut vname: String;

        vname = get::var_fullname(unres_vname);
        match self.get_vartype(&vname) {
            Some(vtype) => {
                return Some(vtype);
            }
            None => {}
        }
        for globvar in self.slice16_names.clone() {
            if vname == globvar {
                return Some("slice16".to_string());
            }
        }

        vname = get::arr8_fullname(unres_vname);
        match self.get_arr8type(&vname) {
            Some(_) => {
                return Some("arr8".to_string());
            }
            None => {}
        }

        vname = get::arr16_fullname(unres_vname);
        match self.get_arr16type(&vname) {
            Some(_) => {
                return Some("arr16".to_string());
            }
            None => {}
        }

        vname = get::str8_fullname(unres_vname);
        for globvar in self.str8_names.clone() {
            if vname == globvar {
                return Some("str8".to_string());
            }
        }

        vname = get::str16_fullname(unres_vname);
        for globvar in self.str16_names.clone() {
            if vname == globvar {
                return Some("str16".to_string());
            }
        }

        return None;
    }

    pub fn get_fullname_any(&self, unres_vname: &str) -> Option<String> {
        let mut vname: String;

        vname = get::var_fullname(unres_vname);
        match self.get_vartype(&vname) {
            Some(_) => return Some(vname),
            None => {}
        }
        for globvar in self.slice16_names.clone() {
            if vname == globvar {
                return Some(vname);
            }
        }

        vname = get::arr8_fullname(unres_vname);
        match self.get_arr8type(&vname) {
            Some(_) => return Some(vname),
            None => {}
        }

        vname = get::arr16_fullname(unres_vname);
        match self.get_arr16type(&vname) {
            Some(_) => return Some(vname),
            None => {}
        }

        vname = get::str8_fullname(unres_vname);
        for globvar in self.str8_names.clone() {
            if vname == globvar {
                return Some(vname);
            }
        }

        vname = get::str16_fullname(unres_vname);
        for globvar in self.str16_names.clone() {
            if vname == globvar {
                return Some(vname);
            }
        }

        return None;
    }

    pub fn var_is_ptr(&self, varname: &str) -> bool {
        let mut ind: usize = 0;
        for globvar in self.var_names.clone() {
            if varname == &globvar {
                if self.var_types[ind].ends_with(":ptr") {
                    return true;
                }
                return false;
            }
            ind += 1
        }
        return false;
    }

    pub fn arr8types_append(&mut self, arr8type: &str) {
        self.arr8_types.push(arr8type.to_string());
    }

    pub fn arr8names_append(&mut self, arr8type: &str) {
        self.arr8_names.push(arr8type.to_string());
    }

    pub fn arr8values_append(&mut self, value: Vec<u8>) {
        self.arr8_values.push(value);
    }

    pub fn arr8len0_append(&mut self, value: u8) {
        self.arr8_len0.push(value);
    }

    pub fn arr16types_append(&mut self, arr16type: &str) {
        self.arr16_types.push(arr16type.to_string());
    }

    pub fn arr16names_append(&mut self, arr16type: &str) {
        self.arr16_names.push(arr16type.to_string());
    }

    pub fn arr16values_append(&mut self, value: Vec<u8>) {
        self.arr16_values.push(value);
    }

    pub fn arr16len0_append(&mut self, value: u16) {
        self.arr16_len0.push(value);
    }

    pub fn str8names_append(&mut self, str8type: &str) {
        self.str8_names.push(str8type.to_string());
    }

    pub fn str8values_append(&mut self, value: Vec<u8>) {
        self.str8_values.push(value);
    }

    pub fn str8len0_append(&mut self, value: u8) {
        self.str8_len0.push(value);
    }

    pub fn str16names_append(&mut self, str16type: &str) {
        self.str16_names.push(str16type.to_string());
    }

    pub fn str16values_append(&mut self, value: Vec<u8>) {
        self.str16_values.push(value);
    }

    pub fn str16len0_append(&mut self, value: u16) {
        self.str16_len0.push(value);
    }

    pub fn slice16names_append(&mut self, slice_name: &str) {
        self.slice16_names.push(slice_name.to_string());
    }

    pub fn slice16types_append(&mut self, slice_type: &str) {
        self.slice16_types.push(slice_type.to_string());
    }

    pub fn vartypes_append(&mut self, vartype: &str) {
        self.var_types.push(vartype.to_string());
    }

    pub fn varnames_append(&mut self, varname: &str) {
        self.var_names.push(varname.to_string());
    }

    pub fn varvalues_append(&mut self, value: Vec<u8>) {
        self.var_values.push(value);
    }

    pub fn lines_main_append(&mut self, ln: &str) {
        self.lines_main.push(ln.to_string());
    }

    pub fn process_vardefs(&mut self) -> bool {
        let mut arr8ind: usize = 0;
        let mut arr16ind: usize = 0;
        let mut slice16ind: usize = 0;
        let mut str8ind: usize = 0;
        let mut str16ind: usize = 0;
        let mut varind: usize = 0;

        for varname in self.var_names.iter() {
            let vartype = self.var_types[varind].to_string();
            let varvals = &self.var_values[varind];
            let varlen = varvals.len();

            if vartype == "str8".to_string() {
                //------------------------------------------------------------//
                // These are used for string literals.                        //
                //------------------------------------------------------------//
                self.lines_vardefs
                    .push(format!("{}: ; type: {}", varname, vartype));
                self.lines_vardefs.push(format!(
                    "   .byte <({}+2), >({}+2) ; ptr_addr (u16)",
                    varname, varname
                ));
                self.lines_vardefs
                    .push(format!("   .byte $01 ; str_type (u8)"));
                self.lines_vardefs
                    .push(format!("   .byte ${:02X}, $00 ; length (u16)", varlen));
                self.lines_vardefs
                    .push(format!("   .byte ${:02X}, $00 ; alloc (u16)", varlen));
                self.lines_vardefs
                    .push(format!("   .byte ${:02X} ; element size (u8)", 1));
                self.lines_vardefs.push(format!(
                    "   .byte <({}+10), >({}+10) ; ptr_to_data (u16)",
                    varname, varname
                ));
                self.lines_vardefs.push("   ; data start".to_string());
                //------------------------------------------------------------//
                // Write out contents of the string ten bytes at a time.      //
                //------------------------------------------------------------//
                let mut bytectr: u8 = 0;
                let mut dataln: String = format!("   .byte ");
                for value in varvals {
                    if bytectr > 9 {
                        dataln = (dataln.trim_end_matches(",")).to_string();
                        self.lines_vardefs.push(dataln);

                        dataln = format!("   .byte ");
                        bytectr = 0;
                    }
                    dataln = format!("{}${:02X},", dataln, value);
                    bytectr += 1
                }
                if dataln != "   .byte ".to_string() {
                    dataln = (dataln.trim_end_matches(",")).to_string();
                    self.lines_vardefs.push(dataln);
                }

                self.lines_vardefs
                    .push(format!("   .byte ${:02X} ; null terminator (u8)", 0));
                self.lines_vardefs.push("".to_string());
            } else if vartype == "str16".to_string() {
                //------------------------------------------------------------//
                // These are used for string literals.                        //
                //------------------------------------------------------------//
                self.lines_vardefs
                    .push(format!("{}: ; type: {}", varname, vartype));
                self.lines_vardefs.push(format!(
                    "   .byte <({}+2), >({}+2) ; ptr_addr (u16)",
                    varname, varname
                ));
                self.lines_vardefs
                    .push(format!("   .byte $02 ; str_type (u16)"));
                self.lines_vardefs.push(format!(
                    "   .byte <${:04X}, >${:04X} ; length (u16)",
                    varlen, varlen
                ));
                self.lines_vardefs.push(format!(
                    "   .byte <${:04X}, >${:04X} ; alloc (u16)",
                    varlen, varlen
                ));
                self.lines_vardefs
                    .push(format!("   .byte ${:02X} ; element size (u8)", 1));
                self.lines_vardefs.push(format!(
                    "   .byte <({}+10), >({}+10) ; ptr_to_data (u16)",
                    varname, varname
                ));
                self.lines_vardefs.push("   ; data start".to_string());
                //------------------------------------------------------------//
                // Write out contents of the string ten bytes at a time.      //
                //------------------------------------------------------------//
                let mut bytectr: u8 = 0;
                let mut dataln: String = format!("   .byte ");
                for value in varvals {
                    if bytectr > 9 {
                        dataln = (dataln.trim_end_matches(",")).to_string();
                        self.lines_vardefs.push(dataln);

                        dataln = format!("   .byte ");
                        bytectr = 0;
                    }
                    dataln = format!("{}${:02X},", dataln, value);
                    bytectr += 1
                }
                if dataln != "   .byte ".to_string() {
                    dataln = (dataln.trim_end_matches(",")).to_string();
                    self.lines_vardefs.push(dataln);
                }

                self.lines_vardefs
                    .push(format!("   .byte ${:02X} ; null terminator (u8)", 0));
                self.lines_vardefs.push("".to_string());
            } else if vartype == "ptr".to_string() {
                self.lines_vardefs
                    .push(format!("{}: ; type: {}", varname, vartype));
                self.lines_vardefs
                    .push(format!("   .byte ${:02X}, ${:02X}", varvals[0], varvals[1]));
                self.lines_vardefs.push("".to_string());
            } else if vartype == "bool".to_string() {
                self.lines_vardefs
                    .push(format!("{}: ; type: {}", varname, vartype));
                self.lines_vardefs
                    .push(format!("   .byte ${:02X}", varvals[0]));
                self.lines_vardefs.push("".to_string());
            } else if vartype == "char".to_string() {
                self.lines_vardefs
                    .push(format!("{}: ; type: {}", varname, vartype));
                self.lines_vardefs
                    .push(format!("   .byte ${:02X}", varvals[0]));
                self.lines_vardefs.push("".to_string());
            } else if vartype == "i8".to_string() {
                self.lines_vardefs
                    .push(format!("{}: ; type: {}", varname, vartype));
                self.lines_vardefs
                    .push(format!("   .byte ${:02X}", varvals[0]));
                self.lines_vardefs.push("".to_string());
            } else if vartype == "i16".to_string() {
                self.lines_vardefs
                    .push(format!("{}: ; type: {}", varname, vartype));
                self.lines_vardefs
                    .push(format!("   .byte ${:02X}, ${:02X}", varvals[0], varvals[1]));
                self.lines_vardefs.push("".to_string());
            } else if vartype == "i24".to_string() {
                self.lines_vardefs
                    .push(format!("{}: ; type: {}", varname, vartype));
                self.lines_vardefs.push(format!(
                    "   .byte ${:02X}, ${:02X}, ${:02X}",
                    varvals[0], varvals[1], varvals[2]
                ));
                self.lines_vardefs.push("".to_string());
            } else if vartype == "u8".to_string() {
                self.lines_vardefs
                    .push(format!("{}: ; type: {}", varname, vartype));
                self.lines_vardefs
                    .push(format!("   .byte ${:02X}", varvals[0]));
                self.lines_vardefs.push("".to_string());
            } else if vartype == "u16".to_string() {
                self.lines_vardefs
                    .push(format!("{}: ; type: {}", varname, vartype));
                self.lines_vardefs
                    .push(format!("   .byte ${:02X}, ${:02X}", varvals[0], varvals[1]));
                self.lines_vardefs.push("".to_string());
            } else if vartype == "u24".to_string() {
                self.lines_vardefs
                    .push(format!("{}: ; type: {}", varname, vartype));
                self.lines_vardefs.push(format!(
                    "   .byte ${:02X}, ${:02X}, ${:02X}",
                    varvals[0], varvals[1], varvals[2]
                ));
                self.lines_vardefs.push("".to_string());
            } else if vartype == "file".to_string() {
                self.lines_vardefs
                    .push(format!("{}: ; type: {}", varname, vartype));
                self.lines_vardefs.push(format!(
                    "   .byte <({}+2), >({}+2) ; ptr_addr (u16)",
                    varname, varname
                ));
                self.lines_vardefs.push(format!("   .byte $00 ; mode (u8)"));
                match &get_platform()[..] {
                    "f256k" => {
                        self.lines_vardefs
                            .push(format!("   .byte $08 ; drive (u8)"));
                        self.lines_vardefs
                            .push(format!("   .byte $00 ; stream (u8)"));
                        self.lines_vardefs
                            .push(format!("   .byte $00 ; status (u8)"));
                    }
                    _ => {
                        self.lines_vardefs
                            .push(format!("   .byte $08 ; device (u8)"));
                        self.lines_vardefs
                            .push(format!("   .byte $00 ; channel (u8)"));
                        self.lines_vardefs
                            .push(format!("   .byte $00 ; status (u8)"));
                    }
                }
                self.lines_vardefs
                    .push(format!("   .byte $00, $00 ; fname (u16)"));
                self.lines_vardefs
                    .push(format!("   .byte $00 ; is_open (bool)"));
                self.lines_vardefs.push("".to_string());
            } else if vartype.ends_with(":ptr") {
                self.lines_vardefs
                    .push(format!("{}: ; type: {}", varname, vartype));
                self.lines_vardefs.push(format!("   .byte $00, $00"));
                self.lines_vardefs.push("".to_string());
            } else {
                errmsg_nofile(&format!("Unhandled vardef output type `{vartype}`."));
                return true;
            }

            varind += 1;
        }

        for arr8name in self.arr8_names.iter() {
            let arr8type = self.arr8_types[arr8ind].to_string();
            let arr8vals = &self.arr8_values[arr8ind];
            let arr8len = self.arr8_len0[arr8ind];

            match &arr8type[..] {
                "bool" | "u8" => {
                    self.lines_vardefs
                        .push(format!("{}: ; type: arr8__{}", arr8name, arr8type));
                    self.lines_vardefs.push(format!(
                        "   .byte <({}+2), >({}+2) ; ptr_addr (u16)",
                        arr8name, arr8name
                    ));
                    self.lines_vardefs
                        .push(format!("   .byte $01 ; array_type (u8)"));
                    self.lines_vardefs
                        .push(format!("   .byte ${:02X}, $00 ; length (u16)", arr8len));
                    self.lines_vardefs.push(format!(
                        "   .byte ${:02X}, $00 ; alloc (u16)",
                        arr8vals.len()
                    ));
                    self.lines_vardefs
                        .push(format!("   .byte ${:02X} ; element size (u8)", 1));
                    self.lines_vardefs.push(format!(
                        "   .byte <({}+10), >({}+10) ; ptr_to_data (u16)",
                        arr8name, arr8name
                    ));
                    self.lines_vardefs.push("   ; data start".to_string());
                    //--------------------------------------------------------//
                    // Write out contents of the string ten bytes at a time.  //
                    //--------------------------------------------------------//
                    let mut bytectr: u8 = 0;
                    let mut dataln: String = format!("   .byte ");
                    for value in arr8vals {
                        if bytectr > 9 {
                            dataln = (dataln.trim_end_matches(",")).to_string();
                            self.lines_vardefs.push(dataln);

                            dataln = format!("   .byte ");
                            bytectr = 0;
                        }
                        dataln = format!("{}${:02X},", dataln, value);
                        bytectr += 1
                    }
                    if dataln != "   .byte ".to_string() {
                        dataln = (dataln.trim_end_matches(",")).to_string();
                        self.lines_vardefs.push(dataln);
                    }
                    self.lines_vardefs.push("".to_string());
                }
                "u16" => {
                    self.lines_vardefs
                        .push(format!("{}: ; type: arr8__{}", arr8name, arr8type));
                    self.lines_vardefs.push(format!(
                        "   .byte <({}+2), >({}+2) ; ptr_addr (u16)",
                        arr8name, arr8name
                    ));
                    self.lines_vardefs
                        .push(format!("   .byte $01 ; array_type (u8)"));
                    self.lines_vardefs
                        .push(format!("   .byte ${:02X}, $00 ; length (u16)", arr8len));
                    self.lines_vardefs.push(format!(
                        "   .byte ${:02X}, $00 ; alloc (u16)",
                        arr8vals.len() / 2
                    ));
                    self.lines_vardefs
                        .push(format!("   .byte ${:02X} ; element size (u16)", 2));
                    self.lines_vardefs.push(format!(
                        "   .byte <({}+10), >({}+10) ; ptr_to_data (u16)",
                        arr8name, arr8name
                    ));
                    self.lines_vardefs.push("   ; data start".to_string());
                    //--------------------------------------------------------//
                    // Write out contents of the string ten bytes at a time.  //
                    //--------------------------------------------------------//
                    let mut bytectr: u8 = 0;
                    let mut dataln: String = format!("   .byte ");
                    for value in arr8vals {
                        if bytectr > 9 {
                            dataln = (dataln.trim_end_matches(",")).to_string();
                            self.lines_vardefs.push(dataln);

                            dataln = format!("   .byte ");
                            bytectr = 0;
                        }
                        dataln = format!("{}${:02X},", dataln, value);
                        bytectr += 1
                    }
                    if dataln != "   .byte ".to_string() {
                        dataln = (dataln.trim_end_matches(",")).to_string();
                        self.lines_vardefs.push(dataln);
                    }
                    self.lines_vardefs.push("".to_string());
                }
                "u24" => {
                    self.lines_vardefs
                        .push(format!("{}: ; type: arr8__{}", arr8name, arr8type));
                    self.lines_vardefs.push(format!(
                        "   .byte <({}+2), >({}+2) ; ptr_addr (u16)",
                        arr8name, arr8name
                    ));
                    self.lines_vardefs
                        .push(format!("   .byte $01 ; array_type (u8)"));
                    self.lines_vardefs
                        .push(format!("   .byte ${:02X}, $00 ; length (u16)", arr8len));
                    self.lines_vardefs.push(format!(
                        "   .byte ${:02X}, $00 ; alloc (u16)",
                        arr8vals.len() / 3
                    ));
                    self.lines_vardefs
                        .push(format!("   .byte ${:02X} ; element size (u24)", 3));
                    self.lines_vardefs.push(format!(
                        "   .byte <({}+10), >({}+10) ; ptr_to_data (u16)",
                        arr8name, arr8name
                    ));
                    self.lines_vardefs.push("   ; data start".to_string());
                    //--------------------------------------------------------//
                    // Write out contents of the string ten bytes at a time.  //
                    //--------------------------------------------------------//
                    let mut bytectr: u8 = 0;
                    let mut dataln: String = format!("   .byte ");
                    for value in arr8vals {
                        if bytectr > 9 {
                            dataln = (dataln.trim_end_matches(",")).to_string();
                            self.lines_vardefs.push(dataln);

                            dataln = format!("   .byte ");
                            bytectr = 0;
                        }
                        dataln = format!("{}${:02X},", dataln, value);
                        bytectr += 1
                    }
                    if dataln != "   .byte ".to_string() {
                        dataln = (dataln.trim_end_matches(",")).to_string();
                        self.lines_vardefs.push(dataln);
                    }
                    self.lines_vardefs.push("".to_string());
                }
                _ => {
                    errmsg_nofile(&format!("Unsupported basetype `{arr8type}` in array8."));
                    return true;
                }
            }

            arr8ind += 1;
        }

        for arr16name in self.arr16_names.iter() {
            let arr16type = self.arr16_types[arr16ind].to_string();
            let arr16vals = &self.arr16_values[arr16ind];
            let arr16len = self.arr16_len0[arr16ind];
            let arr16len_lo = arr16len & 0x00FF;
            let arr16len_hi = (arr16len & 0xFF00) >> 8;
            let arr16alloc = arr16vals.len();
            let mut arr16alloc_lo = arr16alloc & 0x00FF;
            let mut arr16alloc_hi = (arr16alloc & 0xFF00) >> 8;

            match &arr16type[..] {
                "u8" => {
                    self.lines_vardefs
                        .push(format!("{}: ; type: arr16__{}", arr16name, arr16type));
                    self.lines_vardefs.push(format!(
                        "   .byte <({}+2), >({}+2) ; ptr_addr (u16)",
                        arr16name, arr16name
                    ));
                    self.lines_vardefs
                        .push(format!("   .byte $02 ; array_type (u16)"));
                    self.lines_vardefs.push(format!(
                        "   .byte ${:02X},${:02X} ; length (u16)",
                        arr16len_lo, arr16len_hi
                    ));
                    self.lines_vardefs.push(format!(
                        "   .byte ${:02X},${:02X} ; alloc (u16)",
                        arr16alloc_lo, arr16alloc_hi
                    ));
                    self.lines_vardefs
                        .push(format!("   .byte ${:02X} ; element size (u8)", 1));
                    self.lines_vardefs.push(format!(
                        "   .byte <({}+10), >({}+10) ; ptr_to_data (u16)",
                        arr16name, arr16name
                    ));
                    self.lines_vardefs.push("   ; data start".to_string());
                    //--------------------------------------------------------//
                    // Write out contents of the string ten bytes at a time.  //
                    //--------------------------------------------------------//
                    let mut bytectr: u8 = 0;
                    let mut dataln: String = format!("   .byte ");
                    for value in arr16vals {
                        if bytectr > 9 {
                            dataln = (dataln.trim_end_matches(",")).to_string();
                            self.lines_vardefs.push(dataln);

                            dataln = format!("   .byte ");
                            bytectr = 0;
                        }
                        dataln = format!("{}${:02X},", dataln, value);
                        bytectr += 1
                    }
                    if dataln != "   .byte ".to_string() {
                        dataln = (dataln.trim_end_matches(",")).to_string();
                        self.lines_vardefs.push(dataln);
                    }
                    self.lines_vardefs.push("".to_string());
                }
                "u16" => {
                    arr16alloc_lo = (arr16alloc / 2) & 0x00FF;
                    arr16alloc_hi = ((arr16alloc / 2) & 0xFF00) >> 8;

                    self.lines_vardefs
                        .push(format!("{}: ; type: arr16__{}", arr16name, arr16type));
                    self.lines_vardefs.push(format!(
                        "   .byte <({}+2), >({}+2) ; ptr_addr (u16)",
                        arr16name, arr16name
                    ));
                    self.lines_vardefs
                        .push(format!("   .byte $02 ; array_type (u16)"));
                    self.lines_vardefs.push(format!(
                        "   .byte ${:02X},${:02X} ; length (u16)",
                        arr16len_lo, arr16len_hi
                    ));
                    self.lines_vardefs.push(format!(
                        "   .byte ${:02X},${:02X} ; alloc (u16)",
                        arr16alloc_lo, arr16alloc_hi
                    ));
                    self.lines_vardefs
                        .push(format!("   .byte ${:02X} ; element size (u16)", 2));
                    self.lines_vardefs.push(format!(
                        "   .byte <({}+10), >({}+10) ; ptr_to_data (u16)",
                        arr16name, arr16name
                    ));
                    self.lines_vardefs.push("   ; data start".to_string());
                    //--------------------------------------------------------//
                    // Write out contents of the string ten bytes at a time.  //
                    //--------------------------------------------------------//
                    let mut bytectr: u8 = 0;
                    let mut dataln: String = format!("   .byte ");
                    for value in arr16vals {
                        if bytectr > 9 {
                            dataln = (dataln.trim_end_matches(",")).to_string();
                            self.lines_vardefs.push(dataln);

                            dataln = format!("   .byte ");
                            bytectr = 0;
                        }
                        dataln = format!("{}${:02X},", dataln, value);
                        bytectr += 1
                    }
                    if dataln != "   .byte ".to_string() {
                        dataln = (dataln.trim_end_matches(",")).to_string();
                        self.lines_vardefs.push(dataln);
                    }
                    self.lines_vardefs.push("".to_string());
                }
                "u24" => {
                    arr16alloc_lo = (arr16alloc / 3) & 0x00FF;
                    arr16alloc_hi = ((arr16alloc / 3) & 0xFF00) >> 8;

                    self.lines_vardefs
                        .push(format!("{}: ; type: arr16__{}", arr16name, arr16type));
                    self.lines_vardefs.push(format!(
                        "   .byte <({}+2), >({}+2) ; ptr_addr (u16)",
                        arr16name, arr16name
                    ));
                    self.lines_vardefs
                        .push(format!("   .byte $02 ; array_type (u16)"));
                    self.lines_vardefs.push(format!(
                        "   .byte ${:02X},${:02X} ; length (u16)",
                        arr16len_lo, arr16len_hi
                    ));
                    self.lines_vardefs.push(format!(
                        "   .byte ${:02X},${:02X} ; alloc (u16)",
                        arr16alloc_lo, arr16alloc_hi
                    ));
                    self.lines_vardefs
                        .push(format!("   .byte ${:02X} ; element size (u24)", 3));
                    self.lines_vardefs.push(format!(
                        "   .byte <({}+10), >({}+10) ; ptr_to_data (u16)",
                        arr16name, arr16name
                    ));
                    self.lines_vardefs.push("   ; data start".to_string());
                    //--------------------------------------------------------//
                    // Write out contents of the string ten bytes at a time.  //
                    //--------------------------------------------------------//
                    let mut bytectr: u8 = 0;
                    let mut dataln: String = format!("   .byte ");
                    for value in arr16vals {
                        if bytectr > 9 {
                            dataln = (dataln.trim_end_matches(",")).to_string();
                            self.lines_vardefs.push(dataln);

                            dataln = format!("   .byte ");
                            bytectr = 0;
                        }
                        dataln = format!("{}${:02X},", dataln, value);
                        bytectr += 1
                    }
                    if dataln != "   .byte ".to_string() {
                        dataln = (dataln.trim_end_matches(",")).to_string();
                        self.lines_vardefs.push(dataln);
                    }
                    self.lines_vardefs.push("".to_string());
                }
                _ => {
                    errmsg_nofile(&format!("Unsupported basetype `{arr16type}` in array16."));
                    return true;
                }
            }

            arr16ind += 1;
        }

        for str8name in self.str8_names.iter() {
            let str8vals = &self.str8_values[str8ind];
            let str8len = self.str8_len0[str8ind];

            self.lines_vardefs
                .push(format!("{}: ; type: str8", str8name));
            self.lines_vardefs.push(format!(
                "   .byte <({}+2), >({}+2) ; ptr_addr (u16)",
                str8name, str8name
            ));
            self.lines_vardefs
                .push(format!("   .byte $01 ; str_type (u8)"));
            self.lines_vardefs
                .push(format!("   .byte ${:02X}, $00 ; length (u16)", str8len));
            self.lines_vardefs.push(format!(
                "   .byte ${:02X}, $00 ; alloc (u16)",
                str8vals.len()
            ));
            self.lines_vardefs
                .push(format!("   .byte ${:02X} ; element size (u8)", 1));
            self.lines_vardefs.push(format!(
                "   .byte <({}+10), >({}+10) ; ptr_to_data (u16)",
                str8name, str8name
            ));
            self.lines_vardefs.push("   ; data start".to_string());
            //------------------------------------------------------------//
            // Write out contents of the string ten bytes at a time.      //
            //------------------------------------------------------------//
            let mut bytectr: u8 = 0;
            let mut dataln: String = format!("   .byte ");
            for value in str8vals {
                if bytectr > 9 {
                    dataln = (dataln.trim_end_matches(",")).to_string();
                    self.lines_vardefs.push(dataln);

                    dataln = format!("   .byte ");
                    bytectr = 0;
                }
                dataln = format!("{}${:02X},", dataln, value);
                bytectr += 1
            }
            if dataln != "   .byte ".to_string() {
                dataln = (dataln.trim_end_matches(",")).to_string();
                self.lines_vardefs.push(dataln);
            }

            self.lines_vardefs
                .push(format!("   .byte ${:02X} ; null terminator (u8)", 0));
            self.lines_vardefs.push("".to_string());

            str8ind += 1;
        }

        for str16name in self.str16_names.iter() {
            let str16vals = &self.str16_values[str16ind];
            let str16len = self.str16_len0[str16ind];

            let str16len_lo = str16len & 0x00FF;
            let str16len_hi = (str16len & 0xFF00) >> 8;
            let str16alloc = str16vals.len();
            let str16alloc_lo = str16alloc & 0x00FF;
            let str16alloc_hi = (str16alloc & 0xFF00) >> 8;

            self.lines_vardefs
                .push(format!("{}: ; type: str16", str16name));
            self.lines_vardefs.push(format!(
                "   .byte <({}+2), >({}+2) ; ptr_addr (u16)",
                str16name, str16name
            ));
            self.lines_vardefs
                .push(format!("   .byte $02 ; str_type (u16)"));
            self.lines_vardefs.push(format!(
                "   .byte ${:02X},${:02X} ; length (u16)",
                str16len_lo, str16len_hi
            ));
            self.lines_vardefs.push(format!(
                "   .byte ${:02X},${:02X} ; alloc (u16)",
                str16alloc_lo, str16alloc_hi
            ));
            self.lines_vardefs
                .push(format!("   .byte ${:02X} ; element size (u8)", 1));
            self.lines_vardefs.push(format!(
                "   .byte <({}+10), >({}+10) ; ptr_to_data (u16)",
                str16name, str16name
            ));
            self.lines_vardefs.push("   ; data start".to_string());
            //------------------------------------------------------------//
            // Write out contents of the string ten bytes at a time.      //
            //------------------------------------------------------------//
            let mut bytectr: u8 = 0;
            let mut dataln: String = format!("   .byte ");
            for value in str16vals {
                if bytectr > 9 {
                    dataln = (dataln.trim_end_matches(",")).to_string();
                    self.lines_vardefs.push(dataln);

                    dataln = format!("   .byte ");
                    bytectr = 0;
                }
                dataln = format!("{}${:02X},", dataln, value);
                bytectr += 1
            }
            if dataln != "   .byte ".to_string() {
                dataln = (dataln.trim_end_matches(",")).to_string();
                self.lines_vardefs.push(dataln);
            }

            self.lines_vardefs
                .push(format!("   .byte ${:02X} ; null terminator (u8)", 0));
            self.lines_vardefs.push("".to_string());

            str16ind += 1;
        }

        for slice16name in self.slice16_names.iter() {
            let slice16type = self.slice16_types[slice16ind].to_string();

            let elem_sz: u8 = match &slice16type[..] {
                "u8" | "i8" | "char" | "bool" | "str" => 1,
                "u16" | "i16" => 2,
                "u24" | "i24" => 3,
                _ => {
                    errmsg_nofile(&format!("Unsupported basetype `{slice16type}` in slice16."));
                    return true;
                }
            };

            self.lines_vardefs
                .push(format!("{}: ; type: slice16__{}", slice16name, slice16type));
            self.lines_vardefs.push(format!(
                "   .byte <({}+2), >({}+2) ; ptr_to_hdr (u16)",
                slice16name, slice16name
            ));
            self.lines_vardefs
                .push("   .byte $02 ; array_type (u16)".to_string());
            self.lines_vardefs
                .push("   .byte $00,$00 ; length (u16)".to_string());
            self.lines_vardefs
                .push("   .byte $00,$00 ; alloc (u16)".to_string());
            self.lines_vardefs
                .push(format!("   .byte ${:02X} ; element size (u8)", elem_sz));
            self.lines_vardefs
                .push("   .byte $00,$00 ; ptr_to_data (u16)".to_string());
            self.lines_vardefs.push("".to_string());

            slice16ind += 1;
        }

        return false;
    }
}

struct FnBlock {
    fn_name: String,
    module_name: Option<String>,
    //
    arr8_indices: LazyLock<Mutex<HashMap<String, usize>>>,
    arr16_indices: LazyLock<Mutex<HashMap<String, usize>>>,
    str8_indices: LazyLock<Mutex<HashMap<String, usize>>>,
    str16_indices: LazyLock<Mutex<HashMap<String, usize>>>,
    slice16_indices: LazyLock<Mutex<HashMap<String, usize>>>,
    var_indices: LazyLock<Mutex<HashMap<String, usize>>>,
    ifblk_has_else: LazyLock<Mutex<HashMap<String, bool>>>,
    //
    ifblk_levels: Vec<String>,
    loopblk_levels: Vec<String>,
    //
    arr8_names: Vec<String>,
    arr8_types: Vec<String>,
    arr8_values: Vec<Vec<u8>>,
    arr8_len0: Vec<u8>,
    //
    arr16_names: Vec<String>,
    arr16_types: Vec<String>,
    arr16_values: Vec<Vec<u8>>,
    arr16_len0: Vec<u16>,
    //
    str8_names: Vec<String>,
    str8_values: Vec<Vec<u8>>,
    str8_len0: Vec<u8>,
    //
    str16_names: Vec<String>,
    str16_values: Vec<Vec<u8>>,
    str16_len0: Vec<u16>,
    //
    slice16_names: Vec<String>,
    slice16_types: Vec<String>,
    //
    var_names: Vec<String>,
    var_types: Vec<String>,
    var_values: Vec<Vec<u8>>,
    //
    lines_vardefs: Vec<String>,
    lines_ptr_init: Vec<String>,
    lines_main: Vec<String>,
}

fn new_fn_block(fn_name: &str) -> FnBlock {
    return FnBlock {
        fn_name: fn_name.to_string(),
        module_name: None,
        //
        arr8_indices: LazyLock::new(|| Mutex::new(HashMap::new())),
        arr16_indices: LazyLock::new(|| Mutex::new(HashMap::new())),
        str8_indices: LazyLock::new(|| Mutex::new(HashMap::new())),
        str16_indices: LazyLock::new(|| Mutex::new(HashMap::new())),
        slice16_indices: LazyLock::new(|| Mutex::new(HashMap::new())),
        var_indices: LazyLock::new(|| Mutex::new(HashMap::new())),
        ifblk_has_else: LazyLock::new(|| Mutex::new(HashMap::new())),
        //
        ifblk_levels: Vec::new(),
        loopblk_levels: Vec::new(),
        //
        arr8_names: Vec::new(),
        arr8_types: Vec::new(),
        arr8_values: Vec::new(),
        arr8_len0: Vec::new(),
        //
        arr16_names: Vec::new(),
        arr16_types: Vec::new(),
        arr16_values: Vec::new(),
        arr16_len0: Vec::new(),
        //
        str8_names: Vec::new(),
        str8_values: Vec::new(),
        str8_len0: Vec::new(),
        //
        str16_names: Vec::new(),
        str16_values: Vec::new(),
        str16_len0: Vec::new(),
        //
        slice16_names: Vec::new(),
        slice16_types: Vec::new(),
        //
        var_names: Vec::new(),
        var_types: Vec::new(),
        var_values: Vec::new(),
        //
        lines_vardefs: Vec::new(),
        lines_ptr_init: Vec::new(),
        lines_main: Vec::new(),
    };
}

impl FnBlock {
    pub fn set_arr8_index(&mut self, arr8name: &str) {
        let len = self.arr8_names.len();
        self.arr8_indices
            .lock()
            .unwrap()
            .insert(arr8name.to_string(), len);
    }

    pub fn get_arr8type(&self, arr8name: &str) -> Option<String> {
        let mut ind: usize = 0;
        for globvar in self.arr8_names.clone() {
            if arr8name == &globvar {
                return Some(self.arr8_types[ind].to_string());
            }
            ind += 1
        }
        ind = 0;
        for globvar in self.var_names.clone() {
            if arr8name == &globvar {
                if self.var_types[ind] == "str8" {
                    return Some("char".to_string());
                }
            }
            ind += 1
        }
        return None;
    }

    pub fn set_arr16_index(&mut self, arr16name: &str) {
        let len = self.arr16_names.len();
        self.arr16_indices
            .lock()
            .unwrap()
            .insert(arr16name.to_string(), len);
    }

    pub fn get_arr16type(&self, arr16name: &str) -> Option<String> {
        let mut ind: usize = 0;
        for globvar in self.arr16_names.clone() {
            if arr16name == &globvar {
                return Some(self.arr16_types[ind].to_string());
            }
            ind += 1
        }
        ind = 0;
        for globvar in self.var_names.clone() {
            if arr16name == &globvar {
                if self.var_types[ind] == "str16" {
                    return Some("char".to_string());
                }
            }
            ind += 1
        }
        return None;
    }

    pub fn set_str8_index(&mut self, str8name: &str) {
        let len = self.str8_names.len();
        self.str8_indices
            .lock()
            .unwrap()
            .insert(str8name.to_string(), len);
    }

    pub fn set_str16_index(&mut self, str16name: &str) {
        let len = self.str16_names.len();
        self.str16_indices
            .lock()
            .unwrap()
            .insert(str16name.to_string(), len);
    }

    pub fn set_slice16_index(&mut self, slice_name: &str) {
        let len = self.slice16_names.len();
        self.slice16_indices
            .lock()
            .unwrap()
            .insert(slice_name.to_string(), len);
    }

    pub fn set_var_index(&mut self, varname: &str) {
        let len = self.var_names.len();
        self.var_indices
            .lock()
            .unwrap()
            .insert(varname.to_string(), len);
    }

    pub fn get_vartype(&self, varname: &str) -> Option<String> {
        let mut ind: usize = 0;

        for globvar in self.var_names.clone() {
            if varname == &globvar {
                return Some(self.var_types[ind].to_string());
            }
            ind += 1
        }

        return None;
    }

    pub fn get_basetype_any(&self, unres_vname: &str) -> Option<String> {
        let mut vname: String;

        vname = get::var_fullname(unres_vname);
        for (ind, globvar) in self.slice16_names.iter().enumerate() {
            if vname == &globvar[..] {
                return Some(self.slice16_types[ind].clone());
            }
        }

        vname = get::arr8_fullname(unres_vname);
        match self.get_arr8type(&vname) {
            Some(atype) => return Some(atype),
            None => {}
        }

        vname = get::arr16_fullname(unres_vname);
        match self.get_arr16type(&vname) {
            Some(atype) => return Some(atype),
            None => {}
        }

        vname = get::str8_fullname(unres_vname);
        for globvar in self.str8_names.clone() {
            if vname == globvar {
                return Some("char".to_string());
            }
        }

        vname = get::str16_fullname(unres_vname);
        for globvar in self.str16_names.clone() {
            if vname == globvar {
                return Some("char".to_string());
            }
        }

        return None;
    }

    pub fn get_vartype_any(&self, unres_vname: &str) -> Option<String> {
        let mut vname: String;

        vname = get::var_fullname(unres_vname);
        match self.get_vartype(&vname) {
            Some(vtype) => {
                return Some(vtype);
            }
            None => {}
        }
        for globvar in self.slice16_names.clone() {
            if vname == globvar {
                return Some("slice16".to_string());
            }
        }

        vname = get::arr8_fullname(unres_vname);
        match self.get_arr8type(&vname) {
            Some(_) => {
                return Some("arr8".to_string());
            }
            None => {}
        }

        vname = get::arr16_fullname(unres_vname);
        match self.get_arr16type(&vname) {
            Some(_) => {
                return Some("arr16".to_string());
            }
            None => {}
        }

        vname = get::str8_fullname(unres_vname);
        for globvar in self.str8_names.clone() {
            if vname == globvar {
                return Some("str8".to_string());
            }
        }

        vname = get::str16_fullname(unres_vname);
        for globvar in self.str16_names.clone() {
            if vname == globvar {
                return Some("str16".to_string());
            }
        }

        return None;
    }

    pub fn get_fullname_any(&self, unres_vname: &str) -> Option<String> {
        let mut vname: String;

        vname = get::var_fullname(unres_vname);
        match self.get_vartype(&vname) {
            Some(_) => return Some(vname),
            None => {}
        }
        for globvar in self.slice16_names.clone() {
            if vname == globvar {
                return Some(vname);
            }
        }

        vname = get::arr8_fullname(unres_vname);
        match self.get_arr8type(&vname) {
            Some(_) => return Some(vname),
            None => {}
        }

        vname = get::arr16_fullname(unres_vname);
        match self.get_arr16type(&vname) {
            Some(_) => return Some(vname),
            None => {}
        }

        vname = get::str8_fullname(unres_vname);
        for globvar in self.str8_names.clone() {
            if vname == globvar {
                return Some(vname);
            }
        }

        vname = get::str16_fullname(unres_vname);
        for globvar in self.str16_names.clone() {
            if vname == globvar {
                return Some(vname);
            }
        }

        return None;
    }

    pub fn var_is_ptr(&self, varname: &str) -> bool {
        let mut ind: usize = 0;
        for globvar in self.var_names.clone() {
            if varname == &globvar {
                if self.var_types[ind].ends_with(":ptr") {
                    return true;
                }
                return false;
            }
            ind += 1
        }
        return false;
    }

    // pub fn ifblocks_show(&mut self) {
    //     for ifblk in &self.ifblk_levels {
    //         println!("*ifblk* = `{}`", ifblk)
    //     }
    // }

    pub fn ifblocks_push(&mut self, ifblk: &str) {
        self.ifblk_levels.push(ifblk.to_string());
    }

    pub fn ifblocks_peek(&mut self) -> Option<String> {
        if self.ifblk_levels.len() == 0 {
            return None;
        }
        let lastblk = self.ifblk_levels.pop().unwrap();
        self.ifblk_levels.push(lastblk.to_string());

        return Some(lastblk);
    }

    pub fn ifblocks_pop(&mut self) -> Option<String> {
        if self.ifblk_levels.len() == 0 {
            return None;
        }
        let lastblk = self.ifblk_levels.pop().unwrap();

        return Some(lastblk);
    }

    pub fn ifblock_has_else(&self, ifblk: &str) -> bool {
        return self.ifblk_has_else.lock().unwrap().contains_key(ifblk);
    }

    pub fn ifblock_set_else(&mut self, ifblk: &str) {
        self.ifblk_has_else
            .lock()
            .unwrap()
            .insert(ifblk.to_string(), true);
    }

    pub fn loopblocks_push(&mut self, loopblk: &str) {
        self.loopblk_levels.push(loopblk.to_string());
    }

    pub fn loopblocks_peek(&mut self) -> Option<String> {
        if self.loopblk_levels.len() == 0 {
            return None;
        }
        let lastblk = self.loopblk_levels.pop().unwrap();
        self.loopblk_levels.push(lastblk.to_string());

        return Some(lastblk);
    }

    pub fn loopblocks_pop(&mut self) -> Option<String> {
        if self.loopblk_levels.len() == 0 {
            return None;
        }
        let lastblk = self.loopblk_levels.pop().unwrap();

        return Some(lastblk);
    }

    pub fn arr8types_append(&mut self, arr8type: &str) {
        self.arr8_types.push(arr8type.to_string());
    }

    pub fn arr8names_append(&mut self, arr8type: &str) {
        self.arr8_names.push(arr8type.to_string());
    }

    pub fn arr8values_append(&mut self, value: Vec<u8>) {
        self.arr8_values.push(value);
    }

    pub fn arr8len0_append(&mut self, value: u8) {
        self.arr8_len0.push(value);
    }

    pub fn arr16types_append(&mut self, arr16type: &str) {
        self.arr16_types.push(arr16type.to_string());
    }

    pub fn arr16names_append(&mut self, arr16type: &str) {
        self.arr16_names.push(arr16type.to_string());
    }

    pub fn arr16values_append(&mut self, value: Vec<u8>) {
        self.arr16_values.push(value);
    }

    pub fn arr16len0_append(&mut self, value: u16) {
        self.arr16_len0.push(value);
    }

    pub fn str8names_append(&mut self, str8type: &str) {
        self.str8_names.push(str8type.to_string());
    }

    pub fn str8values_append(&mut self, value: Vec<u8>) {
        self.str8_values.push(value);
    }

    pub fn str8len0_append(&mut self, value: u8) {
        self.str8_len0.push(value);
    }

    pub fn str16names_append(&mut self, str16type: &str) {
        self.str16_names.push(str16type.to_string());
    }

    pub fn str16values_append(&mut self, value: Vec<u8>) {
        self.str16_values.push(value);
    }

    pub fn str16len0_append(&mut self, value: u16) {
        self.str16_len0.push(value);
    }

    pub fn slice16names_append(&mut self, slice_name: &str) {
        self.slice16_names.push(slice_name.to_string());
    }

    pub fn slice16types_append(&mut self, slice_type: &str) {
        self.slice16_types.push(slice_type.to_string());
    }

    pub fn vartypes_append(&mut self, vartype: &str) {
        self.var_types.push(vartype.to_string());
    }

    pub fn varnames_append(&mut self, varname: &str) {
        self.var_names.push(varname.to_string());
    }

    pub fn varvalues_append(&mut self, value: Vec<u8>) {
        self.var_values.push(value);
    }

    pub fn lines_main_append(&mut self, ln: &str) {
        self.lines_main.push(ln.to_string());
    }

    pub fn write_output(&mut self, outfile: &mut File) {
        //------------------------------------------------------------------------//
        // Write out the contents of the main function.                           //
        //------------------------------------------------------------------------//
        if self.fn_name == "main" && self.module_name.is_none() {
            self.lines_main.insert(
                0,
                ";--------------------------------------------------------;".to_string(),
            );
            self.lines_main.insert(
                1,
                "; MAIN FUNCTION                                          ;".to_string(),
            );
            self.lines_main.insert(
                2,
                ";--------------------------------------------------------;".to_string(),
            );
            self.lines_main.insert(3, "fn_main: ".to_string());

            // match
            match &get_platform()[..] {
                "c64" => {
                    self.lines_main
                        .insert(4, "   ; change character set to lower".to_string());
                    self.lines_main.insert(5, "   lda #23".to_string());
                    self.lines_main.insert(6, "   sta 53272".to_string());
                }
                "f256k" => {}
                "x16" => {
                    self.lines_main
                        .insert(4, "   ; set output mode to ISO".to_string());
                    self.lines_main.insert(5, "   lda #$0F".to_string());
                    self.lines_main.insert(6, "   jsr BSOUT".to_string());
                }
                _ => {
                    println!("WARNING: Unhandled Platform in `write_output`.");
                }
            }
            unsafe {
                if HAS_INIT_FN {
                    self.lines_main.insert(7, "".to_string());
                    self.lines_main.insert(8, "   ; run init fn".to_string());
                    self.lines_main.insert(9, "   jsr fn__init".to_string());
                    self.lines_main.insert(10, "".to_string());
                } else {
                    self.lines_main.insert(7, "".to_string());
                }
            }

            self.lines_main.push("out_fn_main:".to_string());
            if get_platform() == "f256k" {
                //------------------------------------------------------------//
                // The f256k kernel launches a program with a `jmp` and       //
                // leaves no valid return address on the stack. An `rts` here //
                // would therefore pop stack garbage and the CPU would run    //
                // wild through random RAM, corrupting the text layer         //
                // (flickering / vanishing text). There is no OS to return to //
                // on f256k, so halt cleanly instead. Other platforms run     //
                // under a monitor that the `rts` returns to.                 //
                //------------------------------------------------------------//
                self.lines_main.push("   sei".to_string());
                self.lines_main.push("_f256k_halt:".to_string());
                self.lines_main.push("   jmp _f256k_halt".to_string());
            } else {
                self.lines_main.push("   rts".to_string());
            }
            self.lines_main.push("".to_string());
        } else {
            let fn_name = match &self.module_name {
                Some(_) => {
                    format!(
                        "mod_{}_fn_{}",
                        self.fn_name,
                        self.module_name.as_ref().unwrap()
                    )
                }
                None => {
                    format!("fn_{}", self.fn_name)
                }
            };

            self.lines_main.insert(
                0,
                ";--------------------------------------------------------;".to_string(),
            );
            self.lines_main.insert(1, format!("; FUNCTION {}", fn_name));
            self.lines_main.insert(
                2,
                ";--------------------------------------------------------;".to_string(),
            );
            self.lines_main.insert(3, format!("{}: ", fn_name));
            self.lines_main.push(format!("out_{}: ", fn_name));
            self.lines_main.push("   rts".to_string());
            self.lines_main.push("".to_string());
        }

        for ln in self.lines_main.iter() {
            writeln!(outfile, "{}", ln).unwrap();
        }
    }

    pub fn process_vardefs(&mut self) -> bool {
        let mut arr8ind: usize = 0;
        let mut arr16ind: usize = 0;
        let mut slice16ind: usize = 0;
        let mut str8ind: usize = 0;
        let mut str16ind: usize = 0;
        let mut varind: usize = 0;

        for varname in self.var_names.iter() {
            let vartype = self.var_types[varind].to_string();
            let varvals = &self.var_values[varind];
            let varlen = varvals.len();

            if vartype == "str8".to_string() {
                //------------------------------------------------------------//
                // These are used for string literals.                        //
                //------------------------------------------------------------//
                self.lines_vardefs
                    .push(format!("{}: ; type: {}", varname, vartype));
                self.lines_vardefs.push(format!(
                    "   .byte <({}+2), >({}+2) ; ptr_addr (u16)",
                    varname, varname
                ));
                self.lines_vardefs
                    .push(format!("   .byte $01 ; str_type (u8)"));
                self.lines_vardefs
                    .push(format!("   .byte ${:02X}, $00 ; length (u16)", varlen));
                self.lines_vardefs
                    .push(format!("   .byte ${:02X}, $00 ; alloc (u16)", varlen));
                self.lines_vardefs
                    .push(format!("   .byte ${:02X} ; element size (u8)", 1));
                self.lines_vardefs.push(format!(
                    "   .byte <({}+10), >({}+10) ; ptr_to_data (u16)",
                    varname, varname
                ));
                self.lines_vardefs.push("   ; data start".to_string());
                //------------------------------------------------------------//
                // Write out contents of the string ten bytes at a time.      //
                //------------------------------------------------------------//
                let mut bytectr: u8 = 0;
                let mut dataln: String = format!("   .byte ");
                for value in varvals {
                    if bytectr > 9 {
                        dataln = (dataln.trim_end_matches(",")).to_string();
                        self.lines_vardefs.push(dataln);

                        dataln = format!("   .byte ");
                        bytectr = 0;
                    }
                    dataln = format!("{}${:02X},", dataln, value);
                    bytectr += 1
                }
                if dataln != "   .byte ".to_string() {
                    dataln = (dataln.trim_end_matches(",")).to_string();
                    self.lines_vardefs.push(dataln);
                }

                self.lines_vardefs
                    .push(format!("   .byte ${:02X} ; null terminator (u8)", 0));
                self.lines_vardefs.push("".to_string());
            } else if vartype == "str16".to_string() {
                //------------------------------------------------------------//
                // These are used for string literals.                        //
                //------------------------------------------------------------//
                self.lines_vardefs
                    .push(format!("{}: ; type: {}", varname, vartype));
                self.lines_vardefs.push(format!(
                    "   .byte <({}+2), >({}+2) ; ptr_addr (u16)",
                    varname, varname
                ));
                self.lines_vardefs
                    .push(format!("   .byte $02 ; str_type (u16)"));
                self.lines_vardefs.push(format!(
                    "   .byte <${:04X}, >${:04X} ; length (u16)",
                    varlen, varlen
                ));
                self.lines_vardefs.push(format!(
                    "   .byte <${:04X}, >${:04X} ; alloc (u16)",
                    varlen, varlen
                ));
                self.lines_vardefs
                    .push(format!("   .byte ${:02X} ; element size (u8)", 1));
                self.lines_vardefs.push(format!(
                    "   .byte <({}+10), >({}+10) ; ptr_to_data (u16)",
                    varname, varname
                ));
                self.lines_vardefs.push("   ; data start".to_string());
                //------------------------------------------------------------//
                // Write out contents of the string ten bytes at a time.      //
                //------------------------------------------------------------//
                let mut bytectr: u8 = 0;
                let mut dataln: String = format!("   .byte ");
                for value in varvals {
                    if bytectr > 9 {
                        dataln = (dataln.trim_end_matches(",")).to_string();
                        self.lines_vardefs.push(dataln);

                        dataln = format!("   .byte ");
                        bytectr = 0;
                    }
                    dataln = format!("{}${:02X},", dataln, value);
                    bytectr += 1
                }
                if dataln != "   .byte ".to_string() {
                    dataln = (dataln.trim_end_matches(",")).to_string();
                    self.lines_vardefs.push(dataln);
                }

                self.lines_vardefs
                    .push(format!("   .byte ${:02X} ; null terminator (u8)", 0));
                self.lines_vardefs.push("".to_string());
            } else if vartype == "ptr".to_string() {
                self.lines_vardefs
                    .push(format!("{}: ; type: {}", varname, vartype));
                self.lines_vardefs.push(format!("   .byte $00, $00"));
                self.lines_vardefs.push("".to_string());
            } else if vartype == "bool".to_string() {
                self.lines_vardefs
                    .push(format!("{}: ; type: {}", varname, vartype));
                self.lines_vardefs.push(format!("   .byte ${:02X}", 0));
                self.lines_vardefs.push("".to_string());
            } else if vartype == "char".to_string() {
                self.lines_vardefs
                    .push(format!("{}: ; type: {}", varname, vartype));
                self.lines_vardefs.push(format!("   .byte ${:02X}", 0));
                self.lines_vardefs.push("".to_string());
            } else if vartype == "i8".to_string() {
                self.lines_vardefs
                    .push(format!("{}: ; type: {}", varname, vartype));
                self.lines_vardefs.push(format!("   .byte ${:02X}", 0));
                self.lines_vardefs.push("".to_string());
            } else if vartype == "i16".to_string() {
                self.lines_vardefs
                    .push(format!("{}: ; type: {}", varname, vartype));
                self.lines_vardefs.push(format!("   .byte $00, $00"));
                self.lines_vardefs.push("".to_string());
            } else if vartype == "i24".to_string() {
                self.lines_vardefs
                    .push(format!("{}: ; type: {}", varname, vartype));
                self.lines_vardefs.push(format!("   .byte $00, $00, $00"));
                self.lines_vardefs.push("".to_string());
            } else if vartype == "u8".to_string() {
                self.lines_vardefs
                    .push(format!("{}: ; type: {}", varname, vartype));
                self.lines_vardefs.push(format!("   .byte ${:02X}", 0));
                self.lines_vardefs.push("".to_string());
            } else if vartype == "u16".to_string() {
                self.lines_vardefs
                    .push(format!("{}: ; type: {}", varname, vartype));
                self.lines_vardefs.push(format!("   .byte $00, $00"));
                self.lines_vardefs.push("".to_string());
            } else if vartype == "u24".to_string() {
                self.lines_vardefs
                    .push(format!("{}: ; type: {}", varname, vartype));
                self.lines_vardefs.push(format!("   .byte $00, $00, $00"));
                self.lines_vardefs.push("".to_string());
            } else if vartype == "file".to_string() {
                self.lines_vardefs
                    .push(format!("{}: ; type: {}", varname, vartype));
                self.lines_vardefs.push(format!(
                    "   .byte <({}+2), >({}+2) ; ptr_addr (u16)",
                    varname, varname
                ));
                self.lines_vardefs.push(format!("   .byte $00 ; mode (u8)"));
                match &get_platform()[..] {
                    "f256k" => {
                        self.lines_vardefs
                            .push(format!("   .byte $08 ; drive (u8)"));
                        self.lines_vardefs
                            .push(format!("   .byte $00 ; stream (u8)"));
                        self.lines_vardefs
                            .push(format!("   .byte $00 ; status (u8)"));
                    }
                    _ => {
                        self.lines_vardefs
                            .push(format!("   .byte $08 ; device (u8)"));
                        self.lines_vardefs
                            .push(format!("   .byte $00 ; channel (u8)"));
                        self.lines_vardefs
                            .push(format!("   .byte $00 ; status (u8)"));
                    }
                }
                self.lines_vardefs
                    .push(format!("   .byte $00, $00 ; fname (u16)"));
                self.lines_vardefs
                    .push(format!("   .byte $00 ; is_open (bool)"));
                self.lines_vardefs.push("".to_string());
            } else if vartype.ends_with(":ptr") {
                self.lines_vardefs
                    .push(format!("{}: ; type: {}", varname, vartype));
                self.lines_vardefs.push(format!("   .byte $00, $00"));
                self.lines_vardefs.push("".to_string());
            } else {
                errmsg_nofile(&format!("Unhandled vardef output type `{vartype}`."));
                return true;
            }

            varind += 1;
        }

        for arr8name in self.arr8_names.iter() {
            let arr8type = self.arr8_types[arr8ind].to_string();
            let arr8vals = &self.arr8_values[arr8ind];
            let arr8len = self.arr8_len0[arr8ind];

            match &arr8type[..] {
                "u8" => {
                    self.lines_vardefs
                        .push(format!("{}: ; type: arr8__{}", arr8name, arr8type));
                    self.lines_vardefs.push(format!(
                        "   .byte <({}+2), >({}+2) ; ptr_addr (u16)",
                        arr8name, arr8name
                    ));
                    self.lines_vardefs
                        .push(format!("   .byte $01 ; array_type (u8)"));
                    self.lines_vardefs
                        .push(format!("   .byte ${:02X}, $00 ; length (u16)", arr8len));
                    self.lines_vardefs.push(format!(
                        "   .byte ${:02X}, $00 ; alloc (u16)",
                        arr8vals.len()
                    ));
                    self.lines_vardefs
                        .push(format!("   .byte ${:02X} ; element size (u8)", 1));
                    self.lines_vardefs.push(format!(
                        "   .byte <({}+10), >({}+10) ; ptr_to_data (u16)",
                        arr8name, arr8name
                    ));
                    self.lines_vardefs.push("   ; data start".to_string());
                    //--------------------------------------------------------//
                    // Write out contents of the string ten bytes at a time.  //
                    //--------------------------------------------------------//
                    let mut bytectr: u8 = 0;
                    let mut dataln: String = format!("   .byte ");
                    for value in arr8vals {
                        if bytectr > 9 {
                            dataln = (dataln.trim_end_matches(",")).to_string();
                            self.lines_vardefs.push(dataln);

                            dataln = format!("   .byte ");
                            bytectr = 0;
                        }
                        dataln = format!("{}${:02X},", dataln, value);
                        bytectr += 1
                    }
                    if dataln != "   .byte ".to_string() {
                        dataln = (dataln.trim_end_matches(",")).to_string();
                        self.lines_vardefs.push(dataln);
                    }
                    self.lines_vardefs.push("".to_string());
                }
                "u16" => {
                    self.lines_vardefs
                        .push(format!("{}: ; type: arr8__{}", arr8name, arr8type));
                    self.lines_vardefs.push(format!(
                        "   .byte <({}+2), >({}+2) ; ptr_addr (u16)",
                        arr8name, arr8name
                    ));
                    self.lines_vardefs
                        .push(format!("   .byte $01 ; array_type (u8)"));
                    self.lines_vardefs
                        .push(format!("   .byte ${:02X}, $00 ; length (u16)", arr8len));
                    self.lines_vardefs.push(format!(
                        "   .byte ${:02X}, $00 ; alloc (u16)",
                        arr8vals.len() / 2
                    ));
                    self.lines_vardefs
                        .push(format!("   .byte ${:02X} ; element size (u16)", 2));
                    self.lines_vardefs.push(format!(
                        "   .byte <({}+10), >({}+10) ; ptr_to_data (u16)",
                        arr8name, arr8name
                    ));
                    self.lines_vardefs.push("   ; data start".to_string());
                    //--------------------------------------------------------//
                    // Write out contents of the string ten bytes at a time.  //
                    //--------------------------------------------------------//
                    let mut bytectr: u8 = 0;
                    let mut dataln: String = format!("   .byte ");
                    for value in arr8vals {
                        if bytectr > 9 {
                            dataln = (dataln.trim_end_matches(",")).to_string();
                            self.lines_vardefs.push(dataln);

                            dataln = format!("   .byte ");
                            bytectr = 0;
                        }
                        dataln = format!("{}${:02X},", dataln, value);
                        bytectr += 1
                    }
                    if dataln != "   .byte ".to_string() {
                        dataln = (dataln.trim_end_matches(",")).to_string();
                        self.lines_vardefs.push(dataln);
                    }
                    self.lines_vardefs.push("".to_string());
                }
                "u24" => {
                    self.lines_vardefs
                        .push(format!("{}: ; type: arr8__{}", arr8name, arr8type));
                    self.lines_vardefs.push(format!(
                        "   .byte <({}+2), >({}+2) ; ptr_addr (u16)",
                        arr8name, arr8name
                    ));
                    self.lines_vardefs
                        .push(format!("   .byte $01 ; array_type (u8)"));
                    self.lines_vardefs
                        .push(format!("   .byte ${:02X}, $00 ; length (u16)", arr8len));
                    self.lines_vardefs.push(format!(
                        "   .byte ${:02X}, $00 ; alloc (u16)",
                        arr8vals.len() / 3
                    ));
                    self.lines_vardefs
                        .push(format!("   .byte ${:02X} ; element size (u24)", 3));
                    self.lines_vardefs.push(format!(
                        "   .byte <({}+10), >({}+10) ; ptr_to_data (u16)",
                        arr8name, arr8name
                    ));
                    self.lines_vardefs.push("   ; data start".to_string());
                    //--------------------------------------------------------//
                    // Write out contents of the string ten bytes at a time.  //
                    //--------------------------------------------------------//
                    let mut bytectr: u8 = 0;
                    let mut dataln: String = format!("   .byte ");
                    for value in arr8vals {
                        if bytectr > 9 {
                            dataln = (dataln.trim_end_matches(",")).to_string();
                            self.lines_vardefs.push(dataln);

                            dataln = format!("   .byte ");
                            bytectr = 0;
                        }
                        dataln = format!("{}${:02X},", dataln, value);
                        bytectr += 1
                    }
                    if dataln != "   .byte ".to_string() {
                        dataln = (dataln.trim_end_matches(",")).to_string();
                        self.lines_vardefs.push(dataln);
                    }
                    self.lines_vardefs.push("".to_string());
                }
                _ => {
                    errmsg_nofile(&format!("Unsupported basetype `{arr8type}` in array8."));
                    return true;
                }
            }

            arr8ind += 1;
        }

        for arr16name in self.arr16_names.iter() {
            let arr16type = self.arr16_types[arr16ind].to_string();
            let arr16vals = &self.arr16_values[arr16ind];
            let arr16len = self.arr16_len0[arr16ind];
            let arr16len_lo = arr16len & 0x00FF;
            let arr16len_hi = (arr16len & 0xFF00) >> 8;
            let arr16alloc = arr16vals.len();
            let mut arr16alloc_lo = arr16alloc & 0x00FF;
            let mut arr16alloc_hi = (arr16alloc & 0xFF00) >> 8;

            match &arr16type[..] {
                "u8" => {
                    self.lines_vardefs
                        .push(format!("{}: ; type: arr16__{}", arr16name, arr16type));
                    self.lines_vardefs.push(format!(
                        "   .byte <({}+2), >({}+2) ; ptr_addr (u16)",
                        arr16name, arr16name
                    ));
                    self.lines_vardefs
                        .push(format!("   .byte $02 ; array_type (u16)"));
                    self.lines_vardefs.push(format!(
                        "   .byte ${:02X},${:02X} ; length (u16)",
                        arr16len_lo, arr16len_hi
                    ));
                    self.lines_vardefs.push(format!(
                        "   .byte ${:02X},${:02X} ; alloc (u16)",
                        arr16alloc_lo, arr16alloc_hi
                    ));
                    self.lines_vardefs
                        .push(format!("   .byte ${:02X} ; element size (u8)", 1));
                    self.lines_vardefs.push(format!(
                        "   .byte <({}+10), >({}+10) ; ptr_to_data (u16)",
                        arr16name, arr16name
                    ));
                    self.lines_vardefs.push("   ; data start".to_string());
                    //--------------------------------------------------------//
                    // Write out contents of the string ten bytes at a time.  //
                    //--------------------------------------------------------//
                    let mut bytectr: u8 = 0;
                    let mut dataln: String = format!("   .byte ");
                    for value in arr16vals {
                        if bytectr > 9 {
                            dataln = (dataln.trim_end_matches(",")).to_string();
                            self.lines_vardefs.push(dataln);

                            dataln = format!("   .byte ");
                            bytectr = 0;
                        }
                        dataln = format!("{}${:02X},", dataln, value);
                        bytectr += 1
                    }
                    if dataln != "   .byte ".to_string() {
                        dataln = (dataln.trim_end_matches(",")).to_string();
                        self.lines_vardefs.push(dataln);
                    }
                    self.lines_vardefs.push("".to_string());
                }
                "u16" => {
                    arr16alloc_lo = (arr16alloc / 2) & 0x00FF;
                    arr16alloc_hi = ((arr16alloc / 2) & 0xFF00) >> 8;

                    self.lines_vardefs
                        .push(format!("{}: ; type: arr16__{}", arr16name, arr16type));
                    self.lines_vardefs.push(format!(
                        "   .byte <({}+2), >({}+2) ; ptr_addr (u16)",
                        arr16name, arr16name
                    ));
                    self.lines_vardefs
                        .push(format!("   .byte $02 ; array_type (u16)"));
                    self.lines_vardefs.push(format!(
                        "   .byte ${:02X},${:02X} ; length (u16)",
                        arr16len_lo, arr16len_hi
                    ));
                    self.lines_vardefs.push(format!(
                        "   .byte ${:02X},${:02X} ; alloc (u16)",
                        arr16alloc_lo, arr16alloc_hi
                    ));
                    self.lines_vardefs
                        .push(format!("   .byte ${:02X} ; element size (u16)", 2));
                    self.lines_vardefs.push(format!(
                        "   .byte <({}+10), >({}+10) ; ptr_to_data (u16)",
                        arr16name, arr16name
                    ));
                    self.lines_vardefs.push("   ; data start".to_string());
                    //--------------------------------------------------------//
                    // Write out contents of the string ten bytes at a time.  //
                    //--------------------------------------------------------//
                    let mut bytectr: u8 = 0;
                    let mut dataln: String = format!("   .byte ");
                    for value in arr16vals {
                        if bytectr > 9 {
                            dataln = (dataln.trim_end_matches(",")).to_string();
                            self.lines_vardefs.push(dataln);

                            dataln = format!("   .byte ");
                            bytectr = 0;
                        }
                        dataln = format!("{}${:02X},", dataln, value);
                        bytectr += 1
                    }
                    if dataln != "   .byte ".to_string() {
                        dataln = (dataln.trim_end_matches(",")).to_string();
                        self.lines_vardefs.push(dataln);
                    }
                    self.lines_vardefs.push("".to_string());
                }
                "u24" => {
                    arr16alloc_lo = (arr16alloc / 3) & 0x00FF;
                    arr16alloc_hi = ((arr16alloc / 3) & 0xFF00) >> 8;

                    self.lines_vardefs
                        .push(format!("{}: ; type: arr16__{}", arr16name, arr16type));
                    self.lines_vardefs.push(format!(
                        "   .byte <({}+2), >({}+2) ; ptr_addr (u16)",
                        arr16name, arr16name
                    ));
                    self.lines_vardefs
                        .push(format!("   .byte $02 ; array_type (u16)"));
                    self.lines_vardefs.push(format!(
                        "   .byte ${:02X},${:02X} ; length (u16)",
                        arr16len_lo, arr16len_hi
                    ));
                    self.lines_vardefs.push(format!(
                        "   .byte ${:02X},${:02X} ; alloc (u16)",
                        arr16alloc_lo, arr16alloc_hi
                    ));
                    self.lines_vardefs
                        .push(format!("   .byte ${:02X} ; element size (u24)", 3));
                    self.lines_vardefs.push(format!(
                        "   .byte <({}+10), >({}+10) ; ptr_to_data (u16)",
                        arr16name, arr16name
                    ));
                    self.lines_vardefs.push("   ; data start".to_string());
                    //--------------------------------------------------------//
                    // Write out contents of the string ten bytes at a time.  //
                    //--------------------------------------------------------//
                    let mut bytectr: u8 = 0;
                    let mut dataln: String = format!("   .byte ");
                    for value in arr16vals {
                        if bytectr > 9 {
                            dataln = (dataln.trim_end_matches(",")).to_string();
                            self.lines_vardefs.push(dataln);

                            dataln = format!("   .byte ");
                            bytectr = 0;
                        }
                        dataln = format!("{}${:02X},", dataln, value);
                        bytectr += 1
                    }
                    if dataln != "   .byte ".to_string() {
                        dataln = (dataln.trim_end_matches(",")).to_string();
                        self.lines_vardefs.push(dataln);
                    }
                    self.lines_vardefs.push("".to_string());
                }
                _ => {
                    errmsg_nofile(&format!("Unsupported basetype `{arr16type}` in array16."));
                    return true;
                }
            }

            arr16ind += 1;
        }

        for str8name in self.str8_names.iter() {
            let str8vals = &self.str8_values[str8ind];
            let str8len = self.str8_len0[str8ind];

            self.lines_vardefs
                .push(format!("{}: ; type: str8", str8name));
            self.lines_vardefs.push(format!(
                "   .byte <({}+2), >({}+2) ; ptr_addr (u16)",
                str8name, str8name
            ));
            self.lines_vardefs
                .push(format!("   .byte $01 ; str_type (u8)"));
            self.lines_vardefs
                .push(format!("   .byte ${:02X}, $00 ; length (u16)", str8len));
            self.lines_vardefs.push(format!(
                "   .byte ${:02X}, $00 ; alloc (u16)",
                str8vals.len()
            ));
            self.lines_vardefs
                .push(format!("   .byte ${:02X} ; element size (u8)", 1));
            self.lines_vardefs.push(format!(
                "   .byte <({}+10), >({}+10) ; ptr_to_data (u16)",
                str8name, str8name
            ));
            self.lines_vardefs.push("   ; data start".to_string());
            //------------------------------------------------------------//
            // Write out contents of the string ten bytes at a time.      //
            //------------------------------------------------------------//
            let mut bytectr: u8 = 0;
            let mut dataln: String = format!("   .byte ");
            for value in str8vals {
                if bytectr > 9 {
                    dataln = (dataln.trim_end_matches(",")).to_string();
                    self.lines_vardefs.push(dataln);

                    dataln = format!("   .byte ");
                    bytectr = 0;
                }
                dataln = format!("{}${:02X},", dataln, value);
                bytectr += 1
            }
            if dataln != "   .byte ".to_string() {
                dataln = (dataln.trim_end_matches(",")).to_string();
                self.lines_vardefs.push(dataln);
            }

            self.lines_vardefs
                .push(format!("   .byte ${:02X} ; null terminator (u8)", 0));
            self.lines_vardefs.push("".to_string());

            str8ind += 1;
        }

        for str16name in self.str16_names.iter() {
            let str16vals = &self.str16_values[str16ind];
            let str16len = self.str16_len0[str16ind];

            let str16len_lo = str16len & 0x00FF;
            let str16len_hi = (str16len & 0xFF00) >> 8;
            let str16alloc = str16vals.len();
            let str16alloc_lo = str16alloc & 0x00FF;
            let str16alloc_hi = (str16alloc & 0xFF00) >> 8;

            self.lines_vardefs
                .push(format!("{}: ; type: str16", str16name));
            self.lines_vardefs.push(format!(
                "   .byte <({}+2), >({}+2) ; ptr_addr (u16)",
                str16name, str16name
            ));
            self.lines_vardefs
                .push(format!("   .byte $02 ; str_type (u16)"));
            self.lines_vardefs.push(format!(
                "   .byte ${:02X},${:02X} ; length (u16)",
                str16len_lo, str16len_hi
            ));
            self.lines_vardefs.push(format!(
                "   .byte ${:02X},${:02X} ; alloc (u16)",
                str16alloc_lo, str16alloc_hi
            ));
            self.lines_vardefs
                .push(format!("   .byte ${:02X} ; element size (u8)", 1));
            self.lines_vardefs.push(format!(
                "   .byte <({}+10), >({}+10) ; ptr_to_data (u16)",
                str16name, str16name
            ));
            self.lines_vardefs.push("   ; data start".to_string());
            //------------------------------------------------------------//
            // Write out contents of the string ten bytes at a time.      //
            //------------------------------------------------------------//
            let mut bytectr: u8 = 0;
            let mut dataln: String = format!("   .byte ");
            for value in str16vals {
                if bytectr > 9 {
                    dataln = (dataln.trim_end_matches(",")).to_string();
                    self.lines_vardefs.push(dataln);

                    dataln = format!("   .byte ");
                    bytectr = 0;
                }
                dataln = format!("{}${:02X},", dataln, value);
                bytectr += 1
            }
            if dataln != "   .byte ".to_string() {
                dataln = (dataln.trim_end_matches(",")).to_string();
                self.lines_vardefs.push(dataln);
            }

            self.lines_vardefs
                .push(format!("   .byte ${:02X} ; null terminator (u8)", 0));
            self.lines_vardefs.push("".to_string());

            str16ind += 1;
        }

        for slice16name in self.slice16_names.iter() {
            let slice16type = self.slice16_types[slice16ind].to_string();

            let elem_sz: u8 = match &slice16type[..] {
                "u8" | "i8" | "char" | "bool" | "str" => 1,
                "u16" | "i16" => 2,
                "u24" | "i24" => 3,
                _ => {
                    errmsg_nofile(&format!("Unsupported basetype `{slice16type}` in slice16."));
                    return true;
                }
            };

            self.lines_vardefs
                .push(format!("{}: ; type: slice16__{}", slice16name, slice16type));
            self.lines_vardefs.push(format!(
                "   .byte <({}+2), >({}+2) ; ptr_to_hdr (u16)",
                slice16name, slice16name
            ));
            self.lines_vardefs
                .push("   .byte $02 ; array_type (u16)".to_string());
            self.lines_vardefs
                .push("   .byte $00,$00 ; length (u16)".to_string());
            self.lines_vardefs
                .push("   .byte $00,$00 ; alloc (u16)".to_string());
            self.lines_vardefs
                .push(format!("   .byte ${:02X} ; element size (u8)", elem_sz));
            self.lines_vardefs
                .push("   .byte $00,$00 ; ptr_to_data (u16)".to_string());
            self.lines_vardefs.push("".to_string());

            slice16ind += 1;
        }

        return false;
    }
}

static mut HAS_INIT_FN: bool = false;
static mut ACTIVE_FN: String = String::new();
static mut ACTIVE_GLOBAL_BLK: String = String::new();
static mut PLATFORM: String = String::new();
static mut SRC_FILENAME: String = String::new();
static mut WARNING_COUNT: u64 = 0;
static mut CPU_ARCH: String = String::new();
static mut OUTPUT_FILENAME: String = String::new();
static mut FN_BLOCKS: Vec<FnBlock> = Vec::new();
static mut GLOBAL_BLOCKS: Vec<GlobalBlock> = Vec::new();
static mut LINES_PLATFORM_BP: Vec<String> = Vec::new();
static mut LINES_BUILTIN_FNS: Vec<String> = Vec::new();
static mut LINES_VARIABLE_DEFS: Vec<String> = Vec::new();
static mut LINES_INIT_FN: Vec<String> = Vec::new();

pub fn reset() {
    unsafe {
        HAS_INIT_FN = false;
        ACTIVE_FN = String::new();
        ACTIVE_GLOBAL_BLK = String::new();
        PLATFORM = String::new();
        SRC_FILENAME = String::new();
        WARNING_COUNT = 0;
        CPU_ARCH = String::new();
        OUTPUT_FILENAME = String::new();
        FN_BLOCKS = Vec::new();
        GLOBAL_BLOCKS = Vec::new();
        LINES_PLATFORM_BP = Vec::new();
        LINES_BUILTIN_FNS = Vec::new();
        LINES_VARIABLE_DEFS = Vec::new();
        LINES_INIT_FN = Vec::new();
    }
}

// pub fn dump_varnames() {
//     unsafe {
//         println!("[VARNAMES]");
//         for fn_blk in FN_BLOCKS.iter() {
//             println!(" <{}>", fn_blk.fn_name);
//             for globvar in fn_blk.var_names.clone() {
//                 println!("   - `{}`", &globvar);
//             }
//         }
//     }
// }

pub fn var_is_ptr(blk_name: &str, varname: &str) -> bool {
    let ptrname: String = format!("ptr__{}__{}", blk_name, varname);
    let gptrname: String = format!("ptr____GLOB__{}__{}", blk_name, varname);
    unsafe {
        for global_blk in GLOBAL_BLOCKS.iter() {
            if global_blk.blk_name == blk_name {
                return global_blk.var_is_ptr(&gptrname);
            }
        }

        for fn_blk in FN_BLOCKS.iter() {
            if fn_blk.fn_name == blk_name {
                return fn_blk.var_is_ptr(&ptrname);
            }
        }
    }
    return false;
}

pub fn fn_is_defined(fn_name: &str) -> bool {
    unsafe {
        for fn_blk in FN_BLOCKS.iter() {
            if fn_blk.fn_name == fn_name {
                return true;
            }
        }
    }
    return false;
}

pub fn set_output_filename(outname: &str) {
    unsafe {
        OUTPUT_FILENAME = outname.to_string();
    }
}

pub fn set_source_filename(srcname: &str) {
    unsafe {
        SRC_FILENAME = srcname.to_string();
    }
}

pub fn get_source_filename() -> String {
    unsafe {
        return SRC_FILENAME.clone();
    }
}

pub fn get_warning_count() -> u64 {
    unsafe {
        return WARNING_COUNT;
    }
}

pub fn increment_warning_count() {
    unsafe {
        WARNING_COUNT += 1;
    }
}

pub fn get_platform() -> String {
    unsafe {
        return PLATFORM.clone();
    }
}

pub fn get_cpuarch() -> String {
    unsafe {
        return CPU_ARCH.clone();
    }
}

pub fn set_platform(platform: &str, arch: &str) -> Result<(), VError> {
    unsafe {
        LINES_PLATFORM_BP = Vec::new();
        LINES_PLATFORM_BP
            .push(";--------------------------------------------------------;".to_string());
        LINES_PLATFORM_BP
            .push("; PLATFORM BOILERPLATE                                   ;".to_string());
        LINES_PLATFORM_BP
            .push(";--------------------------------------------------------;".to_string());
    }
    match &platform[..] {
        "c64" => unsafe {
            CPU_ARCH = "6510".to_string();
            PLATFORM = platform.to_string();

            LINES_PLATFORM_BP.push(".include \"x16.inc\"".to_string());
            LINES_PLATFORM_BP.push("".to_string());
            LINES_PLATFORM_BP.push(".org $080D".to_string());
            LINES_PLATFORM_BP.push(".segment \"STARTUP\"".to_string());
            LINES_PLATFORM_BP.push(".segment \"INIT\"".to_string());
            LINES_PLATFORM_BP.push(".segment \"ONCE\"".to_string());
            LINES_PLATFORM_BP.push(".segment \"CODE\"".to_string());
            LINES_PLATFORM_BP.push("".to_string());
            LINES_PLATFORM_BP.push("   jmp fn_main".to_string());
            LINES_PLATFORM_BP.push("".to_string());
        },
        "f256k" => unsafe {
            CPU_ARCH = "6502".to_string();
            PLATFORM = platform.to_string();

            match builtins::get_boilerplate_lines() {
                Some(bp_lines) => {
                    for ln in bp_lines {
                        LINES_PLATFORM_BP.push(ln);
                    }
                }
                None => {}
            }

            builtins::mark_as_used("textlayer__clear");
            builtins::mark_as_used("textlayer__set_palette");

            init_append("   ; Set Vintage ERR to FALSE");
            init_append("   lda #0");
            init_append("   sta VINTAGE_HAS_ERROR");
            init_append("");
            init_append("   ; Set the Vintage IO target to STDOUT");
            init_append("   lda #VINTAGE_IO_TARGET__STDOUT");
            init_append("   sta VINTAGE_IO_TARGET");
            init_append("");
            init_append("   ; Set up the text layer color palette (SuperBASIC style)");
            init_append("   jsr _textlayer__set_palette");
            init_append("");
            init_append("   ; Configure textlayer for use");
            init_append("   jsr _textlayer__home");
            init_append("");
            init_append("   ; Clear the textlayer");
            init_append("   jsr _textlayer__clear");
            init_append("");
            init_append("   ; Initialize F256 event handler");
            init_append("   lda #<VINTAGE_NEXT_EVENT");
            init_append("   sta KERNEL_ARGS_EVENTS");
            init_append("   lda #>VINTAGE_NEXT_EVENT");
            init_append("   sta KERNEL_ARGS_EVENTS+1");
        },
        "x16" => unsafe {
            match &arch[..] {
                "6502" | "65816" => {
                    CPU_ARCH = arch.to_string();
                }
                "" => {
                    CPU_ARCH = "6502".to_string();
                }
                _ => {
                    errmsg_nofile(&format!(
                        "Unsupported ARCH `{}` for target `{}`.",
                        arch, platform
                    ));
                    return Err(VError::Handled);
                }
            }
            PLATFORM = platform.to_string();

            LINES_PLATFORM_BP.push(".include \"x16.inc\"".to_string());
            LINES_PLATFORM_BP.push("".to_string());
            LINES_PLATFORM_BP.push(".org $080D".to_string());
            LINES_PLATFORM_BP.push(".segment \"STARTUP\"".to_string());
            LINES_PLATFORM_BP.push(".segment \"INIT\"".to_string());
            LINES_PLATFORM_BP.push(".segment \"ONCE\"".to_string());
            LINES_PLATFORM_BP.push(".segment \"CODE\"".to_string());
            LINES_PLATFORM_BP.push("".to_string());
            LINES_PLATFORM_BP.push("   jmp fn_main".to_string());
            LINES_PLATFORM_BP.push("".to_string());
        },
        _ => {
            errmsg_nofile(&format!("Unsupported platform `{}`", platform));
            return Err(VError::Handled);
        }
    }
    return Ok(());
}

pub fn set_active_global_blk(blk_name: &str) {
    unsafe {
        ACTIVE_GLOBAL_BLK = blk_name.to_string();

        GLOBAL_BLOCKS.push(new_global_block(blk_name));
    }
}

pub fn get_active_global_blk() -> String {
    unsafe {
        return ACTIVE_GLOBAL_BLK.clone();
    }
}

pub fn set_active_fn(fn_name: &str) {
    unsafe {
        ACTIVE_FN = fn_name.to_string();

        FN_BLOCKS.push(new_fn_block(fn_name));
    }
}

pub fn get_active_fn() -> String {
    let active_fn: String;
    unsafe {
        active_fn = ACTIVE_FN.clone();
    }
    return active_fn;
}

pub fn get_active_block() -> String {
    let gblk = get_active_global_blk();
    if gblk != "" {
        return format!("__GLOB__{}", gblk);
    }
    return get_active_fn();
}

pub fn set_arr8_index(arr8name: &str) {
    unsafe {
        if ACTIVE_FN != "" {
            let last_ind = FN_BLOCKS.len() - 1;
            FN_BLOCKS[last_ind].set_arr8_index(arr8name);
        } else if ACTIVE_GLOBAL_BLK != "" {
            let last_ind = GLOBAL_BLOCKS.len() - 1;
            GLOBAL_BLOCKS[last_ind].set_arr8_index(arr8name);
        }
    }
}

pub fn get_arr8type(arr8name: &str) -> Option<String> {
    unsafe {
        if ACTIVE_FN == "" {
            return None;
        }

        for global_blk in GLOBAL_BLOCKS.iter() {
            match global_blk.get_arr8type(arr8name) {
                Some(vtype) => {
                    return Some(vtype);
                }
                None => {}
            }
        }

        let last_ind = FN_BLOCKS.len() - 1;
        return FN_BLOCKS[last_ind].get_arr8type(arr8name);
    }
}

pub fn set_arr16_index(arr16name: &str) {
    unsafe {
        if ACTIVE_FN != "" {
            let last_ind = FN_BLOCKS.len() - 1;
            FN_BLOCKS[last_ind].set_arr16_index(arr16name);
        } else if ACTIVE_GLOBAL_BLK != "" {
            let last_ind = GLOBAL_BLOCKS.len() - 1;
            GLOBAL_BLOCKS[last_ind].set_arr16_index(arr16name);
        }
    }
}

pub fn get_arr16type(arr16name: &str) -> Option<String> {
    unsafe {
        if ACTIVE_FN == "" {
            return None;
        }

        for global_blk in GLOBAL_BLOCKS.iter() {
            match global_blk.get_arr16type(arr16name) {
                Some(vtype) => {
                    return Some(vtype);
                }
                None => {}
            }
        }

        let last_ind = FN_BLOCKS.len() - 1;
        return FN_BLOCKS[last_ind].get_arr16type(arr16name);
    }
}

pub fn set_str8_index(str8name: &str) {
    unsafe {
        if ACTIVE_FN != "" {
            let last_ind = FN_BLOCKS.len() - 1;
            FN_BLOCKS[last_ind].set_str8_index(str8name);
        } else if ACTIVE_GLOBAL_BLK != "" {
            let last_ind = GLOBAL_BLOCKS.len() - 1;
            GLOBAL_BLOCKS[last_ind].set_str8_index(str8name);
        }
    }
}

pub fn set_str16_index(str16name: &str) {
    unsafe {
        if ACTIVE_FN != "" {
            let last_ind = FN_BLOCKS.len() - 1;
            FN_BLOCKS[last_ind].set_str16_index(str16name);
        } else if ACTIVE_GLOBAL_BLK != "" {
            let last_ind = GLOBAL_BLOCKS.len() - 1;
            GLOBAL_BLOCKS[last_ind].set_str16_index(str16name);
        }
    }
}

pub fn set_slice16_index(slice_name: &str) {
    unsafe {
        if ACTIVE_FN != "" {
            let last_ind = FN_BLOCKS.len() - 1;
            FN_BLOCKS[last_ind].set_slice16_index(slice_name);
        } else if ACTIVE_GLOBAL_BLK != "" {
            let last_ind = GLOBAL_BLOCKS.len() - 1;
            GLOBAL_BLOCKS[last_ind].set_slice16_index(slice_name);
        }
    }
}

pub fn set_var_index(varname: &str) {
    unsafe {
        if ACTIVE_FN != "" {
            let last_ind = FN_BLOCKS.len() - 1;
            FN_BLOCKS[last_ind].set_var_index(varname);
        } else if ACTIVE_GLOBAL_BLK != "" {
            let last_ind = GLOBAL_BLOCKS.len() - 1;
            GLOBAL_BLOCKS[last_ind].set_var_index(varname);
        }
    }
}

pub fn get_vartype(varname: &str) -> Option<String> {
    unsafe {
        for global_blk in GLOBAL_BLOCKS.iter() {
            match global_blk.get_vartype(varname) {
                Some(vtype) => {
                    return Some(vtype);
                }
                None => {}
            }

            for arr8name in &global_blk.arr8_names {
                if varname == arr8name {
                    return Some("arr8".to_string());
                }
            }
            for arr16name in &global_blk.arr16_names {
                if varname == arr16name {
                    return Some("arr16".to_string());
                }
            }

            for str8name in &global_blk.str8_names {
                if varname == str8name {
                    return Some("str8".to_string());
                }
            }
            for str16name in &global_blk.str16_names {
                if varname == str16name {
                    return Some("str16".to_string());
                }
            }

            for slice16name in &global_blk.slice16_names {
                if varname == slice16name {
                    return Some("slice16".to_string());
                }
            }
        }

        for fn_blk in FN_BLOCKS.iter() {
            match fn_blk.get_vartype(varname) {
                Some(vtype) => {
                    return Some(vtype);
                }
                None => {}
            }

            for arr8name in &fn_blk.arr8_names {
                if varname == arr8name {
                    return Some("arr8".to_string());
                }
            }
            for arr16name in &fn_blk.arr16_names {
                if varname == arr16name {
                    return Some("arr16".to_string());
                }
            }

            for str8name in &fn_blk.str8_names {
                if varname == str8name {
                    return Some("str8".to_string());
                }
            }
            for str16name in &fn_blk.str16_names {
                if varname == str16name {
                    return Some("str16".to_string());
                }
            }

            for slice16name in &fn_blk.slice16_names {
                if varname == slice16name {
                    return Some("slice16".to_string());
                }
            }
        }
        return None;
    }
}

pub fn get_fullname_any(varname: &str) -> Option<String> {
    unsafe {
        for global_blk in GLOBAL_BLOCKS.iter() {
            match global_blk.get_fullname_any(varname) {
                Some(res) => return Some(res.to_string()),
                None => {}
            }
        }

        for fn_blk in FN_BLOCKS.iter() {
            match fn_blk.get_fullname_any(varname) {
                Some(res) => return Some(res.to_string()),
                None => {}
            }
        }
        return None;
    }
}

pub fn get_vartype_any(varname: &str) -> Option<String> {
    unsafe {
        for global_blk in GLOBAL_BLOCKS.iter() {
            match global_blk.get_vartype_any(varname) {
                Some(vtype) => {
                    return Some(vtype);
                }
                None => {}
            }
        }

        for fn_blk in FN_BLOCKS.iter() {
            match fn_blk.get_vartype_any(varname) {
                Some(vtype) => {
                    return Some(vtype);
                }
                None => {}
            }
        }
        return None;
    }
}

pub fn get_basetype_any(varname: &str) -> Option<String> {
    unsafe {
        for global_blk in GLOBAL_BLOCKS.iter() {
            match global_blk.get_basetype_any(varname) {
                Some(vtype) => {
                    return Some(vtype);
                }
                None => {}
            }
        }

        for fn_blk in FN_BLOCKS.iter() {
            match fn_blk.get_basetype_any(varname) {
                Some(vtype) => {
                    return Some(vtype);
                }
                None => {}
            }
        }
        return None;
    }
}

// pub fn ifblocks_show() {
//     unsafe {
//         let last_ind = FN_BLOCKS.len() - 1;
//         FN_BLOCKS[last_ind].ifblocks_show();
//     }
// }

pub fn ifblocks_push(ifblk: &str) {
    unsafe {
        let last_ind = FN_BLOCKS.len() - 1;
        FN_BLOCKS[last_ind].ifblocks_push(ifblk);
    }
}

pub fn ifblocks_peek() -> Option<String> {
    unsafe {
        let last_ind = FN_BLOCKS.len() - 1;
        return FN_BLOCKS[last_ind].ifblocks_peek();
    }
}

pub fn ifblocks_pop() -> Option<String> {
    unsafe {
        let last_ind = FN_BLOCKS.len() - 1;
        return FN_BLOCKS[last_ind].ifblocks_pop();
    }
}

pub fn ifblock_has_else(ifblk: &str) -> bool {
    unsafe {
        let last_ind = FN_BLOCKS.len() - 1;
        return FN_BLOCKS[last_ind].ifblock_has_else(ifblk);
    }
}

pub fn ifblock_set_else(ifblk: &str) {
    unsafe {
        let last_ind = FN_BLOCKS.len() - 1;
        FN_BLOCKS[last_ind].ifblock_set_else(ifblk);
    }
}

pub fn loopblocks_push(loopblk: &str) {
    unsafe {
        let last_ind = FN_BLOCKS.len() - 1;
        FN_BLOCKS[last_ind].loopblocks_push(loopblk);
    }
}

pub fn loopblocks_peek() -> Option<String> {
    unsafe {
        let last_ind = FN_BLOCKS.len() - 1;
        return FN_BLOCKS[last_ind].loopblocks_peek();
    }
}

pub fn loopblocks_pop() -> Option<String> {
    unsafe {
        let last_ind = FN_BLOCKS.len() - 1;
        return FN_BLOCKS[last_ind].loopblocks_pop();
    }
}

pub fn arr8types_append(arr8type: &str) {
    unsafe {
        if ACTIVE_FN != "" {
            let last_ind = FN_BLOCKS.len() - 1;
            FN_BLOCKS[last_ind].arr8types_append(arr8type);
        } else if ACTIVE_GLOBAL_BLK != "" {
            let last_ind = GLOBAL_BLOCKS.len() - 1;
            GLOBAL_BLOCKS[last_ind].arr8types_append(arr8type);
        }
    }
}

pub fn arr8names_append(arr8name: &str) {
    unsafe {
        if ACTIVE_FN != "" {
            let last_ind = FN_BLOCKS.len() - 1;
            FN_BLOCKS[last_ind].arr8names_append(arr8name);
        } else if ACTIVE_GLOBAL_BLK != "" {
            let last_ind = GLOBAL_BLOCKS.len() - 1;
            GLOBAL_BLOCKS[last_ind].arr8names_append(arr8name);
        }
    }
}

pub fn arr8values_append(value: Vec<u8>) {
    unsafe {
        if ACTIVE_FN != "" {
            let last_ind = FN_BLOCKS.len() - 1;
            FN_BLOCKS[last_ind].arr8values_append(value);
        } else if ACTIVE_GLOBAL_BLK != "" {
            let last_ind = GLOBAL_BLOCKS.len() - 1;
            GLOBAL_BLOCKS[last_ind].arr8values_append(value);
        }
    }
}

pub fn arr8len0_append(value: u8) {
    unsafe {
        if ACTIVE_FN != "" {
            let last_ind = FN_BLOCKS.len() - 1;
            FN_BLOCKS[last_ind].arr8len0_append(value);
        } else if ACTIVE_GLOBAL_BLK != "" {
            let last_ind = GLOBAL_BLOCKS.len() - 1;
            GLOBAL_BLOCKS[last_ind].arr8len0_append(value);
        }
    }
}

pub fn arr16types_append(arr16type: &str) {
    unsafe {
        if ACTIVE_FN != "" {
            let last_ind = FN_BLOCKS.len() - 1;
            FN_BLOCKS[last_ind].arr16types_append(arr16type);
        } else if ACTIVE_GLOBAL_BLK != "" {
            let last_ind = GLOBAL_BLOCKS.len() - 1;
            GLOBAL_BLOCKS[last_ind].arr16types_append(arr16type);
        }
    }
}

pub fn arr16names_append(arr16name: &str) {
    unsafe {
        if ACTIVE_FN != "" {
            let last_ind = FN_BLOCKS.len() - 1;
            FN_BLOCKS[last_ind].arr16names_append(arr16name);
        } else if ACTIVE_GLOBAL_BLK != "" {
            let last_ind = GLOBAL_BLOCKS.len() - 1;
            GLOBAL_BLOCKS[last_ind].arr16names_append(arr16name);
        }
    }
}

pub fn arr16values_append(value: Vec<u8>) {
    unsafe {
        if ACTIVE_FN != "" {
            let last_ind = FN_BLOCKS.len() - 1;
            FN_BLOCKS[last_ind].arr16values_append(value);
        } else if ACTIVE_GLOBAL_BLK != "" {
            let last_ind = GLOBAL_BLOCKS.len() - 1;
            GLOBAL_BLOCKS[last_ind].arr16values_append(value);
        }
    }
}

pub fn arr16len0_append(value: u16) {
    unsafe {
        if ACTIVE_FN != "" {
            let last_ind = FN_BLOCKS.len() - 1;
            FN_BLOCKS[last_ind].arr16len0_append(value);
        } else if ACTIVE_GLOBAL_BLK != "" {
            let last_ind = GLOBAL_BLOCKS.len() - 1;
            GLOBAL_BLOCKS[last_ind].arr16len0_append(value);
        }
    }
}

pub fn str8names_append(str8name: &str) {
    unsafe {
        if ACTIVE_FN != "" {
            let last_ind = FN_BLOCKS.len() - 1;
            FN_BLOCKS[last_ind].str8names_append(str8name);
        } else if ACTIVE_GLOBAL_BLK != "" {
            let last_ind = GLOBAL_BLOCKS.len() - 1;
            GLOBAL_BLOCKS[last_ind].str8names_append(str8name);
        }
    }
}

pub fn str8values_append(value: Vec<u8>) {
    unsafe {
        if ACTIVE_FN != "" {
            let last_ind = FN_BLOCKS.len() - 1;
            FN_BLOCKS[last_ind].str8values_append(value);
        } else if ACTIVE_GLOBAL_BLK != "" {
            let last_ind = GLOBAL_BLOCKS.len() - 1;
            GLOBAL_BLOCKS[last_ind].str8values_append(value);
        }
    }
}

pub fn str8len0_append(value: u8) {
    unsafe {
        if ACTIVE_FN != "" {
            let last_ind = FN_BLOCKS.len() - 1;
            FN_BLOCKS[last_ind].str8len0_append(value);
        } else if ACTIVE_GLOBAL_BLK != "" {
            let last_ind = GLOBAL_BLOCKS.len() - 1;
            GLOBAL_BLOCKS[last_ind].str8len0_append(value);
        }
    }
}

pub fn get_str8_literal_varname(value: &Vec<u8>) -> Option<String> {
    unsafe {
        for fn_blk in FN_BLOCKS.iter() {
            for (ind, var_values) in fn_blk.var_values.iter().enumerate() {
                if value == var_values {
                    let varname: String = fn_blk.var_names[ind].clone();
                    if varname.starts_with("str8_0x") {
                        return Some(varname);
                    }
                }
            }
        }
    }
    return None;
}

pub fn get_str16_literal_varname(value: &Vec<u8>) -> Option<String> {
    unsafe {
        for fn_blk in FN_BLOCKS.iter() {
            for (ind, var_values) in fn_blk.var_values.iter().enumerate() {
                if value == var_values {
                    let varname: String = fn_blk.var_names[ind].clone();
                    if varname.starts_with("str16_0x") {
                        return Some(varname);
                    }
                }
            }
        }
    }
    return None;
}

pub fn str16names_append(str16name: &str) {
    unsafe {
        if ACTIVE_FN != "" {
            let last_ind = FN_BLOCKS.len() - 1;
            FN_BLOCKS[last_ind].str16names_append(str16name);
        } else if ACTIVE_GLOBAL_BLK != "" {
            let last_ind = GLOBAL_BLOCKS.len() - 1;
            GLOBAL_BLOCKS[last_ind].str16names_append(str16name);
        }
    }
}

pub fn str16values_append(value: Vec<u8>) {
    unsafe {
        if ACTIVE_FN != "" {
            let last_ind = FN_BLOCKS.len() - 1;
            FN_BLOCKS[last_ind].str16values_append(value);
        } else if ACTIVE_GLOBAL_BLK != "" {
            let last_ind = GLOBAL_BLOCKS.len() - 1;
            GLOBAL_BLOCKS[last_ind].str16values_append(value);
        }
    }
}

pub fn str16len0_append(value: u16) {
    unsafe {
        if ACTIVE_FN != "" {
            let last_ind = FN_BLOCKS.len() - 1;
            FN_BLOCKS[last_ind].str16len0_append(value);
        } else if ACTIVE_GLOBAL_BLK != "" {
            let last_ind = GLOBAL_BLOCKS.len() - 1;
            GLOBAL_BLOCKS[last_ind].str16len0_append(value);
        }
    }
}

pub fn slice16names_append(slice_name: &str) {
    unsafe {
        if ACTIVE_FN != "" {
            let last_ind = FN_BLOCKS.len() - 1;
            FN_BLOCKS[last_ind].slice16names_append(slice_name);
        } else if ACTIVE_GLOBAL_BLK != "" {
            let last_ind = GLOBAL_BLOCKS.len() - 1;
            GLOBAL_BLOCKS[last_ind].slice16names_append(slice_name);
        }
    }
}

pub fn slice16types_append(slice_type: &str) {
    unsafe {
        if ACTIVE_FN != "" {
            let last_ind = FN_BLOCKS.len() - 1;
            FN_BLOCKS[last_ind].slice16types_append(slice_type);
        } else if ACTIVE_GLOBAL_BLK != "" {
            let last_ind = GLOBAL_BLOCKS.len() - 1;
            GLOBAL_BLOCKS[last_ind].slice16types_append(slice_type);
        }
    }
}

pub fn vartypes_append(vartype: &str) {
    unsafe {
        if ACTIVE_FN != "" {
            let last_ind = FN_BLOCKS.len() - 1;
            FN_BLOCKS[last_ind].vartypes_append(vartype);
        } else if ACTIVE_GLOBAL_BLK != "" {
            let last_ind = GLOBAL_BLOCKS.len() - 1;
            GLOBAL_BLOCKS[last_ind].vartypes_append(vartype);
        }
    }
}

pub fn varnames_append(varname: &str) {
    unsafe {
        if ACTIVE_FN != "" {
            let last_ind = FN_BLOCKS.len() - 1;
            FN_BLOCKS[last_ind].varnames_append(varname);
        } else if ACTIVE_GLOBAL_BLK != "" {
            let last_ind = GLOBAL_BLOCKS.len() - 1;
            GLOBAL_BLOCKS[last_ind].varnames_append(varname);
        }
    }
}

pub fn varvalues_append(value: Vec<u8>) {
    unsafe {
        if ACTIVE_FN != "" {
            let last_ind = FN_BLOCKS.len() - 1;
            FN_BLOCKS[last_ind].varvalues_append(value);
        } else if ACTIVE_GLOBAL_BLK != "" {
            let last_ind = GLOBAL_BLOCKS.len() - 1;
            GLOBAL_BLOCKS[last_ind].varvalues_append(value);
        }
    }
}

pub fn mainfn_append(ln: &str) {
    unsafe {
        if ACTIVE_FN != "" {
            let last_ind = FN_BLOCKS.len() - 1;
            FN_BLOCKS[last_ind].lines_main_append(ln);
        } else if ACTIVE_GLOBAL_BLK != "" {
            let last_ind = GLOBAL_BLOCKS.len() - 1;
            GLOBAL_BLOCKS[last_ind].lines_main_append(ln);
        }
    }
}

pub fn builtin_append(ln: &str) {
    unsafe {
        LINES_BUILTIN_FNS.push(ln.to_string());
    }
}

pub fn init_append(ln: &str) {
    unsafe {
        LINES_INIT_FN.push(ln.to_string());
    }
}

fn write_platform_boilerplate(outfile: &mut File) {
    //------------------------------------------------------------------------//
    // Write out platform specific boilerplate lines.                         //
    //------------------------------------------------------------------------//
    unsafe {
        for ln in LINES_PLATFORM_BP.iter() {
            writeln!(outfile, "{}", ln).unwrap();
        }
    }
}

fn write_variable_defs(outfile: &mut File) {
    //------------------------------------------------------------------------//
    // Write out the contents of the variable definitions.                    //
    //------------------------------------------------------------------------//
    unsafe {
        for global_blk in GLOBAL_BLOCKS.iter() {
            for ln in global_blk.lines_vardefs.iter() {
                LINES_VARIABLE_DEFS.push(ln.to_string());
            }
        }

        for fn_blk in FN_BLOCKS.iter() {
            for ln in fn_blk.lines_vardefs.iter() {
                LINES_VARIABLE_DEFS.push(ln.to_string());
            }
        }

        if LINES_VARIABLE_DEFS.len() == 0 {
            LINES_VARIABLE_DEFS.push("".to_string());
        }

        LINES_VARIABLE_DEFS.insert(
            0,
            ";--------------------------------------------------------;".to_string(),
        );
        LINES_VARIABLE_DEFS.insert(
            1,
            "; VARIABLE DEFINITIONS                                   ;".to_string(),
        );
        LINES_VARIABLE_DEFS.insert(
            2,
            ";--------------------------------------------------------;".to_string(),
        );

        for ln in LINES_VARIABLE_DEFS.iter() {
            writeln!(outfile, "{}", ln).unwrap();
        }
    }
}

fn write_init_fn(outfile: &mut File) {
    //------------------------------------------------------------------------//
    // Write out the contents of the initilization function.                  //
    //------------------------------------------------------------------------//
    unsafe {
        for fn_blk in FN_BLOCKS.iter() {
            for ln in fn_blk.lines_ptr_init.iter() {
                LINES_INIT_FN.push(ln.to_string());
            }
        }

        if LINES_INIT_FN.len() == 0 {
            return;
        }

        LINES_INIT_FN.insert(
            0,
            ";--------------------------------------------------------;".to_string(),
        );
        LINES_INIT_FN.insert(
            1,
            "; INIT FUNCTION                                          ;".to_string(),
        );
        LINES_INIT_FN.insert(
            2,
            ";--------------------------------------------------------;".to_string(),
        );
        LINES_INIT_FN.insert(3, "fn__init: ".to_string());

        LINES_INIT_FN.push("   rts".to_string());
        LINES_INIT_FN.push("".to_string());

        for ln in LINES_INIT_FN.iter() {
            writeln!(outfile, "{}", ln).unwrap();
        }
        HAS_INIT_FN = true;
    }
}

fn write_builtin_fns(mut outfile: &File) {
    //------------------------------------------------------------------------//
    // Write out the builtin (standard) functions.                            //
    //------------------------------------------------------------------------//
    unsafe {
        if LINES_BUILTIN_FNS.len() == 0 {
            LINES_BUILTIN_FNS.push("".to_string());
        }

        LINES_BUILTIN_FNS.insert(
            0,
            ";--------------------------------------------------------;".to_string(),
        );
        LINES_BUILTIN_FNS.insert(
            1,
            "; BUILT-IN FUNCTIONS                                     ;".to_string(),
        );
        LINES_BUILTIN_FNS.insert(
            2,
            ";--------------------------------------------------------;".to_string(),
        );

        for ln in LINES_BUILTIN_FNS.iter() {
            writeln!(&mut outfile, "{}", ln).unwrap();
        }
    }
}

pub fn write() -> bool {
    let outp_fname: String;
    unsafe {
        if OUTPUT_FILENAME.len() > 0 {
            outp_fname = OUTPUT_FILENAME.to_string();
        } else {
            errmsg_nofile(&format!("OUTPUT_FILENAME not set before writing output."));
            return true;
        }
    }
    let mut outfile = File::create(&outp_fname).unwrap();

    write_platform_boilerplate(&mut outfile);
    write_variable_defs(&mut outfile);
    write_builtin_fns(&mut outfile);
    write_init_fn(&mut outfile);

    unsafe {
        for fn_blk in &mut FN_BLOCKS {
            if fn_blk.fn_name == "" {
                continue;
            }
            fn_blk.write_output(&mut outfile);
        }
    }

    return false;
}

fn process_vardefs() -> bool {
    //------------------------------------------------------------------------//
    // Write out platform specific boilerplate lines.                         //
    //------------------------------------------------------------------------//
    unsafe {
        for global_blk in GLOBAL_BLOCKS.iter_mut() {
            if global_blk.process_vardefs() {
                return true;
            }
        }

        for fn_blk in FN_BLOCKS.iter_mut() {
            if fn_blk.process_vardefs() {
                return true;
            }
        }
    }
    return false;
}

pub fn process() -> bool {
    return process_vardefs();
}
