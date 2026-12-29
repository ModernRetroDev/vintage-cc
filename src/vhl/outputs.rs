#![allow(static_mut_refs)]

use std::fs::File;
use std::io::Write;

use crate::vhl::builtins;
use crate::vhl::errmsg::errmsg;
use crate::vhl::errmsg::errmsg_nofile;
use crate::vhl::errmsg::warnmsg;
use crate::vhl::errmsg::warnmsg_srcfile;
use crate::vhl::errmsg::VError;

use crate::vhl::binding;
use crate::vhl::binding::Binding;
use crate::vhl::binding::BindingState;

pub struct FnArg {
    pub arg_pos: u8,
    pub arg_name: String,
    pub arg_type: String,
    pub arg_mutable: bool,
    pub slice_of: String,
}

pub fn new_fn_arg(apos: u8, aname: &str, atype: &str, mutable: bool) -> FnArg {
    return FnArg {
        arg_pos: apos,
        arg_name: aname.to_string(),
        arg_type: atype.to_string(),
        arg_mutable: mutable,
        slice_of: "".to_string(),
    };
}

struct DefBlock {
    blk_name: String,
    def_names: Vec<String>,
    def_values: Vec<String>,
}

fn new_def_block(defblk_name: &str) -> DefBlock {
    return DefBlock {
        blk_name: defblk_name.to_string(),
        def_names: Vec::new(),
        def_values: Vec::new(),
    };
}

impl DefBlock {
    pub fn defblk_push(&mut self, defname: &str, defvalue: &str) {
        self.def_names.push(defname.to_string());
        self.def_values.push(defvalue.to_string());
    }
}

struct GlobalBlock {
    _global_def_ln_no: u64,
    blk_name: String,
    source_name: String,
    module_name: Option<String>,
    bindings: Vec<Binding>,
    //
    lines_vardecls: Vec<String>,
    lines_vardefs: Vec<String>,
}

fn new_global_block(globalblk_name: &str, def_ln_no: u64) -> GlobalBlock {
    return GlobalBlock {
        _global_def_ln_no: def_ln_no,
        blk_name: globalblk_name.to_string(),
        source_name: get_source_filename(),
        module_name: None,
        bindings: Vec::new(),
        //
        lines_vardecls: Vec::new(),
        lines_vardefs: Vec::new(),
    };
}

impl GlobalBlock {
    pub fn push_var_bind_event(
        &mut self,
        varname: &str,
        esrcfile: &str,
        eln_no: u64,
        etype: &str,
    ) -> bool {
        let vname: &str;

        if varname.starts_with("_temp_") {
            return true;
        } else if varname.starts_with("_loop_ctr_") {
            return true;
        } else if varname.contains("[") {
            let stop = varname.find("[").unwrap();
            vname = &varname[..stop];
        } else {
            vname = varname;
        }

        for bind in &mut self.bindings {
            if vname == &bind.GetName() {
                bind.PushEvent(esrcfile, eln_no, etype);
                return false;
            }
        }
        return true;
    }

    fn get_vartype(&self, vname: &str) -> Option<String> {
        for binding in &self.bindings {
            if binding.GetName() == vname {
                return Some(binding.GetVartype());
            }
        }
        return None;
    }

    fn get_is_mutable(&self, vname: &str) -> Option<bool> {
        for binding in &self.bindings {
            if binding.GetName() == vname {
                return Some(binding.GetMutable());
            }
        }
        return None;
    }

    fn get_srcfile(&self, vname: &str) -> Option<String> {
        for binding in &self.bindings {
            if binding.GetName() == vname {
                return Some(self.source_name.clone());
            }
        }
        return None;
    }

    pub fn lines_vardecls_push(&mut self, decl_ln: &str) {
        self.lines_vardecls.push(decl_ln.to_string());
    }

    pub fn perform_checks(&self) -> bool {
        let had_error: bool = false;

        for bind in &self.bindings {
            let state: BindingState = bind.GetState(false);
            let varname: String = bind.GetName();
            let decl_ln: u64 = match bind.GetDeclLn() {
                Some(ln_no) => ln_no,
                None => {
                    errmsg_nofile(&format!("Unable to determine decl ln_no of `{}`.", varname));
                    return true;
                }
            };

            if !state.is_used {
                //------------------------------------------------------------//
                // Check for multiple assignments to immutable variables.     //
                //------------------------------------------------------------//
                let glob_block = self.blk_name.clone();
                let glob_srcfile = match get_global_srcfile(&glob_block, &varname) {
                    Some(f) => f,
                    None => {
                        errmsg_nofile(&format!(
                            "Unable to get srcfile for `{}::{}`.",
                            glob_block, varname
                        ));
                        return true;
                    }
                };
                warnmsg_srcfile(
                    &glob_srcfile,
                    decl_ln,
                    &format!("Global variable `{}::{}` is unused.", glob_block, varname),
                );
                //
            }
        }

        return had_error;
    }

    pub fn write_output(&self, outfile: &mut File) {
        //--------------------------------------------------------------------//
        // Write out the contents of the global block.                        //
        //--------------------------------------------------------------------//
        let mut out_lines: Vec<String> = Vec::new();

        match &self.module_name {
            Some(mod_name) => {
                out_lines.push(format!("global _m_{}__{}", mod_name, self.blk_name));
            }
            None => {
                out_lines.push(format!("global {}", self.blk_name));
            }
        }

        // Check if variable declaration lines need to be written
        let write_vardecl_lns: bool;

        if self.lines_vardecls.len() > 0 {
            write_vardecl_lns = true;
        } else {
            write_vardecl_lns = false;
        }

        if write_vardecl_lns {
            out_lines.push("    # vardecl lines".to_string());

            if self.blk_name == "_" {
                unsafe {
                    for ln in HIDDEN_GLOBALS.iter() {
                        out_lines.push(ln.to_string());
                    }
                }
            }

            for ln in self.lines_vardecls.iter() {
                out_lines.push(ln.to_string());
            }
            out_lines.push("".to_string());
        }

        // Check if variable definition lines need to be written
        let write_vardef_lns: bool;

        if self.lines_vardefs.len() > 0 {
            write_vardef_lns = true;
        } else {
            write_vardef_lns = false;
        }

        if write_vardef_lns {
            out_lines.push("    # vardef lines".to_string());

            for ln in self.lines_vardefs.iter() {
                out_lines.push(ln.to_string());
            }
            out_lines.push("".to_string());
        }

        out_lines.push("endglobal".to_string());
        out_lines.push("".to_string());

        for ln in out_lines.iter() {
            writeln!(outfile, "{}", ln).unwrap();
        }
    }
}

struct FnBlock {
    fn_def_ln_no: u64,
    fn_name: String,
    source_name: String,
    module_name: Option<String>,
    //
    fn_args: Vec<FnArg>,
    fn_rets: Vec<FnArg>,
    fn_may_fail: bool, // fn marked as one which may fail: (i.e., `fn?`)
    fn_can_fail: bool, // fn contains a throw/fail-throw statement
    fn_can_term: bool, // fn can terminate code execution
    //
    bindings: Vec<Binding>,
    //
    fn_signed_stk_size: u8,
    fn_signed_stk_elem_size: u8,
    fn_stk_size: u8,
    fn_stk_elem_size: u8,
    fn_blktype_levels: Vec<String>,
    //
    fn_unique_ptrs: Vec<String>,
    fn_unique_ptrs_stk: Vec<String>,
    fn_unique_ptrs_len: u8,
    //
    fn_loop_ctr_types: Vec<String>,
    fn_loop_ctr_len_u8: u8,
    fn_loop_ctr_len_u16: u8,
    //
    fn_has_cmpres: bool,
    fn_has_error: bool,
    fn_has_terminate: bool,
    fn_has_array_ptr: bool,
    fn_temp_types: Vec<String>,
    //
    nondef_lns_started: bool,
    lines_vardecls: Vec<String>,
    lines_vardefs: Vec<String>,
    lines_main: Vec<String>,
}

fn new_fn_block(fn_name: &str, def_ln_no: u64, may_fail: bool) -> FnBlock {
    return FnBlock {
        fn_def_ln_no: def_ln_no,
        fn_name: fn_name.to_string(),
        source_name: get_source_filename(),
        module_name: None,
        //
        fn_args: Vec::new(),
        fn_rets: Vec::new(),
        fn_may_fail: may_fail,
        fn_can_fail: false,
        fn_can_term: false,
        //
        bindings: Vec::new(),
        //
        fn_signed_stk_size: 0,
        fn_signed_stk_elem_size: 0,
        fn_stk_size: 0,
        fn_stk_elem_size: 0,
        fn_blktype_levels: Vec::new(),
        //
        fn_unique_ptrs: Vec::new(),
        fn_unique_ptrs_stk: Vec::new(),
        fn_unique_ptrs_len: 0,
        //
        fn_loop_ctr_types: Vec::new(),
        fn_loop_ctr_len_u8: 0,
        fn_loop_ctr_len_u16: 0,
        //
        fn_has_cmpres: false,
        fn_has_error: false,
        fn_has_terminate: false,
        fn_has_array_ptr: false,
        fn_temp_types: Vec::new(),
        //
        nondef_lns_started: false,
        lines_vardecls: Vec::new(),
        lines_vardefs: Vec::new(),
        lines_main: Vec::new(),
    };
}

impl FnBlock {
    pub fn mark_temptype_in_fn(&mut self, temptype: &str) {
        for oldtype in self.fn_temp_types.clone() {
            if oldtype == temptype {
                return;
            }
        }
        self.fn_temp_types.push(temptype.to_string());
    }

    fn varname_is_fn_arg(&self, vname: &str) -> bool {
        for fn_arg in &self.fn_args {
            if fn_arg.arg_name == vname {
                return true;
            }
        }
        return false;
    }

    fn varname_is_global_ref(&self, vname: &str) -> bool {
        let varname = match vname.contains("[") {
            true => {
                let stop = vname.find("[").unwrap();
                &vname[..stop]
            }
            false => vname,
        };

        for binding in &self.bindings {
            if binding.GetName() == varname {
                return binding.GetGlobalRef();
            }
        }
        return false;
    }

    fn get_global_blk_name_from_varname(&self, vname: &str) -> String {
        for binding in &self.bindings {
            if binding.GetName() == vname {
                match binding.GetGlobalBlkName() {
                    Some(n) => return n,
                    None => return "".to_string(),
                }
            }
        }
        return "".to_string();
    }

    pub fn get_error_in_fn(&self) -> bool {
        return self.fn_has_error;
    }

    fn get_fn_arg_vartype(&self, vname: &str) -> String {
        let mut vtype: String = "".to_string();

        for fn_arg in &self.fn_args {
            if fn_arg.arg_name == vname {
                vtype = fn_arg.arg_type.clone();
                break;
            }
        }
        return vtype;
    }

    fn get_fn_arg_varname(&self, arg_name: &str) -> String {
        let mut varname: String = "".to_string();

        for fn_arg in &self.fn_args {
            if fn_arg.arg_name == arg_name {
                varname = format!("_arg_{}__{}", fn_arg.arg_pos, arg_name);
            }
        }
        return varname;
    }

    fn get_fn_arg_is_mut(&self, vname: &str) -> bool {
        for fn_arg in &self.fn_args {
            if fn_arg.arg_name == vname {
                return fn_arg.arg_mutable;
            }
        }
        return false;
    }

    fn get_fn_arg_elems_are_mut(&self, vname: &str) -> bool {
        for fn_arg in &self.fn_args {
            if fn_arg.arg_name == vname {
                return fn_arg.arg_mutable;
            }
        }
        return false;
    }

    pub fn set_cmpres_in_fn(&mut self) {
        self.fn_has_cmpres = true;
    }

    pub fn set_error_in_fn(&mut self) {
        self.fn_has_error = true;
    }

    pub fn set_array_ptr_in_fn(&mut self) {
        self.fn_has_array_ptr = true;
    }

    pub fn update_fn_signed_stack(&mut self, stk_len: u8, elem_size: u8) {
        if self.fn_signed_stk_size < stk_len {
            self.fn_signed_stk_size = stk_len;
        }
        if self.fn_signed_stk_elem_size < elem_size {
            self.fn_signed_stk_elem_size = elem_size;
        }
    }

    pub fn update_fn_stack(&mut self, stk_len: u8, elem_size: u8) {
        if self.fn_stk_size < stk_len {
            self.fn_stk_size = stk_len;
        }
        if self.fn_stk_elem_size < elem_size {
            self.fn_stk_elem_size = elem_size;
        }
    }

    pub fn loop_ctr_types_push(&mut self, looptype: &str) -> bool {
        let mut u8_count: u8 = 0;
        let mut u16_count: u8 = 0;

        self.fn_loop_ctr_types.push(looptype.to_string());

        for ltype in &self.fn_loop_ctr_types {
            match &ltype[..] {
                "u8" => {
                    u8_count += 1;
                }
                "u16" => {
                    u16_count += 1;
                }
                _ => {
                    errmsg_nofile(&format!(
                        "loop_ctr_types_push(): unsupported type `{}`.",
                        ltype
                    ));
                    return true;
                }
            }
        }
        if u8_count > self.fn_loop_ctr_len_u8 {
            self.fn_loop_ctr_len_u8 = u8_count;
        }
        if u16_count > self.fn_loop_ctr_len_u16 {
            self.fn_loop_ctr_len_u16 = u16_count;
        }
        return false;
    }

    pub fn loop_ctr_types_pop(&mut self) -> Option<String> {
        if self.fn_loop_ctr_types.len() == 0 {
            return None;
        }
        let lastblk = self.fn_loop_ctr_types.pop().unwrap();

        return Some(lastblk);
    }

    pub fn get_loop_ctr_tempvar(&self) -> Option<String> {
        let loop_type_len = self.fn_loop_ctr_types.len();

        if loop_type_len == 0 {
            return None;
        }

        let final_loop_ctr_type = self.fn_loop_ctr_types[loop_type_len - 1].clone();

        match &final_loop_ctr_type[..] {
            "u8" => {
                return Some(format!("_loop_ctr_u8_{}", self.fn_loop_ctr_len_u8 - 1));
            }
            "u16" => {
                return Some(format!("_loop_ctr_u16_{}", self.fn_loop_ctr_len_u16 - 1));
            }
            _ => {
                return None;
            }
        }
    }

    pub fn get_unique_ptr_var(&mut self, basetype: &str) -> Option<String> {
        let next_uptr_no = self.fn_unique_ptrs_len;

        self.fn_unique_ptrs_len += 1;

        match basetype {
            "bool" => {
                let uptr: String = format!("_uptr_{}_{}", basetype, next_uptr_no);
                self.fn_unique_ptrs_stk.push(uptr.clone());
                self.fn_unique_ptrs
                    .push(format!("ptr__{} {}", basetype, uptr));
                return Some(uptr);
            }
            "char" => {
                let uptr: String = format!("_uptr_{}_{}", basetype, next_uptr_no);
                self.fn_unique_ptrs_stk.push(uptr.clone());
                self.fn_unique_ptrs
                    .push(format!("ptr__{} {}", basetype, uptr));
                return Some(uptr);
            }
            "i8" => {
                let uptr: String = format!("_uptr_{}_{}", basetype, next_uptr_no);
                self.fn_unique_ptrs_stk.push(uptr.clone());
                self.fn_unique_ptrs
                    .push(format!("ptr__{} {}", basetype, uptr));
                return Some(uptr);
            }
            "i16" => {
                let uptr: String = format!("_uptr_{}_{}", basetype, next_uptr_no);
                self.fn_unique_ptrs_stk.push(uptr.clone());
                self.fn_unique_ptrs
                    .push(format!("ptr__{} {}", basetype, uptr));
                return Some(uptr);
            }
            "i24" => {
                let uptr: String = format!("_uptr_{}_{}", basetype, next_uptr_no);
                self.fn_unique_ptrs_stk.push(uptr.clone());
                self.fn_unique_ptrs
                    .push(format!("ptr__{} {}", basetype, uptr));
                return Some(uptr);
            }
            "u8" => {
                let uptr: String = format!("_uptr_{}_{}", basetype, next_uptr_no);
                self.fn_unique_ptrs_stk.push(uptr.clone());
                self.fn_unique_ptrs
                    .push(format!("ptr__{} {}", basetype, uptr));
                return Some(uptr);
            }
            "u16" => {
                let uptr: String = format!("_uptr_{}_{}", basetype, next_uptr_no);
                self.fn_unique_ptrs_stk.push(uptr.clone());
                self.fn_unique_ptrs
                    .push(format!("ptr__{} {}", basetype, uptr));
                return Some(uptr);
            }
            "u24" => {
                let uptr: String = format!("_uptr_{}_{}", basetype, next_uptr_no);
                self.fn_unique_ptrs_stk.push(uptr.clone());
                self.fn_unique_ptrs
                    .push(format!("ptr__{} {}", basetype, uptr));
                return Some(uptr);
            }
            _ => {
                return None;
            }
        }
    }

    pub fn set_fn_args(&mut self, fn_args: Vec<FnArg>) {
        self.fn_args = fn_args;
    }

    pub fn set_fn_rets(&mut self, fn_rets: Vec<FnArg>) {
        self.fn_rets = fn_rets;
    }

    pub fn get_vartype(&self, varname: &str) -> Option<String> {
        let vname: &str;

        if varname.starts_with("_temp_") {
            return Some(varname[6..].to_string());
        } else if varname.starts_with("_loop_ctr_") {
            let remaining: String = varname[10..].to_string();
            let index = remaining.find("_").unwrap();
            let basetype = remaining[..index].to_string();
            return Some(basetype);
            //
        } else if varname.contains("[") {
            let stop = varname.find("[").unwrap();
            vname = &varname[..stop];
        } else {
            vname = varname;
        }

        if self.varname_is_fn_arg(vname) {
            return Some(self.get_fn_arg_vartype(vname).to_string());
        }

        for bind in &self.bindings {
            if vname == bind.GetName() {
                return Some(bind.GetVartype());
            }
        }
        return None;
    }

    pub fn get_var_elems_are_mut(&self, varname: &str) -> Option<bool> {
        let vname: &str;

        if varname.starts_with("_temp_") {
            return Some(false);
        } else if varname.starts_with("_loop_ctr_") {
            return Some(false);
        } else if varname.contains("[") {
            let stop = varname.find("[").unwrap();
            vname = &varname[..stop];
        } else {
            vname = varname;
        }

        if self.varname_is_fn_arg(vname) {
            return Some(self.get_fn_arg_elems_are_mut(vname));
        }

        for bind in &self.bindings {
            if vname == bind.GetName() {
                return Some(bind.GetMutableElems());
            }
        }
        return None;
    }

    pub fn get_var_is_mut(&self, varname: &str) -> Option<bool> {
        let vname: &str;

        if varname.starts_with("_temp_") {
            return Some(true);
        } else if varname.starts_with("_loop_ctr_") {
            return Some(true);
        } else if varname.contains("[") {
            let stop = varname.find("[").unwrap();
            vname = &varname[..stop];
        } else {
            vname = varname;
        }

        if self.varname_is_fn_arg(vname) {
            return Some(self.get_fn_arg_is_mut(vname));
        }

        for bind in &self.bindings {
            if vname == bind.GetName() {
                return Some(bind.GetMutable());
            }
        }
        return None;
    }

    pub fn get_var_state(&self, varname: &str) -> Option<BindingState> {
        let vname: &str;

        if varname.starts_with("_temp_") {
            return None;
        } else if varname.starts_with("_loop_ctr_") {
            return None;
        } else if varname.contains("[") {
            let stop = varname.find("[").unwrap();
            vname = &varname[..stop];
        } else {
            vname = varname;
        }

        for bind in &self.bindings {
            if vname == bind.GetName() {
                return Some(bind.GetState(false));
            }
        }
        return None;
    }

    // pub fn print_var_history(&self, varname: &str) {
    //     let vname: &str;

    //     if varname.starts_with("_temp_") {
    //         return;
    //     } else if varname.starts_with("_loop_ctr_") {
    //         return;
    //     } else if varname.contains("[") {
    //         let stop = varname.find("[").unwrap();
    //         vname = &varname[..stop];
    //     } else {
    //         vname = varname;
    //     }

    //     if self.varname_is_fn_arg(vname) {
    //         return;
    //     }

    //     for bind in &self.bindings {
    //         if vname == bind.GetName() {
    //             bind.PrintHistory();
    //             return
    //         }
    //     }
    // }

    pub fn get_slice_origin_var(&self, varname: &str) -> String {
        for bind in &self.bindings {
            if bind.GetName() == varname {
                let sliceof: String = bind.GetState(false).slice_of.clone();
                if sliceof == "" {
                    return varname.to_string();
                }

                return self.get_slice_origin_var(&sliceof);
            }
        }
        return "".to_string();
    }

    pub fn get_slices_of_var_bind(&mut self, varname: &str) -> Vec<String> {
        let vname: &str;
        let mut slices_of_var: Vec<String> = vec![];

        if varname.starts_with("_temp_") {
            return slices_of_var;
        } else if varname.starts_with("_loop_ctr_") {
            return slices_of_var;
        } else if varname.contains("[") {
            let stop = varname.find("[").unwrap();
            vname = &varname[..stop];
        } else {
            vname = varname;
        }

        for bind in &mut self.bindings {
            if vname == &bind.GetState(false).slice_of {
                slices_of_var.push(bind.GetName());
            }
        }
        return slices_of_var;
    }

    pub fn push_var_bind_event(
        &mut self,
        varname: &str,
        esrcfile: &str,
        eln_no: u64,
        etype: &str,
    ) -> bool {
        let vname: &str;

        if varname.starts_with("_temp_") {
            return true;
        } else if varname.starts_with("_loop_ctr_") {
            return true;
        } else if varname.contains("[") {
            let stop = varname.find("[").unwrap();
            vname = &varname[..stop];
        } else {
            vname = varname;
        }

        for bind in &mut self.bindings {
            if vname == &bind.GetName() {
                bind.PushEvent(esrcfile, eln_no, etype);
                return false;
            }
        }
        return true;
    }

    pub fn push_bind_event(&mut self, esrcfile: &str, eln_no: u64, etype: &str) {
        for bind in &mut self.bindings {
            bind.PushEvent(esrcfile, eln_no, etype);
        }
    }

    pub fn blktypes_push(&mut self, blktype: &str) {
        self.fn_blktype_levels.push(blktype.to_string());
    }

    pub fn blktypes_peek(&mut self) -> Option<String> {
        if self.fn_blktype_levels.len() == 0 {
            return None;
        }
        let lastblk = self.fn_blktype_levels.pop().unwrap();
        self.fn_blktype_levels.push(lastblk.to_string());

        return Some(lastblk);
    }

    pub fn blktypes_pop(&mut self) -> Option<String> {
        if self.fn_blktype_levels.len() == 0 {
            return None;
        }
        let lastblk = self.fn_blktype_levels.pop().unwrap();

        return Some(lastblk);
    }

    pub fn blktypes_has_loop(&self) -> bool {
        if self.fn_blktype_levels.len() == 0 {
            return false;
        }
        for blktype in &self.fn_blktype_levels {
            if blktype == "loop" {
                return true;
            } else if blktype.starts_with("loop:") {
                return true;
            } else if blktype.starts_with("lockloop;") {
                return true;
            }
        }
        return false;
    }

    pub fn blktypes_has_named_loop(&self, loopname: &str) -> bool {
        let blksrc_name: String = format!("loop:{}", loopname);
        if self.fn_blktype_levels.len() == 0 {
            return false;
        }
        for blktype in &self.fn_blktype_levels {
            if blktype == &blksrc_name {
                return true;
            }
            //----------------------------------------------------------------//
            // A labeled locking for-loop registers as                        //
            // `lockloop;<var>:<label>` (process_for.rs); the segment         //
            // after the `:` is that loop's label.                            //
            //----------------------------------------------------------------//
            if let Some(rest) = blktype.strip_prefix("lockloop;") {
                if let Some((_lockvar, lbl)) = rest.split_once(':') {
                    if lbl == loopname {
                        return true;
                    }
                }
            }
        }
        return false;
    }

    pub fn lines_vardecls_push(&mut self, decl_ln: &str) {
        self.lines_vardecls.push(decl_ln.to_string());
    }

    pub fn lines_vardef_push(&mut self, def_ln: &str) {
        self.lines_vardefs.push(def_ln.to_string());
    }

    pub fn lines_main_push(&mut self, main_ln: &str) {
        self.lines_main.push(main_ln.to_string());
    }

    pub fn perform_checks(&self) -> bool {
        let mut had_error: bool = false;

        if self.fn_may_fail != self.fn_can_fail {
            _ = errmsg(
                self.fn_def_ln_no,
                &format!(
                    "Function `{}` can't fail; define using `fn` instead of `fn?`.",
                    self.fn_name
                ),
            );
            had_error = true;
        }

        for bind in &self.bindings {
            // bind.PrintHistory();

            let state: BindingState = bind.GetState(false);
            let varname: String = bind.GetName();
            let var_is_mut: bool = self.get_var_is_mut(&varname).unwrap();
            let is_global_ref: bool = self.varname_is_global_ref(&varname);
            let decl_ln: u64 = match bind.GetDeclLn() {
                Some(ln_no) => ln_no,
                None => {
                    errmsg_nofile(&format!("Unable to determine decl ln_no of `{}`.", varname));
                    return true;
                }
            };

            let mut bindtype = match self.varname_is_fn_arg(&varname) {
                true => "Fn Arg".to_string(),
                false => "Variable".to_string(),
            };

            if is_global_ref {
                bindtype = "Global reference".to_string();
            }

            //----------------------------------------------------------------//
            // Check for multiple assignments to immutable variables.         //
            //----------------------------------------------------------------//
            if state.multi_def && !var_is_mut {
                _ = errmsg(
                    decl_ln,
                    &format!(
                        "Immutable {} `{}` has its value reassigned.",
                        bindtype, varname
                    ),
                );
                had_error = true;
            }

            if !state.is_used {
                //------------------------------------------------------------//
                // Check for multiple assignments to immutable variables.     //
                //------------------------------------------------------------//
                if is_global_ref {
                    if !bind.GetState(false).multi_def {
                        warnmsg(decl_ln, &format!("{} `{}` is unused.", bindtype, varname));
                    }
                } else {
                    warnmsg(decl_ln, &format!("{} `{}` is unused.", bindtype, varname));
                }
                //
            } else if var_is_mut && !state.defined && !state.maybe_def && !state.loop_def {
                //----------------------------------------------------------------//
                // Check for mutable variables that are only assigned to once.    //
                //----------------------------------------------------------------//
                warnmsg(
                    decl_ln,
                    &format!(
                        "{} `{}` is mutable, but is never assigned to.",
                        bindtype, varname
                    ),
                );
                //
            } else if var_is_mut && !state.multi_def {
                if bindtype == "Variable" {
                    warnmsg(
                        decl_ln,
                        &format!(
                            "{} `{}` is mutable, but is only assigned to once.",
                            bindtype, varname
                        ),
                    );
                    //
                } else if bindtype == "Fn Arg" {
                    warnmsg(
                        decl_ln,
                        &format!(
                            "{} `{}` is mutable, but doesn't need to be.",
                            bindtype, varname
                        ),
                    );
                    //
                }
            }
        }

        return had_error;
    }

    pub fn print_binding_histories(&self, vars: Vec<String>) {
        println!("BINDING HISTORIES FOR `{}`", self.fn_name);

        if vars.len() == 0 {
            for bind in &self.bindings {
                bind.PrintHistory();
            }
        } else {
            for bind in &self.bindings {
                if vars.contains(&bind.GetName()) {
                    bind.PrintHistory();
                }
            }
        }
    }

    pub fn write_output(&self, outfile: &mut File) {
        //--------------------------------------------------------------------//
        // Write out the contents of the function.                            //
        //--------------------------------------------------------------------//
        let mut out_lines: Vec<String> = Vec::new();

        match &self.module_name {
            Some(mod_name) => {
                out_lines.push(format!("fn _m_{}__{}", mod_name, self.fn_name));
            }
            None => {
                out_lines.push(format!("fn {}", self.fn_name));
            }
        }

        // Check if variable declaration lines need to be written
        let write_vardecl_lns: bool;

        if self.lines_vardecls.len() > 0 {
            write_vardecl_lns = true;
        } else if self.fn_has_cmpres {
            write_vardecl_lns = true;
        } else if self.fn_has_error {
            write_vardecl_lns = true;
        } else if self.fn_has_terminate {
            write_vardecl_lns = true;
        } else if self.fn_has_array_ptr {
            write_vardecl_lns = true;
        } else if self.fn_stk_size > 0 {
            write_vardecl_lns = true;
        } else if self.fn_signed_stk_size > 0 {
            write_vardecl_lns = true;
        } else if self.fn_temp_types.len() > 0 {
            write_vardecl_lns = true;
        } else {
            write_vardecl_lns = false;
        }

        if write_vardecl_lns {
            out_lines.push("    # vardecl lines".to_string());

            for ln in self.lines_vardecls.iter() {
                out_lines.push(ln.to_string());
            }
            if self.fn_has_cmpres {
                out_lines.push("    var__bool _cmpres".to_string());
            }
            if self.fn_has_error {
                out_lines.push("    var__bool _error".to_string());
            }
            if self.fn_has_terminate {
                out_lines.push("    var__bool _terminate".to_string());
            }
            if self.fn_has_array_ptr {
                out_lines.push("    var__ptr _temp_ptr".to_string());
            }
            for temptype in self.fn_temp_types.clone() {
                out_lines.push(format!("    {}", temptype));
            }
            if self.fn_stk_size > 0 {
                if self.fn_stk_elem_size >= 1 {
                    let mut ind: u8 = 0;
                    loop {
                        out_lines.push(format!("    var__u8 _stk_8_{}", ind));
                        ind += 1;
                        if ind == self.fn_stk_size {
                            break;
                        }
                    }
                }
                if self.fn_stk_elem_size >= 2 {
                    let mut ind: u8 = 0;
                    loop {
                        out_lines.push(format!("    var__u16 _stk_16_{}", ind));
                        ind += 1;
                        if ind == self.fn_stk_size {
                            break;
                        }
                    }
                }
                if self.fn_stk_elem_size >= 3 {
                    let mut ind: u8 = 0;
                    loop {
                        out_lines.push(format!("    var__u24 _stk_24_{}", ind));
                        ind += 1;
                        if ind == self.fn_stk_size {
                            break;
                        }
                    }
                }
            }
            if self.fn_signed_stk_size > 0 {
                if self.fn_signed_stk_elem_size >= 1 {
                    let mut ind: u8 = 0;
                    loop {
                        out_lines.push(format!("    var__i8 _sstk_8_{}", ind));
                        ind += 1;
                        if ind == self.fn_signed_stk_size {
                            break;
                        }
                    }
                }
                if self.fn_signed_stk_elem_size >= 2 {
                    let mut ind: u8 = 0;
                    loop {
                        out_lines.push(format!("    var__i16 _sstk_16_{}", ind));
                        ind += 1;
                        if ind == self.fn_signed_stk_size {
                            break;
                        }
                    }
                }
                if self.fn_signed_stk_elem_size >= 3 {
                    let mut ind: u8 = 0;
                    loop {
                        out_lines.push(format!("    var__i24 _sstk_24_{}", ind));
                        ind += 1;
                        if ind == self.fn_signed_stk_size {
                            break;
                        }
                    }
                }
            }
            if self.fn_loop_ctr_len_u8 > 0 {
                out_lines.push("    var__u8 _loop_len_u8".to_string());
                let mut ind: u8 = 0;
                loop {
                    out_lines.push(format!("    var__u8 _loop_ctr_u8_{}", ind));
                    ind += 1;
                    if ind == self.fn_loop_ctr_len_u8 {
                        break;
                    }
                }
            }
            if self.fn_loop_ctr_len_u16 > 0 {
                out_lines.push("    var__u16 _loop_len_u16".to_string());
                let mut ind: u8 = 0;
                loop {
                    out_lines.push(format!("    var__u16 _loop_ctr_u16_{}", ind));
                    ind += 1;
                    if ind == self.fn_loop_ctr_len_u16 {
                        break;
                    }
                }
            }
            if self.fn_unique_ptrs_len > 0 {
                let mut ind: usize = 0;
                loop {
                    out_lines.push(format!("    {}", self.fn_unique_ptrs[ind]));
                    ind += 1;
                    if ind == self.fn_unique_ptrs_len.into() {
                        break;
                    }
                }
            }

            out_lines.push("".to_string());
        }

        // Check if variable definition lines need to be written
        let write_vardef_lns: bool;

        if self.fn_has_error {
            write_vardef_lns = true;
        } else if self.lines_vardefs.len() > 0 {
            write_vardef_lns = true;
        } else {
            write_vardef_lns = false;
        }

        if write_vardef_lns {
            out_lines.push("    # vardef lines".to_string());
            if self.fn_has_error {
                out_lines.push("    equals__bool_bool ._error false".to_string());
            }

            for ln in self.lines_vardefs.iter() {
                out_lines.push(ln.to_string());
            }
            out_lines.push("".to_string());
        }

        for ln in self.lines_main.iter() {
            out_lines.push(ln.to_string());
        }

        out_lines.push("endfn".to_string());
        out_lines.push("".to_string());

        for ln in out_lines.iter() {
            writeln!(outfile, "{}", ln).unwrap();
        }
    }
}

static mut ACTIVE_FN: String = String::new();
static mut ACTIVE_DEFBLK: String = String::new();
static mut ACTIVE_GLOBALBLK: String = String::new();
static mut PLATFORM: String = String::new();
static mut SRC_FILENAME: String = String::new();
static mut FINAL_SOURCE: String = String::new();
static mut OUTPUT_FILENAME: String = String::new();
static mut DEF_BLOCKS: Vec<DefBlock> = Vec::new();
static mut GLOBAL_BLOCKS: Vec<GlobalBlock> = Vec::new();
static mut HIDDEN_GLOBALS: Vec<String> = Vec::new();
static mut FN_BLOCKS: Vec<FnBlock> = Vec::new();
static mut BUILTIN_LINES: Vec<String> = Vec::new();
//
static mut USING_ON_FAIL_TERMINATE: bool = false;
static mut ON_FAIL_TERMINATE: bool = false;
static mut ON_FAIL_TERMINATE_SRC: String = String::new();
static mut ON_FAIL_TERMINATE_LN: u64 = 0;
static mut ON_FAIL_TERMINATE_LVL: u8 = 1;
static mut ON_FAIL_TERMINATE_HANDLED: bool = false;
static mut WARNING_COUNT: u64 = 0;
static mut PROJECT_DEBUG: bool = true;

pub fn reset() {
    // reset builtin lines to prevent them from being duplicated
    unsafe {
        BUILTIN_LINES = Vec::new();
    }
}

pub fn unset_on_fail_terminate() {
    unsafe {
        USING_ON_FAIL_TERMINATE = false;
        ON_FAIL_TERMINATE = false;
        ON_FAIL_TERMINATE_HANDLED = false;
    }
}

pub fn set_on_fail_srcfile(src: &str) {
    unsafe {
        ON_FAIL_TERMINATE_SRC = src.to_string();
    }
}

pub fn set_on_fail_ln_no(ln_no: u64) {
    unsafe {
        ON_FAIL_TERMINATE_LN = ln_no;
    }
}

pub fn set_project_debug(debug: bool) {
    unsafe {
        PROJECT_DEBUG = debug;
    }
}

pub fn get_project_debug() -> bool {
    unsafe { PROJECT_DEBUG }
}

pub fn set_on_fail_terminate(level: u8) {
    set_can_term_in_active_fn();
    unsafe {
        builtins::mark_as_used("traceback_start");
        USING_ON_FAIL_TERMINATE = true;
        ON_FAIL_TERMINATE = true;
        ON_FAIL_TERMINATE_LVL = level;
    }
}

pub fn handle_terminate_now(debug: bool, debug_lvl: u8, errmsg: &str) {
    let srcname: String;
    let ln_no: String;
    let onfail_lvl: u8;
    let check_var: String = "._terminate".to_string();

    unsafe {
        if !ON_FAIL_TERMINATE {
            return;
        } else if ON_FAIL_TERMINATE_HANDLED {
            return;
        }

        srcname = ON_FAIL_TERMINATE_SRC.clone();
        ln_no = format!("{}", ON_FAIL_TERMINATE_LN);
        onfail_lvl = ON_FAIL_TERMINATE_LVL;

        ON_FAIL_TERMINATE_HANDLED = true;
    }

    if debug && onfail_lvl >= debug_lvl {
        lines_main_push(&format!(
            "    panic__now \"{}\" {} \"{}\"",
            srcname, ln_no, errmsg
        ));
    } else {
        lines_main_push(&format!("    equals__bool_bool {} true", check_var));
        lines_main_push("        return");
    }
}

pub fn handle_terminate_on_fail(debug: bool, debug_lvl: u8, errmsg: &str) {
    let srcname: String;
    let ln_no: String;
    let onfail_lvl: u8;

    let check_var: String = match &get_active_fn()[..] {
        "main" => "._error".to_string(),
        _ => "._terminate".to_string(),
    };

    unsafe {
        if !ON_FAIL_TERMINATE {
            return;
        } else if ON_FAIL_TERMINATE_HANDLED {
            return;
        }

        srcname = ON_FAIL_TERMINATE_SRC.clone();
        ln_no = format!("{}", ON_FAIL_TERMINATE_LN);
        onfail_lvl = ON_FAIL_TERMINATE_LVL;

        ON_FAIL_TERMINATE_HANDLED = true;
    }

    if debug && onfail_lvl >= debug_lvl {
        lines_main_push(&format!(
            "    panic__on_err {} \"{}\" {} \"{}\"",
            check_var, srcname, ln_no, errmsg
        ));
    } else {
        lines_main_push(&format!("    if {}", check_var));
        lines_main_push("        return");
        lines_main_push("    endif");
    }
}

pub fn handle_traceback_on_fail() {
    let srcname: String;
    let ln_no: String;
    let check_var: String = "._terminate".to_string();

    if !get_project_debug() {
        lines_main_push(&format!("    if {}", check_var));
        lines_main_push("        return");
        lines_main_push("    endif");
        return;
    }

    builtins::mark_as_used("traceback_next");
    unsafe {
        srcname = ON_FAIL_TERMINATE_SRC.clone();
        ln_no = format!("{}", ON_FAIL_TERMINATE_LN);
    }

    lines_main_push(&format!(
        "    traceback__on_err {} \"{}\" {}",
        check_var, srcname, ln_no
    ));
}

// pub fn show_active_fn_args() {
//     unsafe {
//         for fn_blk in FN_BLOCKS.iter() {
//             if fn_blk.fn_name == ACTIVE_FN {
//                 // return true;
//                 println!("{}:", ACTIVE_FN);
//                 for name in fn_blk.var_names.iter() {
//                     println!(" * `{}`", name);
//                 }
//                 return;
//             }
//         }
//     }
// }

pub fn defblk_is_defined(defblk_name: &str) -> bool {
    unsafe {
        for def_blk in DEF_BLOCKS.iter() {
            if def_blk.blk_name == defblk_name {
                return true;
            }
        }
    }
    return false;
}

pub fn defblk_is_active() -> bool {
    unsafe {
        if ACTIVE_DEFBLK != "~" {
            return true;
        }
    }
    return false;
}

pub fn globalblk_is_defined(globalblk_name: &str) -> bool {
    unsafe {
        for global_blk in GLOBAL_BLOCKS.iter() {
            if global_blk.blk_name == globalblk_name {
                return true;
            }
        }
    }
    return false;
}

pub fn globalblk_is_active() -> bool {
    unsafe {
        if ACTIVE_GLOBALBLK != "~" {
            return true;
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

pub fn get_active_defblk() -> String {
    unsafe {
        return ACTIVE_DEFBLK.clone();
    }
}

pub fn get_active_fn() -> String {
    unsafe {
        return ACTIVE_FN.clone();
    }
}

pub fn get_fn_may_fail(fn_name: &str) -> Option<bool> {
    unsafe {
        for fn_blk in FN_BLOCKS.iter() {
            if fn_blk.fn_name == fn_name {
                return Some(fn_blk.fn_may_fail);
            }
        }
    }
    return None;
}

pub fn get_fn_may_term(fn_name: &str) -> Option<bool> {
    unsafe {
        for fn_blk in FN_BLOCKS.iter() {
            if fn_blk.fn_name == fn_name {
                return Some(fn_blk.fn_can_term);
            }
        }
    }
    return None;
}

pub fn get_fn_def_ln_no(fn_name: &str) -> Option<u64> {
    unsafe {
        for fn_blk in FN_BLOCKS.iter() {
            if fn_blk.fn_name == fn_name {
                return Some(fn_blk.fn_def_ln_no);
            }
        }
    }
    return None;
}

pub fn get_required_fn_arg_count(fn_name: &str) -> Option<u8> {
    unsafe {
        for fn_blk in FN_BLOCKS.iter() {
            if fn_blk.fn_name == fn_name {
                return Some(fn_blk.fn_args.len().try_into().unwrap());
            }
        }
    }
    return None;
}

pub fn varname_is_fn_arg_in_active_fn(arg_name: &str) -> bool {
    unsafe {
        let last_ind = FN_BLOCKS.len() - 1;
        return FN_BLOCKS[last_ind].varname_is_fn_arg(arg_name);
    }
}

pub fn varname_is_global_ref_in_active_fn(arg_name: &str) -> bool {
    unsafe {
        let last_ind = FN_BLOCKS.len() - 1;
        return FN_BLOCKS[last_ind].varname_is_global_ref(arg_name);
    }
}

pub fn get_global_blk_name_from_varname_in_active_fn(arg_name: &str) -> String {
    unsafe {
        let last_ind = FN_BLOCKS.len() - 1;
        return FN_BLOCKS[last_ind].get_global_blk_name_from_varname(arg_name);
    }
}

pub fn get_error_in_active_fn() -> bool {
    unsafe {
        let last_ind = FN_BLOCKS.len() - 1;
        return FN_BLOCKS[last_ind].get_error_in_fn();
    }
}

pub fn get_ret_var_sliceof_by_pos(fn_name: &str, ret_pos: usize) -> Option<String> {
    unsafe {
        for fn_blk in FN_BLOCKS.iter() {
            if fn_blk.fn_name == fn_name {
                return Some(fn_blk.fn_rets[ret_pos].slice_of.clone());
            }
        }
        return None;
    }
}

pub fn set_ret_var_sliceof_by_pos(fn_name: &str, ret_pos: usize, sliceof: &str) -> bool {
    unsafe {
        for (fn_ind, fn_blk) in FN_BLOCKS.iter().enumerate() {
            if fn_blk.fn_name == fn_name {
                FN_BLOCKS[fn_ind].fn_rets[ret_pos].slice_of = sliceof.to_string();
            }
        }
    }
    return true;
}

pub fn get_fn_arg_type_by_pos(fn_name: &str, arg_pos: usize) -> Option<String> {
    unsafe {
        for fn_blk in FN_BLOCKS.iter() {
            if fn_blk.fn_name == fn_name {
                return Some(fn_blk.fn_args[arg_pos].arg_type.clone());
            }
        }
        return None;
    }
}

pub fn get_fn_arg_varname_by_pos(fn_name: &str, arg_pos: usize) -> Option<String> {
    unsafe {
        for fn_blk in FN_BLOCKS.iter() {
            if fn_blk.fn_name == fn_name {
                // return true;
                let unresolved: String = fn_blk.fn_args[arg_pos].arg_name.clone();
                return Some(fn_blk.get_fn_arg_varname(&unresolved));
                // return Some(fn_blk.fn_args[arg_pos].arg_name.clone());
            }
        }
        return None;
    }
}

pub fn get_fn_arg_mutable_by_pos(fn_name: &str, arg_pos: usize) -> Option<bool> {
    unsafe {
        for fn_blk in FN_BLOCKS.iter() {
            if fn_blk.fn_name == fn_name {
                return Some(fn_blk.fn_args[arg_pos].arg_mutable);
            }
        }
        return None;
    }
}

pub fn get_fn_ret_slice_of_arg_no_by_pos(fn_name: &str, arg_pos: usize) -> Option<u8> {
    unsafe {
        for fn_blk in FN_BLOCKS.iter() {
            if fn_blk.fn_name == fn_name {
                let slice_of: &str = &fn_blk.fn_rets[arg_pos].slice_of;

                for fn_arg in &fn_blk.fn_args {
                    if fn_arg.arg_name == slice_of {
                        return Some(fn_arg.arg_pos);
                    }
                }
            }
        }
        return None;
    }
}

pub fn get_fn_arg_varname_in_active_fn(arg_name: &str) -> String {
    unsafe {
        let last_ind = FN_BLOCKS.len() - 1;
        return FN_BLOCKS[last_ind].get_fn_arg_varname(arg_name);
    }
}

pub fn get_global_vartype(blk_name: &str, vname: &str) -> Option<String> {
    let varname = match vname.contains("[") {
        true => {
            let stop = vname.find("[").unwrap();
            &vname[..stop]
        }
        false => vname,
    };

    unsafe {
        for global_blk in GLOBAL_BLOCKS.iter() {
            if global_blk.blk_name == blk_name {
                return global_blk.get_vartype(varname);
            }
        }
        return None;
    }
}

pub fn get_global_is_mutable(blk_name: &str, vname: &str) -> Option<bool> {
    let varname = match vname.contains("[") {
        true => {
            let stop = vname.find("[").unwrap();
            &vname[..stop]
        }
        false => vname,
    };

    unsafe {
        for global_blk in GLOBAL_BLOCKS.iter() {
            if global_blk.blk_name == blk_name {
                return global_blk.get_is_mutable(varname);
            }
        }
        return None;
    }
}

pub fn get_global_srcfile(blk_name: &str, vname: &str) -> Option<String> {
    let varname = match vname.contains("[") {
        true => {
            let stop = vname.find("[").unwrap();
            &vname[..stop]
        }
        false => vname,
    };

    unsafe {
        for global_blk in GLOBAL_BLOCKS.iter() {
            if global_blk.blk_name == blk_name {
                return global_blk.get_srcfile(varname);
            }
        }
        return None;
    }
}

pub fn mark_global_as_used(ln_no: u64, blk_name: &str, varname: &str) {
    unsafe {
        let esrcfile: String = SRC_FILENAME.clone();
        let glob_var = varname.split_once("::").unwrap().1;

        for global_blk in GLOBAL_BLOCKS.iter_mut() {
            if global_blk.blk_name == blk_name {
                global_blk.push_var_bind_event(glob_var, &esrcfile, ln_no, "use");
            }
        }
    }
}

pub fn required_fn_rets_is_nonzero(fn_name: &str) -> bool {
    unsafe {
        for fn_blk in FN_BLOCKS.iter() {
            if fn_blk.fn_name == fn_name {
                if fn_blk.fn_rets.len() != 0 {
                    return true;
                }
            }
        }
    }
    return false;
}

pub fn fn_has_trailing_return(fn_name: &str) -> bool {
    unsafe {
        for fn_blk in FN_BLOCKS.iter() {
            if fn_blk.fn_name == fn_name {
                for ln in fn_blk.lines_main.clone().into_iter().rev() {
                    let trimmed: &str = ln.trim();
                    if trimmed == "" {
                        continue;
                    } else if trimmed.starts_with("//") {
                        continue;
                    } else if trimmed == "return" {
                        return true;
                    } else {
                        return false;
                    }
                }
            }
        }
    }
    return false;
}

pub fn get_required_fn_rets_count(fn_name: &str) -> Option<u8> {
    unsafe {
        for fn_blk in FN_BLOCKS.iter() {
            if fn_blk.fn_name == fn_name {
                // return true;
                return Some(fn_blk.fn_rets.len().try_into().unwrap());
            }
        }
    }
    return None;
}

pub fn get_fn_ret_type_by_pos(fn_name: &str, arg_pos: usize) -> Option<String> {
    unsafe {
        for fn_blk in FN_BLOCKS.iter() {
            if fn_blk.fn_name == fn_name {
                return Some(fn_blk.fn_rets[arg_pos].arg_type.clone());
            }
        }
        return None;
    }
}

pub fn get_fn_nondef_lns_started_in_active_fn() -> bool {
    unsafe {
        let last_ind = FN_BLOCKS.len() - 1;
        return FN_BLOCKS[last_ind].nondef_lns_started;
    }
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
//
pub fn mark_hidden_global_variable(gv_decl: &str) {
    unsafe {
        for hglob in HIDDEN_GLOBALS.iter() {
            if hglob == gv_decl {
                return;
            }
        }

        HIDDEN_GLOBALS.push(gv_decl.to_string());
    }
}

pub fn mark_temptype_in_active_fn(temptype: &str) {
    unsafe {
        let last_ind = FN_BLOCKS.len() - 1;
        FN_BLOCKS[last_ind].mark_temptype_in_fn(temptype);
    }
}

pub fn set_cmpres_in_active_fn() {
    unsafe {
        let last_ind = FN_BLOCKS.len() - 1;
        FN_BLOCKS[last_ind].set_cmpres_in_fn();
    }
}

pub fn set_error_in_active_fn() {
    unsafe {
        let last_ind = FN_BLOCKS.len() - 1;
        FN_BLOCKS[last_ind].set_error_in_fn();
    }
}

pub fn set_array_ptr_in_active_fn() {
    unsafe {
        let last_ind = FN_BLOCKS.len() - 1;
        FN_BLOCKS[last_ind].set_array_ptr_in_fn();
    }
}

pub fn set_can_fail_in_active_fn() {
    unsafe {
        let last_ind = FN_BLOCKS.len() - 1;
        FN_BLOCKS[last_ind].fn_can_fail = true;
    }
}

pub fn set_can_term_in_active_fn() {
    unsafe {
        let last_ind = FN_BLOCKS.len() - 1;
        FN_BLOCKS[last_ind].fn_can_term = true;
        FN_BLOCKS[last_ind].fn_has_terminate = true;
    }
}

pub fn set_fn_args_in_active_fn(fn_args: Vec<FnArg>) {
    unsafe {
        let last_ind = FN_BLOCKS.len() - 1;
        FN_BLOCKS[last_ind].set_fn_args(fn_args);
    }
}

pub fn set_fn_returns_in_active_fn(fn_rets: Vec<FnArg>) {
    unsafe {
        let last_ind = FN_BLOCKS.len() - 1;
        FN_BLOCKS[last_ind].set_fn_rets(fn_rets);
    }
}

pub fn set_fn_nondef_lns_started_in_active_fn() {
    unsafe {
        let last_ind = FN_BLOCKS.len() - 1;
        FN_BLOCKS[last_ind].nondef_lns_started = true;
    }
}

pub fn update_active_fn_signed_stack(stk_len: u8, elem_size: u8) {
    unsafe {
        let last_ind = FN_BLOCKS.len() - 1;
        FN_BLOCKS[last_ind].update_fn_signed_stack(stk_len, elem_size);
    }
}

pub fn update_active_fn_stack(stk_len: u8, elem_size: u8) {
    unsafe {
        let last_ind = FN_BLOCKS.len() - 1;
        FN_BLOCKS[last_ind].update_fn_stack(stk_len, elem_size);
    }
}

pub fn set_active_defblk(defblk_name: &str) {
    unsafe {
        ACTIVE_DEFBLK = defblk_name.to_string();

        DEF_BLOCKS.push(new_def_block(defblk_name));
    }
}

pub fn set_active_globalblk(globalblk_name: &str, def_ln_no: u64) {
    unsafe {
        ACTIVE_GLOBALBLK = globalblk_name.to_string();

        if globalblk_name != "~" {
            GLOBAL_BLOCKS.push(new_global_block(globalblk_name, def_ln_no));
        }
    }
}

pub fn get_platform() -> String {
    unsafe {
        return PLATFORM.clone();
    }
}

pub fn get_source_filename() -> String {
    unsafe {
        return SRC_FILENAME.clone();
    }
}

pub fn set_final_source(src: &str) {
    unsafe {
        FINAL_SOURCE = src.to_string();
    }
}

pub fn set_platform(platform: &str) {
    match &platform[..] {
        "c64" => unsafe {
            PLATFORM = platform.to_string();
        },
        "f256k" => unsafe {
            PLATFORM = platform.to_string();
        },
        "x16" => unsafe {
            PLATFORM = platform.to_string();
        },
        _ => {
            println!("TODO: Unsupported platform `{}`.", &platform);
        }
    }
}

pub fn set_active_fn(fn_name: &str, def_ln_no: u64, may_fail: bool) {
    unsafe {
        ACTIVE_FN = fn_name.to_string();
    }

    if fn_name == "" {
        return;
    }

    unsafe {
        FN_BLOCKS.push(new_fn_block(fn_name, def_ln_no, may_fail));
    }
}

pub fn defblk_push(defname: &str, defvalue: &str) {
    unsafe {
        let last_ind = DEF_BLOCKS.len() - 1;
        DEF_BLOCKS[last_ind].defblk_push(defname, defvalue);
    }
}

pub fn loop_ctr_types_push(looptype: &str) -> bool {
    unsafe {
        let last_ind = FN_BLOCKS.len() - 1;
        return FN_BLOCKS[last_ind].loop_ctr_types_push(looptype);
    }
}

pub fn loop_ctr_types_pop() -> Option<String> {
    unsafe {
        let last_ind = FN_BLOCKS.len() - 1;
        return FN_BLOCKS[last_ind].loop_ctr_types_pop();
    }
}

pub fn get_loop_ctr_tempvar() -> Option<String> {
    unsafe {
        let last_ind = FN_BLOCKS.len() - 1;
        return FN_BLOCKS[last_ind].get_loop_ctr_tempvar();
    }
}

pub fn get_unique_ptr_var(basetype: &str) -> Option<String> {
    unsafe {
        let last_ind = FN_BLOCKS.len() - 1;
        return FN_BLOCKS[last_ind].get_unique_ptr_var(basetype);
    }
}

pub fn preproc_def_exists(defname: &str) -> bool {
    unsafe {
        for def_blk in DEF_BLOCKS.iter() {
            for blk_defname in def_blk.def_names.iter() {
                if defname == blk_defname {
                    return true;
                }
            }
        }
    }
    return false;
}

pub fn preproc_get_def_str(defname: &str) -> Option<String> {
    let mut def_ind: usize;
    unsafe {
        for def_blk in DEF_BLOCKS.iter() {
            def_ind = 0;
            for blk_defname in def_blk.def_names.iter() {
                if defname == blk_defname {
                    return Some(def_blk.def_values[def_ind].clone());
                }
                def_ind += 1;
            }
        }
    }
    return None;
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

pub fn get_vartype(varname: &str) -> Option<String> {
    unsafe {
        if globalblk_is_active() {
            let last_ind = GLOBAL_BLOCKS.len() - 1;
            return GLOBAL_BLOCKS[last_ind].get_vartype(varname);
        } else {
            let last_ind = FN_BLOCKS.len() - 1;

            if FN_BLOCKS[last_ind].varname_is_global_ref(varname) {
                if varname.contains("::") {
                    let vname_parts: Vec<&str> = varname.split("::").collect();
                    let global_blk_name = vname_parts[0].to_string();
                    let varname_only = vname_parts[1].to_string();
                    return get_global_vartype(&global_blk_name, &varname_only);
                }
                return get_global_vartype("_", varname);
            }

            return FN_BLOCKS[last_ind].get_vartype(varname);
        }
    }
}

pub fn get_var_elems_are_mut(varname: &str) -> Option<bool> {
    unsafe {
        let last_ind = FN_BLOCKS.len() - 1;
        return FN_BLOCKS[last_ind].get_var_elems_are_mut(varname);
    }
}

pub fn get_var_is_mut(varname: &str) -> Option<bool> {
    unsafe {
        let last_ind = FN_BLOCKS.len() - 1;
        return FN_BLOCKS[last_ind].get_var_is_mut(varname);
    }
}

pub fn get_var_state(varname: &str) -> Option<BindingState> {
    unsafe {
        //--------------------------------------------------------------------//
        // No active fn block (e.g. while processing a `global` block):       //
        // there is no binding state to consult. Guard the index so the       //
        // `FN_BLOCKS.len() - 1` below cannot underflow.                      //
        //--------------------------------------------------------------------//
        if FN_BLOCKS.is_empty() {
            return None;
        }
        let last_ind = FN_BLOCKS.len() - 1;
        return FN_BLOCKS[last_ind].get_var_state(varname);
    }
}

// pub fn print_var_history(varname: &str) {
//     unsafe {
//         let last_ind = FN_BLOCKS.len() - 1;
//         FN_BLOCKS[last_ind].print_var_history(varname);
//     }
// }

pub fn blktypes_push(blktype: &str) {
    unsafe {
        let last_ind = FN_BLOCKS.len() - 1;
        FN_BLOCKS[last_ind].blktypes_push(blktype);
    }
}

pub fn blktypes_peek() -> Option<String> {
    unsafe {
        let last_ind = FN_BLOCKS.len() - 1;
        return FN_BLOCKS[last_ind].blktypes_peek();
    }
}

pub fn blktypes_pop() -> Option<String> {
    unsafe {
        let last_ind = FN_BLOCKS.len() - 1;
        return FN_BLOCKS[last_ind].blktypes_pop();
    }
}

pub fn blktypes_has_loop() -> bool {
    unsafe {
        let last_ind = FN_BLOCKS.len() - 1;
        return FN_BLOCKS[last_ind].blktypes_has_loop();
    }
}

pub fn blktypes_has_named_loop(loopname: &str) -> bool {
    unsafe {
        let last_ind = FN_BLOCKS.len() - 1;
        return FN_BLOCKS[last_ind].blktypes_has_named_loop(loopname);
    }
}

pub fn lines_vardecl_push(decl_ln: &str) {
    if globalblk_is_active() {
        unsafe {
            let last_ind = GLOBAL_BLOCKS.len() - 1;
            return GLOBAL_BLOCKS[last_ind].lines_vardecls_push(decl_ln);
        }
    } else {
        unsafe {
            let last_ind = FN_BLOCKS.len() - 1;
            return FN_BLOCKS[last_ind].lines_vardecls_push(decl_ln);
        }
    }
}

pub fn lines_vardef_push(def_ln: &str) {
    if !globalblk_is_active() {
        unsafe {
            let last_ind = FN_BLOCKS.len() - 1;
            return FN_BLOCKS[last_ind].lines_vardef_push(def_ln);
        }
    }
}

pub fn lines_builtin_push(ln: &str) {
    unsafe {
        BUILTIN_LINES.push(ln.to_string());
    }
}

pub fn lines_main_push(ln: &str) {
    unsafe {
        let last_ind = FN_BLOCKS.len() - 1;
        return FN_BLOCKS[last_ind].lines_main_push(ln);
    }
}

fn check_binding(bname: &str, ln_no: u64) -> Result<(), VError> {
    let in_global_blk = globalblk_is_active();
    let last_ind: usize;

    unsafe {
        last_ind = match in_global_blk {
            true => GLOBAL_BLOCKS.len() - 1,
            false => FN_BLOCKS.len() - 1,
        };
    }

    //--------------------------------------------------------------------//
    // Check if the binding is for a reserved word.                       //
    //--------------------------------------------------------------------//
    if binding::bind_name_is_reserved(&bname) {
        return errmsg(
            ln_no,
            &format!("Reserved word `{}` cannot have a value bound to it.", bname),
        );
    }

    //--------------------------------------------------------------------//
    // Check if the binding was already defined.                          //
    //--------------------------------------------------------------------//
    unsafe {
        match in_global_blk {
            true => {
                for bind in &GLOBAL_BLOCKS[last_ind].bindings {
                    if bname == &bind.GetName() {
                        return errmsg(
                            ln_no,
                            &format!(
                                "Binding `{}` previously declared on ln {}; cannot be redeclared.",
                                bname,
                                &bind.GetDeclLn().unwrap()
                            ),
                        );
                    }
                }
            }
            false => {
                for bind in &FN_BLOCKS[last_ind].bindings {
                    if bname == &bind.GetName() {
                        return errmsg(
                            ln_no,
                            &format!(
                                "Binding `{}` previously declared on ln {}; cannot be redeclared.",
                                bname,
                                &bind.GetDeclLn().unwrap()
                            ),
                        );
                    }
                }
            }
        }
    }

    return Ok(());
}

pub fn push_binding(
    bname: &str,
    ln_no: u64,
    btype: &str,
    bmut: bool,
    bmut_elems: bool,
    bglobal_ref: bool,
    bglobal_blk_name: Option<&str>,
    bundef: bool,
) -> Result<(), VError> {
    let in_global_blk = globalblk_is_active();

    check_binding(bname, ln_no)?;

    unsafe {
        let esrcfile: String = SRC_FILENAME.clone();

        if in_global_blk {
            let last_ind = GLOBAL_BLOCKS.len() - 1;

            GLOBAL_BLOCKS[last_ind].bindings.push(binding::new_binding(
                bname,
                btype,
                bmut,
                bmut_elems,
                bglobal_ref,
                bglobal_blk_name,
                bundef,
            ));
        } else {
            let last_ind = FN_BLOCKS.len() - 1;
            let fn_def_ln = FN_BLOCKS[last_ind].fn_def_ln_no;

            FN_BLOCKS[last_ind].bindings.push(binding::new_binding(
                bname,
                btype,
                bmut,
                bmut_elems,
                bglobal_ref,
                bglobal_blk_name,
                bundef,
            ));
            FN_BLOCKS[last_ind].push_var_bind_event(bname, &esrcfile, fn_def_ln, "fn");
        }
    }
    return Ok(());
}

pub fn get_slice_origin_var(varname: &str) -> String {
    unsafe {
        let last_ind = FN_BLOCKS.len() - 1;
        return FN_BLOCKS[last_ind].get_slice_origin_var(varname);
    }
}

pub fn get_slices_of_var_bind(varname: &str) -> Vec<String> {
    unsafe {
        let last_ind = FN_BLOCKS.len() - 1;
        return FN_BLOCKS[last_ind].get_slices_of_var_bind(varname);
    }
}

pub fn push_var_bind_event(varname: &str, eln_no: u64, etype: &str) {
    let in_global_blk = globalblk_is_active();

    unsafe {
        let esrcfile: String = SRC_FILENAME.clone();

        if in_global_blk {
            let last_ind = GLOBAL_BLOCKS.len() - 1;
            GLOBAL_BLOCKS[last_ind].push_var_bind_event(varname, &esrcfile, eln_no, etype);
        } else {
            let last_ind = FN_BLOCKS.len() - 1;
            FN_BLOCKS[last_ind].push_var_bind_event(varname, &esrcfile, eln_no, etype);
        }
    }
}

pub fn push_bind_event(eln_no: u64, etype: &str) {
    unsafe {
        let esrcfile: String = SRC_FILENAME.clone();

        let last_ind = FN_BLOCKS.len() - 1;
        FN_BLOCKS[last_ind].push_bind_event(&esrcfile, eln_no, etype);
    }
}

pub fn show_binding_histories(ln: &str) {
    let mut vars: Vec<String> = vec![];

    for (ind, field) in ln.split_whitespace().enumerate() {
        match ind {
            0 => {}
            _ => vars.push(field.to_string()),
        }
    }

    unsafe {
        let last_ind = FN_BLOCKS.len() - 1;
        FN_BLOCKS[last_ind].print_binding_histories(vars);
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
    let mut had_error: bool = false;

    builtins::process();

    unsafe {
        let cur_src: String = get_source_filename();
        let check_globals: bool = cur_src.ends_with(".vnt")
            && ((FINAL_SOURCE.len() == 0) || (cur_src == FINAL_SOURCE.clone()));
        if check_globals {
            for global_blk in &GLOBAL_BLOCKS {
                had_error |= global_blk.perform_checks();
            }
        }
        for fn_blk in &FN_BLOCKS {
            if fn_blk.source_name != get_source_filename() {
                continue;
            }
            had_error |= fn_blk.perform_checks();
        }

        let mut wrote_unnamed_gblk: bool = false;
        for global_blk in &mut GLOBAL_BLOCKS {
            if global_blk.blk_name == "_" {
                wrote_unnamed_gblk = true;
            }
            global_blk.write_output(&mut outfile);
        }
        if !wrote_unnamed_gblk {
            if HIDDEN_GLOBALS.len() > 0 {
                writeln!(outfile, "global _").unwrap();

                for ln in HIDDEN_GLOBALS.iter() {
                    writeln!(outfile, "{}", ln).unwrap();
                }

                writeln!(outfile, "").unwrap();
                writeln!(outfile, "endglobal").unwrap();
                writeln!(outfile, "").unwrap();
            }
        }

        for ln in BUILTIN_LINES.iter() {
            writeln!(outfile, "{}", ln).unwrap();
        }

        for fn_blk in &mut FN_BLOCKS {
            fn_blk.write_output(&mut outfile);
        }
    }

    return had_error;
}
