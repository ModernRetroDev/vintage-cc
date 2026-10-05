use crate::vll::outputs;

use crate::vll::line_part::LinePart;

use crate::vll::errmsg::errmsg;
use crate::vll::errmsg::VError;

fn as_simple(part: &LinePart) -> Result<(), VError> {
    let value_str: String;

    value_str = part.get_next_str().unwrap().next;

    let stop = value_str.len() - 1;
    let str_data = &value_str[1..stop];

    outputs::mainfn_append(str_data);

    return Ok(());
}

fn is_simple_line(part: &LinePart) -> bool {
    let value_str: String;

    match part.get_next_str() {
        Some(next_part) => {
            value_str = next_part.next;
        }
        None => {
            return false;
        }
    }

    match value_str.find("{}") {
        Some(_) => {
            return false;
        }
        None => {
            return true;
        }
    }
}

pub fn now(part: LinePart) -> Result<(), VError> {
    if is_simple_line(&part) {
        return as_simple(&part);
    } else {
        return errmsg(part.ln_no, "Unhandled function variant.");
    }
}
