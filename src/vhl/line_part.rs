use crate::vhl::errmsg::VError;
use crate::vhl::methods::linepart_is_method;

#[derive(Clone)]
pub struct LinePart {
    pub ln_no: u64,   // number of line containing the part
    pub next: String, // next part of a line
    pub rem: String,  // remainder of the line
}

impl LinePart {
    pub fn get_next_str(&self) -> Result<LinePart, VError> {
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
                    return Err(VError::GetNextFail);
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
        return Ok(part);
    }

    pub fn get_next(&self) -> Result<LinePart, VError> {
        let mut next: String = "".to_string();
        let mut rem: String = "".to_string();
        let mut first: bool = true;
        let mut leading: bool = true;
        let part: LinePart;

        let trimmed = self.rem.trim();
        let ln_no = self.ln_no;

        if trimmed.len() > 0 {
            if trimmed.starts_with("\"") {
                return self.get_next_str();
            }
        }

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
        return Ok(part);
    }

    pub fn is__asm(&self) -> bool {
        if self.next.starts_with("_asm(") {
            return true;
        }
        return false;
    }

    pub fn is_break(&self) -> bool {
        if self.next == "break" {
            return true;
        } else if self.next == "break;" {
            return true;
        }
        return false;
    }
    pub fn is_continue(&self) -> bool {
        if self.next == "continue" {
            return true;
        } else if self.next == "continue;" {
            return true;
        }
        return false;
    }
    pub fn is_def(&self) -> bool {
        if self.next == "def" {
            return true;
        }
        return false;
    }
    pub fn is_glob(&self) -> bool {
        if self.next == "glob" {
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
    pub fn is_showbindhistory(&self) -> bool {
        if self.next.starts_with("showbindhistory") {
            return true;
        }
        return false;
    }
    pub fn is_endblk(&self) -> bool {
        if self.next == "}" {
            return true;
        }
        return false;
    }
    pub fn is_fn(&self) -> bool {
        if self.next == "fn" || self.next == "fn?" {
            return true;
        }
        return false;
    }
    pub fn is_for(&self) -> bool {
        if self.next == "for" {
            return true;
        }
        return false;
    }
    pub fn is_if_rpn(&self) -> bool {
        if self.next == "if" {
            return true;
        }
        return false;
    }
    pub fn is_let(&self) -> bool {
        if self.next == "let" {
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
    pub fn is_panic(&self) -> bool {
        if self.next == "panic" || self.next == "panic;" || self.next.starts_with("panic?") {
            return true;
        }
        return false;
    }
    pub fn is_println(&self) -> bool {
        if self.next.starts_with("println(") {
            return true;
        }
        return false;
    }
    pub fn is_return(&self) -> bool {
        if self.next == "return" || self.next == "return;" {
            return true;
        }
        return false;
    }
    pub fn is_throw(&self) -> bool {
        if self.next == "throw" || self.next == "throw;" || self.next.starts_with("throw?") {
            return true;
        }
        return false;
    }
    pub fn is_todo(&self) -> bool {
        if self.next == "todo" || self.next == "todo;" || self.next.starts_with("todo?") {
            return true;
        }
        return false;
    }
    pub fn is_while(&self) -> bool {
        if self.next == "while" {
            return true;
        }
        return false;
    }
    pub fn is_fn_call(&self) -> bool {
        let mut first_part: String = "".to_string();
        let mut first_char: bool = false;

        for c in self.next.chars() {
            if first_char {
                if !c.is_ascii_alphabetic() {
                    return false;
                }
                first_part.push(c);
                first_char = false;
                continue;
            }
            // else
            if c.is_ascii_alphabetic() || c.is_ascii_digit() || c == '_' {
                first_part.push(c);
                continue;
            }
            // else
            if c == '(' {
                first_part.push(c);
                return true;
            } else {
                return false;
            }
        }
        return false;
    }
    pub fn is_method(&self, no_err: bool) -> bool {
        return linepart_is_method(&self, no_err);
    }
}

pub fn get_line_terminator(line: &str) -> Option<String> {
    // process line in reverse, skipping over whitespace.
    // Start capturing first non-whitespace characters; stop when a `?` or `;`
    // is hit.

    let mut capture: bool = false;
    let mut term: String = "".to_string();

    for c in line.chars().rev() {
        if !capture {
            match c {
                ' ' | '\t' => {
                    continue;
                }
                _ => {
                    capture = true;
                }
            }
        }
        term.push(c);
        match c {
            ';' | '?' => {
                // end of the line terminator
                let revstr: String = term.chars().rev().collect::<String>();
                return Some(revstr.clone());
            }
            '^' | '!' | ',' | '0' | '1' | '2' | '3' | '4' | '5' | '6' | '7' | '8' | '9' => {}
            _ => {
                return None;
            }
        }
    }

    // If we haven't exited yet; then a line terminator wasn't found
    return None;
}
