use colored::Colorize;
use serde;
use std::fs;
use std::fs::File;
use std::io;
use std::io::Write;
use std::path::Path;
use std::process::Command;
use std::{thread, time};

use crate::errmsg;
use crate::runconfig;

#[derive(serde::Deserialize)]
struct BuildDesc {
    project: String,
    executable: String,
    // platform:   String,
    // arch:       String,
    // final_lang: String,
    // final_step: String,
    //
    emulator: String,
    emulator_opt_args: Vec<String>,
    emulator_kill_time: u64,
    //
    // sources:    Vec<String>,
}

fn run_c64_emu(build: &BuildDesc) -> bool {
    //------------------------------------------------------------------------//
    // Make sure `dtools` is installed and accessible within the path.        //
    //------------------------------------------------------------------------//
    let mut dtools_arg_list: Vec<String> = vec!["--version".to_string()];
    if Command::new("dtools")
        .args(dtools_arg_list)
        .output()
        .is_err()
    {
        errmsg::errmsg_nofile(&format!("Program `dtools` not available in PATH; get it from `https://github.com/ModernRetroDev/dtools`."));
        return true;
    }

    let vice_arg_list: Vec<String> = vec!["--version".to_string()];
    if Command::new("vice_c64")
        .args(vice_arg_list)
        .output()
        .is_err()
    {
        errmsg::errmsg_nofile(&format!("Program `vice_c64` not available in PATH."));
        return true;
    }

    let exec_name: String = build.executable.clone();
    if !exec_name.ends_with(".PRG") {
        errmsg::errmsg_nofile(&format!(
            "Emulation of c64 executables only supported for `*.PRG`; got `{}`",
            exec_name
        ));
        return true;
    }

    let path_len = exec_name.len();
    let d64_path = format!("{}.d64", &exec_name[..path_len - 4]);

    // create the d64 disk image
    dtools_arg_list = vec![
        "create".to_string(),
        "-f".to_string(),
        d64_path.clone(),
        "-t".to_string(),
        "35".to_string(),
    ];
    if Command::new("dtools")
        .args(dtools_arg_list)
        .output()
        .is_err()
    {
        errmsg::errmsg_nofile(&format!("Failed to create `{}` using `dtools`.", d64_path));
        return true;
    }

    // format the d64 disk image
    dtools_arg_list = vec![
        "format".to_string(),
        "-f".to_string(),
        d64_path.clone(),
        "-n".to_string(),
        "VINTAGE".to_string(),
        "-i".to_string(),
        "01".to_string(),
    ];
    if Command::new("dtools")
        .args(dtools_arg_list)
        .output()
        .is_err()
    {
        errmsg::errmsg_nofile(&format!("Failed to format `{}` using `dtools`.", d64_path));
        return true;
    }

    // insert the PRG into the d64 disk image
    dtools_arg_list = vec![
        "insert".to_string(),
        "-f".to_string(),
        d64_path.clone(),
        "-n".to_string(),
        exec_name.clone(),
        "-i".to_string(),
        exec_name.clone(),
    ];
    if Command::new("dtools")
        .args(dtools_arg_list)
        .output()
        .is_err()
    {
        errmsg::errmsg_nofile(&format!(
            "Failed to insert `{}` into `{}` using `dtools`.",
            exec_name, d64_path
        ));
        return true;
    }

    //------------------------------------------------------------------------//
    // Run the program within the emulator                                    //
    //------------------------------------------------------------------------//
    let mut arg_list: Vec<String> = vec![];

    for arg in &build.emulator_opt_args {
        arg_list.push(arg.to_string());
    }
    arg_list.push("-loglimit".to_string());
    arg_list.push("0".to_string());
    arg_list.push(exec_name.clone());

    if build.emulator_kill_time != 0 {
        errmsg::warnmsg("VBLD option `emulator_kill_time` not supported for emulator `vice_c64`.");
    }

    let output = match Command::new("vice_c64").args(arg_list).output() {
        Ok(outp) => outp,
        Err(_) => {
            errmsg::errmsg_nofile(&format!(
                "Failed to run `vice_c64` command; is it installed?"
            ));
            return true;
        }
    };

    if !output.status.success() {
        io::stdout().write_all(&output.stdout).unwrap();
        io::stderr().write_all(&output.stderr).unwrap();
        return true;
    }
    return false;
}

fn run_f256k_emu(build: &BuildDesc) -> bool {
    let alignment = "1048576";
    let exec_name: String = build.executable.clone();
    if !exec_name.ends_with(".pgx") {
        errmsg::errmsg_nofile(&format!(
            "Emulation of f256k executables only supported for `.pgx`; got `{}`",
            exec_name
        ));
        return true;
    }

    let path_len = exec_name.len();
    let sd_image_path = format!("{}.img", &exec_name[..path_len - 4]);

    //------------------------------------------------------------------------//
    // Build the SD CARD image before running it                              //
    //------------------------------------------------------------------------//
    // Create an empty image file
    let dd_arg_list: Vec<String> = vec![
        "if=/dev/zero".to_string(),
        format!("of={sd_image_path}"),
        "bs=1M".to_string(),
        "count=32".to_string(),
    ];
    if Command::new("dd").args(dd_arg_list).output().is_err() {
        errmsg::errmsg_nofile(&format!("Failed to run `dd` command; is it installed?"));
        return true;
    }

    // Partition the image file as mark it as fat32
    let parted_arg_list: Vec<String> = vec![
        sd_image_path.clone(),
        "mklabel".to_string(),
        "msdos".to_string(),
        "mkpart".to_string(),
        "primary".to_string(),
        "fat32".to_string(),
        "1MiB".to_string(),
        "31MiB".to_string(),
    ];

    if Command::new("parted")
        .args(parted_arg_list)
        .output()
        .is_err()
    {
        errmsg::errmsg_nofile(&format!("Failed to run `parted` command; is it installed?"));
        return true;
    }

    // Format the new partition as fat32
    let mformat_arg_list: Vec<String> = vec![
        "-F".to_string(),
        "-i".to_string(),
        format!("{sd_image_path}@@{alignment}"),
        "::".to_string(),
    ];
    if Command::new("mformat")
        .args(mformat_arg_list)
        .output()
        .is_err()
    {
        errmsg::errmsg_nofile(&format!(
            "Failed to run `mformat` command; is it installed?"
        ));
        return true;
    }

    //------------------------------------------------------------------------//
    // Add the executable to the image                                        //
    //------------------------------------------------------------------------//
    let mcopy_arg_list: Vec<String> = vec![
        "-i".to_string(),
        format!("{sd_image_path}@@{alignment}"),
        exec_name.clone(),
        "::".to_string(),
    ];
    if Command::new("mcopy").args(mcopy_arg_list).output().is_err() {
        errmsg::errmsg_nofile(&format!("Failed to run `mcopy` command; is it installed?"));
        return true;
    }

    //------------------------------------------------------------------------//
    // Create a lua launch script.                                            //
    //------------------------------------------------------------------------//
    let mut outfile = match File::create("launch.lua") {
        Ok(f) => f,
        Err(_) => {
            errmsg::errmsg_nofile(&format!("Failed to create file `launch.lua`."));
            return true;
        }
    };

    if writeln!(
        outfile,
        "manager.machine.natkeyboard:post('/- {exec_name}\\n')\n"
    )
    .is_err()
    {
        errmsg::errmsg_nofile(&format!("Failed to write content to `launch.lua`."));
        return true;
    }

    //------------------------------------------------------------------------//
    // Run the program within the emulator                                    //
    //------------------------------------------------------------------------//
    let mut arg_list: Vec<String> = vec![];

    for arg in &build.emulator_opt_args {
        arg_list.push(arg.to_string());
    }
    arg_list.push("-skip_gameinfo".to_string());
    arg_list.push("-harddisk".to_string());
    arg_list.push(sd_image_path.clone());
    arg_list.push("-autoboot_delay".to_string());
    arg_list.push("1".to_string());
    arg_list.push("-autoboot_script".to_string());
    arg_list.push("launch.lua".to_string());

    if build.emulator_kill_time == 0 {
        let output = match Command::new("f256k_emu").args(arg_list).output() {
            Ok(outp) => outp,
            Err(_) => {
                errmsg::errmsg_nofile(&format!(
                    "Failed to run `f256k_emu` command; is it installed?"
                ));
                return true;
            }
        };

        if !output.status.success() {
            io::stdout().write_all(&output.stdout).unwrap();
            io::stderr().write_all(&output.stderr).unwrap();
            return true;
        }
    } else {
        let mut elapsed: u64 = 0;
        let one_second = time::Duration::from_millis(1000);

        if let Ok(mut child) = Command::new("f256k_emu").args(arg_list).spawn() {
            loop {
                if elapsed >= build.emulator_kill_time {
                    match child.kill() {
                        Ok(_) => {}
                        Err(e) => {
                            println!(" * Failed to kill process: {}", e);
                        }
                    }
                    break;
                }

                thread::sleep(one_second);
                elapsed += 1;
            }
        }
    }
    return false;
}

fn run_x16emu(build: &BuildDesc) -> bool {
    let mut arglist: Vec<String> = vec![];

    for arg in &build.emulator_opt_args {
        arglist.push(arg.to_string());
    }
    arglist.push("-prg".to_string());
    arglist.push(build.executable.clone());
    arglist.push("-run".to_string());

    if build.emulator_kill_time == 0 {
        let output = Command::new("x16emu")
            .args(arglist)
            .output()
            .expect("failed to execute process");

        if !output.status.success() {
            io::stdout().write_all(&output.stdout).unwrap();
            io::stderr().write_all(&output.stderr).unwrap();
            return true;
        }
    } else {
        let mut elapsed: u64 = 0;
        let one_second = time::Duration::from_millis(1000);

        if let Ok(mut child) = Command::new("x16emu").args(arglist).spawn() {
            loop {
                if elapsed >= build.emulator_kill_time {
                    match child.kill() {
                        Ok(_) => {}
                        Err(e) => {
                            println!(" * Failed to kill process: {}", e);
                        }
                    }
                    break;
                }

                thread::sleep(one_second);
                elapsed += 1;
            }
        }
    }
    return false;
}

impl BuildDesc {
    // fn show(&self) {
    //     println!("project:    `{}`", self.project);
    //     println!("executable: `{}`", self.executable);
    //     println!("platform:   `{}`", self.platform);
    //     println!("arch:       `{}`", self.arch);
    //     println!("final_lang: `{}`", self.final_lang);
    //     println!("final_step: `{}`", self.final_step);
    //     println!("emulator:   `{}`", self.emulator);
    //     println!("emulator_opt_args:");
    //     for arg in &self.emulator_opt_args {
    //         println!(" - `{}`", arg);
    //     }
    //     println!("emulator_kill_time: `{}`", self.emulator_kill_time);
    //     println!("sources:");
    //     for src in &self.sources {
    //         println!(" - `{}`", src);
    //     }
    //     println!();
    // }

    fn run(&self) -> bool {
        match &self.emulator[..] {
            "vice_c64" => {
                if run_c64_emu(&self) {
                    return true;
                }
            }
            "f256k_emu" => {
                if run_f256k_emu(&self) {
                    return true;
                }
            }
            "x16emu" => {
                if run_x16emu(&self) {
                    return true;
                }
            }
            _ => {
                println!(
                    "    Aborting due to unhandled emulator: `{}`",
                    self.emulator
                );
                return true;
            }
        }

        println!(
            "    {}{}",
            format!("Finished").bold().truecolor(115, 196, 143),
            format!(" running project executable: `{}`", self.executable)
        );

        return false;
    }
}

pub fn process_run(cfg: &runconfig::RunCfg) -> bool {
    let vbld_fname: String = cfg.srcfile.clone().unwrap();

    //------------------------------------------------------------------------//
    // Check that the specified build description actually exists.            //
    //------------------------------------------------------------------------//
    let bld_desc_path = Path::new(&vbld_fname);
    if !bld_desc_path.exists() {
        errmsg::errmsg_nofile(&format!(
            "Specified build description file `{}`, does not exist.",
            &vbld_fname
        ));
        return true;
    } else if bld_desc_path.is_dir() {
        errmsg::errmsg_nofile(&format!(
            "Build description must be a file not a folder, got `{}`.",
            &vbld_fname
        ));
        return true;
    }
    if !vbld_fname.ends_with(".vbld") {
        errmsg::errmsg_nofile(&format!(
            "Build description files must end with `.vbld`, got `{}`.",
            &vbld_fname
        ));
        return true;
    }

    let vbld_text: String = match fs::read_to_string(&vbld_fname) {
        Ok(txt) => txt,
        Err(_) => {
            errmsg::errmsg_nofile(&format!(
                "Failed to read contents of build description file, `{}`.",
                &vbld_fname
            ));
            return true;
        }
    };

    let bld_desc: BuildDesc = match toml::from_str(&vbld_text) {
        Ok(ok_toml) => ok_toml,
        Err(emsg) => {
            errmsg::errmsg_nofile(&format!(
                "Failed to deserialize TOML input in file `{}`.",
                &vbld_fname
            ));
            println!("       See following error message for details:");
            println!("       {}", emsg);
            return true;
        }
    };

    println!(
        "{}{}",
        format!("Running").bold().truecolor(115, 196, 143),
        format!(": Project `{}`...", bld_desc.project)
    );

    if bld_desc.run() {
        return true;
    }
    return false;
}
