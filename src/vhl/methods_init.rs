use crate::vhl::process_methods_array;
use crate::vhl::process_methods_file;


pub fn init() {
    process_methods_array::init();
    process_methods_file::init();
}