use std::error::Error;
use std::fmt;
use std::format;

use colored::Colorize;

use crate::vhl::outputs;

#[derive(Debug)]
pub enum VError {
    GetNextFail,
    Handled,
    Skipping,
}

impl fmt::Display for VError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            VError::GetNextFail => write!(f, "Failed to get next line item."),
            VError::Handled => write!(f, "An unknown error occurred"),
            VError::Skipping => write!(f, "Skipping!!!"),
        }
    }
}

impl Error for VError {}

pub fn errmsg(line_no: u64, msg: &str) -> Result<(), VError> {
    if outputs::get_warning_count() > 0 {
        println!();
    }

    println!(
        "{}{}",
        format!("error").bold().red(),
        format!(
            ": {}:{} -- {}",
            outputs::get_source_filename(),
            line_no,
            msg
        )
        .bold()
    );
    return Err(VError::Handled);
}

pub fn errmsg_nofile(msg: &str) {
    println!(
        "{}{}",
        format!("error").bold().red(),
        format!(": {}", msg).bold()
    );
}

pub fn warnmsg(line_no: u64, msg: &str) {
    if outputs::get_warning_count() > 0 {
        println!();
    }

    println!(
        "{}{}",
        format!("warning").bold().yellow(),
        format!(
            ": {}:{} -- {}",
            outputs::get_source_filename(),
            line_no,
            msg
        )
        .bold()
    );

    outputs::increment_warning_count();
}

pub fn warnmsg_srcfile(srcfile: &str, line_no: u64, msg: &str) {
    if outputs::get_warning_count() > 0 {
        println!();
    }

    println!(
        "{}{}",
        format!("warning").bold().yellow(),
        format!(": {}:{} -- {}", srcfile, line_no, msg).bold()
    );

    outputs::increment_warning_count();
}
