pub mod builtins;
pub mod check;
pub mod errmsg;
pub mod fn_args;
pub mod get;
pub mod str_literals;

pub mod process_append;
pub mod process_arr16;
pub mod process_arr8;
pub mod process_bitwise_and;
pub mod process_bitwise_or;
pub mod process_bitwise_xor;
pub mod process_break;
pub mod process_call;
pub mod process_clone;
pub mod process_close;
pub mod process_concat;
pub mod process_continue;
pub mod process_copy;
pub mod process_decrement;
pub mod process_else;
pub mod process_endif;
pub mod process_endloop;

pub mod process_equals;
#[allow(non_snake_case)]
pub mod process_equals__i16;
#[allow(non_snake_case)]
pub mod process_equals__i24;
#[allow(non_snake_case)]
pub mod process_equals__i8;
#[allow(non_snake_case)]
pub mod process_equals__u16;
#[allow(non_snake_case)]
pub mod process_equals__u24;
#[allow(non_snake_case)]
pub mod process_equals__u8;

pub mod process_equals_not;
pub mod process_eval_eq;
pub mod process_eval_gt;
pub mod process_eval_gteq;
pub mod process_eval_logi_and;
pub mod process_eval_logi_or;
pub mod process_eval_lt;
pub mod process_eval_lteq;
pub mod process_eval_neq;
pub mod process_eval_nzero;

pub mod line_part;
pub mod outputs;
pub mod process_divide_equals;
pub mod process_fn;
pub mod process_get_alloc;
pub mod process_get_length;
pub mod process_global;
pub mod process_goto;
pub mod process_if;
pub mod process_ifnot;
pub mod process_increment;
pub mod process_label;
pub mod process_lang_asm;
pub mod process_loop;
pub mod process_lshift;
pub mod process_minus_equals;
pub mod process_modulus_equals;
pub mod process_multiply_equals;
pub mod process_open;
pub mod process_panic;
pub mod process_plus_equals;
pub mod process_print;
pub mod process_ptr;
pub mod process_read;
pub mod process_readchar;
pub mod process_readln;
pub mod process_ref;
pub mod process_refi;
pub mod process_return;
pub mod process_rshift;
pub mod process_set_length;
pub mod process_setin;
pub mod process_setout;
pub mod process_setup;
pub mod process_shutdown;
pub mod process_slice;
pub mod process_traceback;
pub mod process_typeconv;
pub mod process_var;
