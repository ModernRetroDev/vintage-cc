use colored::Colorize;

use crate::vhl::outputs;

pub fn errmsg(line_no: u64, msg: &str) {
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
