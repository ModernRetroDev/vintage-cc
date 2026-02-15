use crate::vhl::outputs;

pub fn errmsg(line_no: u64, msg: &str) {
    println!("ERROR: {}:{} -- {}", outputs::get_source_filename(), line_no, msg);
}

pub fn errmsg_nofile(msg: &str) {
    println!("ERROR: {}", msg);
}
