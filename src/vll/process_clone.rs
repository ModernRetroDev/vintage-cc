use crate::vll::builtins;
use crate::vll::get;
use crate::vll::outputs;

use crate::vll::line_part::LinePart;


fn as_type_arr8(part: LinePart) -> bool {
    let     dst_array      = part.get_next().next;
    let     dst_array_part = part.get_next();
    let     src_array      = dst_array_part.get_next().next;
    let     src_array_part = dst_array_part.get_next();
    let mut dst_array_res:   String;
    let mut src_array_res:   String;

    //------------------------------------------------------------------------//
    // Check for input errors.                                                //
    //------------------------------------------------------------------------//
    if !dst_array_part.is_varname() {
        println!("ERROR: ln:{} Invalid input. Expected arr8 var; got `{}`",
            part.ln_no, dst_array);
        return true;
    }

    if !src_array_part.is_varname() {
        println!("ERROR: ln:{} Invalid input. Expected arr8 var; got `{}`",
            part.ln_no, src_array);
        return true;
    }

    //------------------------------------------------------------------------//
    // Extract the array names                                                //
    //------------------------------------------------------------------------//
    dst_array_res = get::arr8_fullname(&dst_array);

    let dst_array_btype: String = match outputs::get_arr8type(&dst_array_res) {
        Some(btype) => btype,
        None => {
            dst_array_res = get::var_fullname(&dst_array);
            match outputs::get_arr8type(&dst_array_res) {
                Some(btype) => btype,
                None => {
                    println!("ERROR: ln:{} Expected an arr8 type; got `{}` instead",
                        part.ln_no, dst_array);
                    return true;
                }
            }
        }
    };

    src_array_res = get::arr8_fullname(&src_array);

    let src_array_btype: String = match outputs::get_arr8type(&src_array_res) {
        Some(btype) => btype,
        None => {
            src_array_res = get::var_fullname(&src_array);
            match outputs::get_arr8type(&src_array_res) {
                Some(btype) => btype,
                None => {
                    println!("ERROR: ln:{} Expected an arr8 type; got `{}` instead",
                        part.ln_no, src_array);
                    return true;
                }
            }
        }
    };

    if dst_array_btype != src_array_btype {
        println!("ERROR: ln:{} Clone not allowed for arrays with different basetypes",
            part.ln_no);
        return true;
    }

    let clone_fn_str: String = match &dst_array_btype[..] {
        "u8" | "char" => {
            builtins::mark_as_used("clone__arr8");
            "_clone__arr8".to_string()
        },
        "u16" => {
            builtins::mark_as_used("clone__arr8_2b");
            "_clone__arr8_2b".to_string()
        },
        "u24" => {
            builtins::mark_as_used("clone__arr8_3b");
            "_clone__arr8_3b".to_string()
        },
        _ => {
            println!("ERROR: ln:{} Unhandled basetype `{}`, for clone.",
                part.ln_no, dst_array_btype);
            return true;
        }
    };

    outputs::mainfn_append(&format!("   ; clone__arr8 {} {}",
        dst_array, src_array));
    //
    outputs::mainfn_append(&format!("   lda #<{}", dst_array_res));
    outputs::mainfn_append(         "   sta ZP_PTR_1");
    outputs::mainfn_append(&format!("   lda #>{}", dst_array_res));
    outputs::mainfn_append(         "   sta ZP_PTR_1+1");
    
    outputs::mainfn_append(&format!("   lda #<{}", src_array_res));
    outputs::mainfn_append(         "   sta ZP_PTR_2");
    outputs::mainfn_append(&format!("   lda #>{}", src_array_res));
    outputs::mainfn_append(         "   sta ZP_PTR_2+1");
    //
    outputs::mainfn_append(&format!("   jsr {clone_fn_str}"));
    outputs::mainfn_append("");

    return false;
}

fn as_type_arr16(_part: LinePart) -> bool {
    todo!();
    // let     ptrname      = part.get_next().next;
    // let     ptrname_part = part.get_next();
    // let     array        = ptrname_part.get_next().next;
    // let     array_part   = ptrname_part.get_next();
    // let     index        = array_part.get_next().next;
    // let     index_part   = array_part.get_next();
    // let     ptrname_res: String;
    // let     index_res:   String;
    // let mut array_res:   String;

    // builtins::mark_as_used("ref__arr16");

    // //------------------------------------------------------------------------//
    // // Check for input errors.                                                //
    // //------------------------------------------------------------------------//
    // if !ptrname_part.is_varname() {
    //     println!("ERROR: ln:{} Expected varname, got `{}`",
    //         part.ln_no, ptrname);
    //     return true;
    // }

    // if !array_part.is_varname() {
    //     println!("ERROR: ln:{} Invalid input. Expected arr16 var; got `{}`",
    //         part.ln_no, array);
    //     return true;
    // }

    // //------------------------------------------------------------------------//
    // // Extract the variable name                                              //
    // //------------------------------------------------------------------------//
    // ptrname_res = get::var_fullname(&ptrname);
    // match outputs::get_vartype(&ptrname_res) {
    //     Some(vtype) => {
    //         if ! (vtype == "ptr" || vtype.ends_with(":ptr")) {
    //             println!(
    //                 "ERROR: ln:{} Expected a ptr type; got `{}`, which is type `{}`",
    //                 part.ln_no, ptrname, vtype);
    //             return true;
    //         }
    //     },
    //     None => {},
    // }

    // //------------------------------------------------------------------------//
    // // Extract the array name                                                 //
    // //------------------------------------------------------------------------//
    // array_res = get::arr16_fullname(&array);

    // let array_btype: String = match outputs::get_arr16type(&array_res) {
    //     Some(btype) => btype,
    //     None => {
    //         array_res = get::var_fullname(&array);
    //         match outputs::get_arr16type(&array_res) {
    //             Some(btype) => btype,
    //             None => {
    //                 println!("ERROR: ln:{} Expected an arr16 type; got `{}` instead",
    //                     part.ln_no, array);
    //                 return true;
    //             }
    //         }
    //     }
    // };

    // let ref_fn_str: String = match &array_btype[..] {
    //     "u8"  => {
    //         builtins::mark_as_used("ref__arr16");
    //         "_ref__arr16".to_string()
    //     },
    //     "u16" => {
    //         builtins::mark_as_used("ref__arr16_2b");
    //         "_ref__arr16_2b".to_string()
    //     },
    //     "u24" => {
    //         builtins::mark_as_used("ref__arr16_3b");
    //         "_ref__arr16_3b".to_string()
    //     },
    //     _ => {
    //         println!("ERROR: ln:{} Unhandled basetype `{}`, for reference.",
    //             part.ln_no, array_btype);
    //         return true;
    //     }
    // };

    // //------------------------------------------------------------------------//
    // // Extract the array index                                                //
    // //------------------------------------------------------------------------//
    // if index_part.is_varname() {
    //     index_res = get::var_fullname(&index);

    //     match outputs::get_vartype(&index_res) {
    //         Some(vtype) => {
    //             if vtype != "u16" {
    //                 println!(
    //                     "ERROR: ln:{} Expected a u16 type; got `{}`, which is type `{}`",
    //                     part.ln_no, index, vtype)
    //             }
    //         },
    //         None => {},
    //     }

    // } else {
    //     index_res = format!("#{}", index);
    // }


    // outputs::mainfn_append(&format!("   ; ref__arr16 {} {} {}",
    //     ptrname, array, index));
    // //
    // outputs::mainfn_append(&format!("   lda #<{}", ptrname_res));
    // outputs::mainfn_append(         "   sta ZP_PTR_1");
    // outputs::mainfn_append(&format!("   lda #>{}", ptrname_res));
    // outputs::mainfn_append(         "   sta ZP_PTR_1+1");
    
    // outputs::mainfn_append(&format!("   lda #<{}", array_res));
    // outputs::mainfn_append(         "   sta ZP_PTR_2");
    // outputs::mainfn_append(&format!("   lda #>{}", array_res));
    // outputs::mainfn_append(         "   sta ZP_PTR_2+1");
    // //
    // if index_res.starts_with("#") {
    //     outputs::mainfn_append(&format!("   lda #<{}", &index_res[1..]));
    //     outputs::mainfn_append(         "   sta r0");
    //     outputs::mainfn_append(&format!("   lda #>{}", &index_res[1..]));
    //     outputs::mainfn_append(         "   sta r0+1");
    // } else {
    //     outputs::mainfn_append(&format!("   lda {index_res}"));
    //     outputs::mainfn_append(         "   sta r0");
    //     outputs::mainfn_append(&format!("   lda {index_res}+1"));
    //     outputs::mainfn_append(         "   sta r0+1");
    // }
    // //
    // outputs::mainfn_append(&format!("   jsr {ref_fn_str}"));
    // outputs::mainfn_append("");

    // return false;
}

fn as_type_str8(_part: LinePart) -> bool {
    todo!();
    // let     dst_array      = part.get_next().next;
    // let     dst_array_part = part.get_next();
    // let     src_array      = dst_array_part.get_next().next;
    // let     src_array_part = dst_array_part.get_next();
    // let mut dst_array_res:   String;
    // let mut src_array_res:   String;

    // //------------------------------------------------------------------------//
    // // Check for input errors.                                                //
    // //------------------------------------------------------------------------//
    // if !dst_array_part.is_varname() {
    //     println!("ERROR: ln:{} Invalid input. Expected arr8 var; got `{}`",
    //         part.ln_no, dst_array);
    //     return true;
    // }

    // if !src_array_part.is_varname() {
    //     println!("ERROR: ln:{} Invalid input. Expected arr8 var; got `{}`",
    //         part.ln_no, src_array);
    //     return true;
    // }

    // //------------------------------------------------------------------------//
    // // Extract the array names                                                //
    // //------------------------------------------------------------------------//
    // dst_array_res = get::arr8_fullname(&dst_array);

    // let dst_array_btype: String = match outputs::get_arr8type(&dst_array_res) {
    //     Some(btype) => btype,
    //     None => {
    //         dst_array_res = get::var_fullname(&dst_array);
    //         match outputs::get_arr8type(&dst_array_res) {
    //             Some(btype) => btype,
    //             None => {
    //                 println!("ERROR: ln:{} Expected an arr8 type; got `{}` instead",
    //                     part.ln_no, dst_array);
    //                 return true;
    //             }
    //         }
    //     }
    // };

    // src_array_res = get::arr8_fullname(&src_array);

    // let src_array_btype: String = match outputs::get_arr8type(&src_array_res) {
    //     Some(btype) => btype,
    //     None => {
    //         src_array_res = get::var_fullname(&src_array);
    //         match outputs::get_arr8type(&src_array_res) {
    //             Some(btype) => btype,
    //             None => {
    //                 println!("ERROR: ln:{} Expected an arr8 type; got `{}` instead",
    //                     part.ln_no, src_array);
    //                 return true;
    //             }
    //         }
    //     }
    // };

    // if dst_array_btype != src_array_btype {
    //     println!("ERROR: ln:{} Clone not allowed for arrays with different basetypes",
    //         part.ln_no);
    //     return true;
    // }

    // let clone_fn_str: String = match &dst_array_btype[..] {
    //     "u8" | "char" => {
    //         builtins::mark_as_used("clone__arr8");
    //         "_clone__arr8".to_string()
    //     },
    //     "u16" => {
    //         builtins::mark_as_used("clone__arr8_2b");
    //         "_clone__arr8_2b".to_string()
    //     },
    //     "u24" => {
    //         builtins::mark_as_used("clone__arr8_3b");
    //         "_clone__arr8_3b".to_string()
    //     },
    //     _ => {
    //         println!("ERROR: ln:{} Unhandled basetype `{}`, for clone.",
    //             part.ln_no, dst_array_btype);
    //         return true;
    //     }
    // };

    // outputs::mainfn_append(&format!("   ; clone__arr8 {} {}",
    //     dst_array, src_array));
    // //
    // outputs::mainfn_append(&format!("   lda #<{}", dst_array_res));
    // outputs::mainfn_append(         "   sta ZP_PTR_1");
    // outputs::mainfn_append(&format!("   lda #>{}", dst_array_res));
    // outputs::mainfn_append(         "   sta ZP_PTR_1+1");
    
    // outputs::mainfn_append(&format!("   lda #<{}", src_array_res));
    // outputs::mainfn_append(         "   sta ZP_PTR_2");
    // outputs::mainfn_append(&format!("   lda #>{}", src_array_res));
    // outputs::mainfn_append(         "   sta ZP_PTR_2+1");
    // //
    // outputs::mainfn_append(&format!("   jsr {clone_fn_str}"));
    // outputs::mainfn_append("");

    // return false;
}

fn as_type_str16(_part: LinePart) -> bool {
    todo!();
    // return false;
}


pub fn now(part: LinePart) -> bool {

    if part.next == "clone__arr8" {
        return as_type_arr8(part);
    } else if part.next == "clone__arr16" {
        return as_type_arr16(part);
    } else if part.next == "clone__str8" {
        return as_type_str8(part);
    } else if part.next == "clone__str16" {
        return as_type_str16(part);
    } else {
        println!(
            "ERROR: ln:{} Unhandled builtin function variant `{}`.",
            part.ln_no, part.next);
        return true;
    }
}
