#[derive(Clone)]
pub struct LinePart {
    pub ln_no: u64,   // number of line containing the part
    pub next: String, // next part of a line
    pub rem: String,  // remainder of the line
}

impl LinePart {
    pub fn get_next(&self) -> LinePart {
        let mut next: String = "".to_string();
        let mut rem: String = "".to_string();
        let mut first: bool = true;
        let mut leading: bool = true;
        let part: LinePart;

        let trimmed = self.rem.trim();
        let ln_no = self.ln_no;

        for c in trimmed.chars() {
            if first {
                // read in first word of line; stop on whitespace
                if c == ' ' || c == '\t' {
                    first = false;
                    continue;
                }
                next = format!("{}{}", next, c);
            } else if leading {
                // skip over whitespace between next and remainder
                if c == ' ' || c == '\t' {
                    continue;
                }
                rem = format!("{}", c);
                leading = false
            } else {
                rem = format!("{}{}", rem, c);
            }
        }

        part = LinePart { ln_no, next, rem };
        return part;
    }

    fn get_char_part_len(&self) -> usize {
        let mut index: usize = 0;
        let mut escaped: bool = false;

        let trimmed = self.rem.trim();

        for c in trimmed.bytes() {
            match index {
                0 => {
                    if c != b'\'' {
                        return 0;
                    }
                }
                1 => {
                    if c == b'\\' {
                        escaped = true;
                    }
                }
                2 => {
                    if !escaped {
                        if c != b'\'' {
                            return 0;
                        }
                        // else: char was valid
                        break;
                    }
                }
                3 => {
                    if c != b'\'' {
                        return 0;
                    }
                    // else: char was valid
                    break;
                }
                _ => {
                    break;
                }
            }
            index += 1;
        }

        return index;
    }

    pub fn get_next_after_char(&self) -> LinePart {
        let mut next: String = "".to_string();
        let mut rem: String = "".to_string();
        let mut first: bool = true;
        let mut leading: bool = true;
        let part: LinePart;

        let skiplen: usize = self.get_char_part_len();
        let rem_after_char: &_ = &self.rem[skiplen..];

        let trimmed = rem_after_char.trim();
        let ln_no = self.ln_no;

        for c in trimmed.chars() {
            if first {
                // read in first word of line; stop on whitespace
                if c == ' ' || c == '\t' {
                    first = false;
                    continue;
                }
                next = format!("{}{}", next, c);
            } else if leading {
                // skip over whitespace between next and remainder
                if c == ' ' || c == '\t' {
                    continue;
                }
                rem = format!("{}", c);
                leading = false
            } else {
                rem = format!("{}{}", rem, c);
            }
        }

        part = LinePart { ln_no, next, rem };
        return part;
    }

    pub fn get_next_char(&self) -> Option<u8> {
        let mut index: u8 = 0;
        let mut nextchar: u8 = 0;
        let mut escaped: bool = false;

        let trimmed = self.rem.trim();

        for c in trimmed.bytes() {
            match index {
                0 => {
                    if c != b'\'' {
                        return None;
                    }
                }
                1 => {
                    if c != b'\\' {
                        nextchar = c;
                    } else {
                        escaped = true;
                    }
                }
                2 => {
                    if escaped {
                        nextchar = c;
                    } else {
                        if c != b'\'' {
                            return None;
                        }
                        // else: char was valid
                        break;
                    }
                }
                3 => {
                    if c != b'\'' {
                        return None;
                    }
                    // else: char was valid
                    break;
                }
                _ => {
                    break;
                }
            }
            index += 1;
        }

        return Some(nextchar);
    }

    pub fn get_next_str(&self) -> Option<LinePart> {
        let mut next: String = "".to_string();
        let mut rem: String = "".to_string();
        let mut first: bool = true;
        let mut in_str: bool = true;
        let part: LinePart;

        let trimmed = self.rem.trim();
        let ln_no = self.ln_no;

        for c in trimmed.chars() {
            if first {
                // make sure the string starts with a double quote mark.
                if c != '"' {
                    return None;
                }
                first = false;
                in_str = true;
                next.push(c);
            } else if in_str {
                // continue reading till the second double quote mark.
                next.push(c);
                if c == '"' {
                    in_str = false;
                    continue;
                }
            } else {
                rem.push(c);
            }
        }

        part = LinePart { ln_no, next, rem };
        return Some(part);
    }

    pub fn is_append(&self) -> bool {
        if self.next.starts_with("append__") {
            return true;
        }
        return false;
    }
    pub fn is_arr8(&self) -> bool {
        if self.next.starts_with("arr8__") {
            return true;
        }
        return false;
    }
    pub fn is_arr16(&self) -> bool {
        if self.next.starts_with("arr16__") {
            return true;
        }
        return false;
    }
    pub fn is_bitwise_and(&self) -> bool {
        if self.next.starts_with("bitwise_and__") {
            return true;
        }
        return false;
    }
    pub fn is_bitwise_or(&self) -> bool {
        if self.next.starts_with("bitwise_or__") {
            return true;
        }
        return false;
    }
    pub fn is_bitwise_xor(&self) -> bool {
        if self.next.starts_with("bitwise_xor__") {
            return true;
        }
        return false;
    }
    pub fn is_break(&self) -> bool {
        if self.next == "break" {
            return true;
        }
        return false;
    }
    pub fn is_call(&self) -> bool {
        if self.next == "call" {
            return true;
        }
        return false;
    }
    pub fn is_clone(&self) -> bool {
        if self.next.starts_with("clone__") {
            return true;
        }
        return false;
    }
    pub fn is_close(&self) -> bool {
        if self.next.starts_with("close__") {
            return true;
        }
        return false;
    }
    pub fn is_continue(&self) -> bool {
        if self.next == "continue" {
            return true;
        }
        return false;
    }
    pub fn is_copy(&self) -> bool {
        if self.next.starts_with("copy__") {
            return true;
        }
        return false;
    }
    pub fn is_concat(&self) -> bool {
        if self.next.starts_with("concat__") {
            return true;
        }
        return false;
    }
    pub fn is_decrement(&self) -> bool {
        if self.next.starts_with("decrement__") {
            return true;
        }
        return false;
    }
    pub fn is_divide_equals(&self) -> bool {
        if self.next.starts_with("divide_equals__") {
            return true;
        }
        return false;
    }
    pub fn is_else(&self) -> bool {
        if self.next == "else" {
            return true;
        }
        return false;
    }
    pub fn is_endfn(&self) -> bool {
        if self.next == "endfn" {
            return true;
        }
        return false;
    }
    pub fn is_endglobal(&self) -> bool {
        if self.next == "endglobal" {
            return true;
        }
        return false;
    }
    pub fn is_endif(&self) -> bool {
        if self.next == "endif" {
            return true;
        }
        return false;
    }
    pub fn is_endloop(&self) -> bool {
        if self.next == "endloop" {
            return true;
        }
        return false;
    }
    pub fn is_eval_eq(&self) -> bool {
        if self.next.starts_with("eval_eq__") {
            return true;
        }
        return false;
    }
    pub fn is_eval_neq(&self) -> bool {
        if self.next.starts_with("eval_neq__") {
            return true;
        }
        return false;
    }
    pub fn is_eval_nzero(&self) -> bool {
        if self.next.starts_with("eval_nzero__") {
            return true;
        }
        return false;
    }
    pub fn is_eval_logi_and(&self) -> bool {
        if self.next.starts_with("eval_logi_and__") {
            return true;
        }
        return false;
    }
    pub fn is_eval_logi_or(&self) -> bool {
        if self.next.starts_with("eval_logi_or__") {
            return true;
        }
        return false;
    }
    pub fn is_eval_lt(&self) -> bool {
        if self.next.starts_with("eval_lt__") {
            return true;
        }
        return false;
    }
    pub fn is_eval_lteq(&self) -> bool {
        if self.next.starts_with("eval_lteq__") {
            return true;
        }
        return false;
    }
    pub fn is_eval_gt(&self) -> bool {
        if self.next.starts_with("eval_gt__") {
            return true;
        }
        return false;
    }
    pub fn is_eval_gteq(&self) -> bool {
        if self.next.starts_with("eval_gteq__") {
            return true;
        }
        return false;
    }
    pub fn is_equals(&self) -> bool {
        if self.next.starts_with("equals__") {
            return true;
        }
        return false;
    }
    pub fn is_equals_not(&self) -> bool {
        if self.next.starts_with("equals_not__") {
            return true;
        }
        return false;
    }
    pub fn is_fn(&self) -> bool {
        if self.next == "fn" {
            return true;
        }
        return false;
    }
    pub fn is_get_alloc(&self) -> bool {
        if self.next.starts_with("get_alloc__") {
            return true;
        }
        return false;
    }
    pub fn is_get_length(&self) -> bool {
        if self.next.starts_with("get_length__") {
            return true;
        }
        return false;
    }
    pub fn is_global(&self) -> bool {
        if self.next == "global" {
            return true;
        }
        return false;
    }
    pub fn is_goto(&self) -> bool {
        if self.next == "goto" {
            return true;
        }
        return false;
    }
    pub fn is_if(&self) -> bool {
        if self.next == "if" {
            return true;
        }
        return false;
    }
    pub fn is_ifnot(&self) -> bool {
        if self.next == "ifnot" {
            return true;
        }
        return false;
    }
    pub fn is_increment(&self) -> bool {
        if self.next.starts_with("increment__") {
            return true;
        }
        return false;
    }
    pub fn is_lang_asm(&self) -> bool {
        if self.next == "lang_asm" {
            return true;
        }
        return false;
    }
    pub fn is_label(&self) -> bool {
        if self.next == "label" {
            return true;
        }
        return false;
    }
    pub fn is_loop(&self) -> bool {
        if self.next == "loop" {
            return true;
        }
        return false;
    }
    pub fn is_lshift(&self) -> bool {
        if self.next.starts_with("lshift__") {
            return true;
        }
        return false;
    }
    pub fn is_minus_equals(&self) -> bool {
        if self.next.starts_with("minus_equals__") {
            return true;
        }
        return false;
    }
    pub fn is_modulus_equals(&self) -> bool {
        if self.next.starts_with("modulus_equals__") {
            return true;
        }
        return false;
    }
    pub fn is_multiply_equals(&self) -> bool {
        if self.next.starts_with("multiply_equals__") {
            return true;
        }
        return false;
    }
    pub fn is_open(&self) -> bool {
        if self.next.starts_with("open__") {
            return true;
        }
        return false;
    }
    pub fn is_panic(&self) -> bool {
        if self.next.starts_with("panic__") {
            return true;
        }
        return false;
    }
    pub fn is_plus_equals(&self) -> bool {
        if self.next.starts_with("plus_equals__") {
            return true;
        }
        return false;
    }
    pub fn is_print(&self) -> bool {
        if self.next.starts_with("print__") {
            return true;
        }
        return false;
    }
    pub fn is_ptr(&self) -> bool {
        if self.next.starts_with("ptr__") {
            return true;
        }
        return false;
    }
    pub fn is_read(&self) -> bool {
        if self.next == "read" {
            return true;
        }
        return false;
    }
    pub fn is_readchar(&self) -> bool {
        if self.next == "readchar" {
            return true;
        }
        return false;
    }
    pub fn is_readln(&self) -> bool {
        if self.next == "readln" {
            return true;
        }
        return false;
    }
    pub fn is_ref(&self) -> bool {
        if self.next.starts_with("ref__") {
            return true;
        }
        return false;
    }
    pub fn is_refi(&self) -> bool {
        if self.next.starts_with("refi__") {
            return true;
        }
        return false;
    }
    pub fn is_return(&self) -> bool {
        if self.next == "return" {
            return true;
        }
        return false;
    }
    pub fn is_rshift(&self) -> bool {
        if self.next.starts_with("rshift__") {
            return true;
        }
        return false;
    }
    pub fn is_set_length(&self) -> bool {
        if self.next.starts_with("set_length__") {
            return true;
        }
        return false;
    }
    pub fn is_setin(&self) -> bool {
        if self.next.starts_with("setin__") {
            return true;
        }
        return false;
    }
    pub fn is_setout(&self) -> bool {
        if self.next.starts_with("setout__") {
            return true;
        }
        return false;
    }
    pub fn is_setup(&self) -> bool {
        if self.next.starts_with("setup__") {
            return true;
        }
        return false;
    }
    pub fn is_shutdown(&self) -> bool {
        if self.next == "shutdown" {
            return true;
        }
        return false;
    }
    pub fn is_slice(&self) -> bool {
        if self.next.starts_with("slice_") {
            return true;
        }
        return false;
    }
    pub fn is_traceback(&self) -> bool {
        if self.next.starts_with("traceback__") {
            return true;
        }
        return false;
    }
    pub fn is_typeconv(&self) -> bool {
        if self.next.starts_with("typeconv__") {
            return true;
        }
        return false;
    }
    pub fn is_var(&self) -> bool {
        if self.next.starts_with("var__") {
            return true;
        }
        return false;
    }

    pub fn is_varname(&self) -> bool {
        if self.next.starts_with(".") && self.next.len() > 1 {
            return true;
        }
        return false;
    }
}
