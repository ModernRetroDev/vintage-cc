use crate::vhl::process_methods_array;
use crate::vhl::process_methods_file;
use crate::vhl::process_methods_string;

pub fn init() {
    process_methods_string::init(); // <- string must precede array as array methods match but don't work
    process_methods_array::init();
    process_methods_file::init();
}
