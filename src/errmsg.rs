use colored::Colorize;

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
