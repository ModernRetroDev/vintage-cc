use colored::Colorize;
use serde;
use std::fs;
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
            "x16emu" => {
                let mut arglist: Vec<String> = vec![];

                for arg in &self.emulator_opt_args {
                    arglist.push(arg.to_string());
                }
                arglist.push("-prg".to_string());
                arglist.push(self.executable.clone());
                arglist.push("-run".to_string());

                if self.emulator_kill_time == 0 {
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
                            if elapsed >= self.emulator_kill_time {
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
