use std::error::Error;
use std::fmt;
use std::format;

use colored::Colorize;

#[derive(Debug)]
pub enum VError {
    Handled,
}

impl fmt::Display for VError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            VError::Handled => write!(f, "An unknown error occurred"),
        }
    }
}

impl Error for VError {}

impl From<std::io::Error> for VError {
    fn from(_err: std::io::Error) -> VError {
        VError::Handled
    }
}

pub fn errmsg_nofile(msg: &str) {
    println!(
        "{}{}",
        format!("error").bold().red(),
        format!(": {}", msg).bold()
    );
}

pub fn _warnmsg(msg: &str) {
    println!(
        "{}{}",
        format!("warning").bold().yellow(),
        format!(": {}", msg).bold()
    );
}
