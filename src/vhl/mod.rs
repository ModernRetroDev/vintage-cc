#![allow(non_snake_case)]
pub mod array;
pub mod binding;
pub mod builtins;
pub mod check;
pub mod errmsg;
pub mod evalpart;
pub mod fn_args;
pub mod get;
pub mod line_part;
pub mod methods;
pub mod methods_init;
pub mod preproc;

pub mod process__asm;

pub mod process_break;
pub mod process_continue;
pub mod process_endblk;

pub mod process_eval_eq_rpn;
#[allow(non_snake_case)]
pub mod process_eval_eq_rpn__bool;
#[allow(non_snake_case)]
pub mod process_eval_eq_rpn__fn;
#[allow(non_snake_case)]
pub mod process_eval_eq_rpn__int;
#[allow(non_snake_case)]
pub mod process_eval_eq_rpn__method;
#[allow(non_snake_case)]
pub mod process_eval_eq_rpn__slice;
#[allow(non_snake_case)]
pub mod process_eval_eq_rpn__type_conv;
#[allow(non_snake_case)]
pub mod process_eval_eq_rpn__uint;

pub mod process_def;
pub mod process_fn;
pub mod process_fn_call;
pub mod process_for;
pub mod process_glob;
pub mod process_global;
pub mod process_let;
pub mod process_loop;

pub mod process_if_rpn;
#[allow(non_snake_case)]
pub mod process_if_rpn__fn;
#[allow(non_snake_case)]
pub mod process_if_rpn__int;
#[allow(non_snake_case)]
pub mod process_if_rpn__method;
#[allow(non_snake_case)]
pub mod process_if_rpn__uint;

pub mod process_panic;
pub mod process_println;
pub mod process_return;
pub mod process_throw;
pub mod process_todo;

pub mod process_while_rpn;
#[allow(non_snake_case)]
pub mod process_while_rpn__fn;
#[allow(non_snake_case)]
pub mod process_while_rpn__int;
#[allow(non_snake_case)]
pub mod process_while_rpn__method;
#[allow(non_snake_case)]
pub mod process_while_rpn__uint;

pub mod process_methods_array;
pub mod process_methods_file;
pub mod process_methods_string;

#[allow(non_snake_case)]
pub mod rpn__int;
#[allow(non_snake_case)]
pub mod rpn__uint;

pub mod type_strings;

pub mod outputs;
