use std::fs;
use std::io::Error;
use std::io::Write;
use std::path::Path;

use crate::errmsg::{errmsg_nofile, VError};
use crate::runconfig;

fn create_vbld_file(
    project_name: &str,
    platform: &str,
    arch_in: &str,
) -> core::result::Result<(), VError> {
    let src_path: String = format!("{}/{}.vbld", project_name, project_name);
    let mut file = match fs::File::create(&src_path) {
        Ok(f) => f,
        Err(_) => {
            errmsg_nofile(&format!("Failed to open `{}` file for writing.", src_path));
            return Err(VError::Handled);
        }
    };
    let mut arch: String = "".to_string();
    let mut final_lang: String = "".to_string();
    let mut final_step: String = "".to_string();
    let mut emulator: String = "".to_string();
    let mut emulator_opt_args: String = "".to_string();

    let bin_name: String = match &platform[..] {
        "c64" => {
            emulator_opt_args = match std::env::var("VINTAGECC_DEFAULT_C64_EMULATOR_OPT_ARGS") {
                Ok(v) => v.clone(),
                Err(_) => "".to_string(),
            };
            arch = "6510".to_string();
            final_lang = "asm".to_string();
            final_step = "cc65".to_string();
            emulator = "vice_c64".to_string();
            format!("{}.PRG", project_name.to_uppercase())
        }
        "f256k" => {
            emulator_opt_args = match std::env::var("VINTAGECC_DEFAULT_F256K_EMULATOR_OPT_ARGS") {
                Ok(v) => v.clone(),
                Err(_) => "".to_string(),
            };
            arch = "6502".to_string();
            final_lang = "asm".to_string();
            final_step = "cc65".to_string();
            emulator = "f256k_emu".to_string();
            format!("{}.pgx", project_name)
        }
        "x16" => {
            emulator_opt_args = match std::env::var("VINTAGECC_DEFAULT_X16_EMULATOR_OPT_ARGS") {
                Ok(v) => v.clone(),
                Err(_) => "".to_string(),
            };
            match &arch_in[..] {
                "6502" | "65816" => arch = arch_in.to_string(),
                "" => arch = "6502".to_string(),
                _ => {
                    errmsg_nofile(&format!(
                        "Unsupported ARCH `{}` for target `{}`.",
                        arch_in, platform
                    ));
                    return Err(VError::Handled);
                }
            }

            final_lang = "asm".to_string();
            final_step = "cc65".to_string();
            emulator = "x16emu".to_string();
            format!("{}.PRG", project_name.to_uppercase())
        }
        _ => {
            // return Err(std::io::Error);
            "".to_string()
        }
    };

    file.write(format!("# Vintage Code Project -- Build Description\n").as_bytes())?;
    file.write(b"\n")?;
    file.write(format!("project    = \"{}\"\n", project_name).as_bytes())?;
    file.write(format!("executable = \"{}\"\n", bin_name).as_bytes())?;
    file.write(format!("platform   = \"{}\"\n", platform).as_bytes())?;
    file.write(format!("arch       = \"{}\"\n", arch).as_bytes())?;
    file.write(format!("final_lang = \"{}\"\n", final_lang).as_bytes())?;
    file.write(format!("final_step = \"{}\"\n", final_step).as_bytes())?;
    file.write(b"debug      = true\n")?;
    file.write(b"debug_lvl  = 1\n")?;
    file.write(b"# ^^^ DEBUG LEVEL (1-9): 1 = most verbose; 9 = least verbose\n")?;
    file.write(b"\n")?;
    file.write(b"# The following options are used with `vintagecc --run`:\n")?;
    file.write(format!("emulator           = \"{}\"\n", emulator).as_bytes())?;
    file.write(format!("emulator_opt_args  = [{}]\n", emulator_opt_args).as_bytes())?;
    file.write(format!("emulator_kill_time = 0\n").as_bytes())?;
    file.write(b"\n")?;
    file.write(b"# NOTE: Order of source files is very important.\n")?;
    file.write(b"sources = [\n")?;
    file.write(format!("    \"main_{}.vnt\",\n", project_name).as_bytes())?;
    file.write(b"]\n")?;

    Ok(())
}

fn create_src_main(project_name: &str) -> core::result::Result<(), Error> {
    let src_path: String = format!("{}/main_{}.vnt", project_name, project_name);
    let mut file = fs::File::create(&src_path)?;

    file.write(format!("// Main source file for project: {}\n", project_name).as_bytes())?;
    file.write(b"\n")?;
    file.write(b"fn main() {\n")?;
    file.write(b"    println(\"Hello World!\");\n")?;
    file.write(b"}\n")?;

    Ok(())
}

pub fn process_init(cfg: runconfig::RunCfg) {
    let platform = match cfg.target {
        Some(ref tgt) => tgt.clone(),
        None => {
            println!("ERROR: When initializing a project, a target platform must be specified");
            println!("       using `-t` or `--target`. Check `--help` for details.");
            return;
        }
    };
    let arch = match cfg.arch {
        Some(ref a) => a.clone(),
        None => "".to_string(),
    };

    let project_name: String = cfg.srcfile.clone().unwrap();

    //------------------------------------------------------------------------//
    // Check that the platform target is one that is supported.               //
    //------------------------------------------------------------------------//
    match &platform[..] {
        "c64" => {}
        "f256k" => {}
        "x16" => {}
        _ => {
            println!(
                "ERROR: Unsupported target platform `{}` provided for initialization.",
                &platform
            );
            return;
        }
    }

    //------------------------------------------------------------------------//
    // Check that a folder of the desired project name doesn't already exist  //
    //------------------------------------------------------------------------//
    let project_path = Path::new(&project_name);
    if project_path.exists() && project_path.is_dir() {
        println!(
            "ERROR: Failed to create project `{}`. A directory of that name already exists.",
            &project_name
        );
        return;
    }

    //------------------------------------------------------------------------//
    // Create a new directory to contain the initialized project.             //
    //------------------------------------------------------------------------//
    match fs::create_dir(&project_name) {
        Ok(_) => {}
        Err(_) => {
            println!(
                "ERROR: Failed to create project directory `{}`.",
                &project_name
            );
            return;
        }
    }

    if create_src_main(&project_name).is_err() {
        println!(
            "ERROR: Failed to create main source file for `{}`.",
            &project_name
        );
        return;
    }

    if create_vbld_file(&project_name, &platform, &arch).is_err() {
        println!(
            "ERROR: Failed to create `vbld` file for `{}`.",
            &project_name
        );
        return;
    }

    println!("Initialized New {} Project: `{}`", platform, project_name)
}
