use colored::Colorize;
use serde;
use std::fs;
use std::fs::File;
use std::io;
use std::io::Write;
use std::path::Path;
use std::process::Command;

use crate::errmsg;
use crate::process_vhl::process_vhl;
use crate::process_vll::process_vll;
use crate::runconfig;
use crate::runconfig::RunCfg;
use crate::vhl::outputs;

fn f256k_pgxify(pgx_path: &str) -> bool {
    let path_len = pgx_path.len();
    let prg_path = format!("{}.prg", &pgx_path[..path_len - 4]);

    // copy the existing `.pgx` over to `.prg` since that's what it is
    if std::fs::copy(pgx_path, &prg_path).is_err() {
        errmsg::errmsg_nofile(&format!(
            "Failed to copy file `{pgx_path}` to `{prg_path}`."
        ));
        return true;
    }

    // get rid of the existing `.pgx` file
    if std::fs::remove_file(pgx_path).is_err() {
        errmsg::errmsg_nofile(&format!("Failed to remove file `{pgx_path}`."));
        return true;
    }

    // write out the `pgx` file header
    let mut outfile = match File::create(&pgx_path) {
        Ok(f) => f,
        Err(_) => {
            errmsg::errmsg_nofile(&format!("Failed to create file `{pgx_path}`."));
            return true;
        }
    };

    let pgx_header: [u8; 8] = [0x50, 0x47, 0x58, 0x03, 0x00, 0x03, 0x00, 0x00];

    if outfile.write(&pgx_header).is_err() {
        errmsg::errmsg_nofile(&format!("Failed to write pgx header to `{pgx_path}`."));
        return true;
    }

    let prg_bytes: Vec<u8> = match std::fs::read(&prg_path) {
        Ok(bytes) => bytes,
        Err(_) => {
            errmsg::errmsg_nofile(&format!("Failed to read contents of  `{prg_path}`."));
            return true;
        }
    };

    if outfile.write_all(&prg_bytes).is_err() {
        errmsg::errmsg_nofile(&format!("Failed to copy prg data to `{pgx_path}`."));
        return true;
    }
    if outfile.flush().is_err() {
        errmsg::errmsg_nofile(&format!("Failed to flush data to `{pgx_path}`."));
        return true;
    }

    return false;
}

#[derive(serde::Deserialize)]
struct BuildDesc {
    project: String,
    executable: String,
    platform: String,
    arch: String,
    final_lang: String,
    final_step: String,
    debug: bool,
    debug_lvl: u8,
    sources: Vec<String>,
}

impl BuildDesc {
    // fn show(&self) {
    //     println!("project:    `{}`", self.project);
    //     println!("executable: `{}`", self.executable);
    //     println!("platform:   `{}`", self.platform);
    //     println!("arch:       `{}`", self.arch);
    //     println!("final_lang: `{}`", self.final_lang);
    //     println!("final_step: `{}`", self.final_step);
    //     println!("sources:");
    //     for src in &self.sources {
    //         println!(" - `{}`", src);
    //     }
    //     println!();
    // }

    fn compile_vhl(&self) -> bool {
        //--------------------------------------------------------------------//
        // global-block "unused" checks are deferred until the final source   //
        // file is compiled (globals may be `glob`'d and thus marked used in  //
        // any later file).                                                   //
        //--------------------------------------------------------------------//
        if let Some(last_src) = self.sources.last() {
            outputs::set_final_source(last_src);
        }

        for src in &self.sources {
            // println!(" - compiling `{}`", src);
            let runcfg: RunCfg = runconfig::get_single_runcfg(
                "vhl",
                &self.platform,
                &self.arch,
                self.debug,
                self.debug_lvl,
                &src,
            );

            if process_vhl(runcfg) {
                return true;
            }
        }
        return false;
    }

    fn compile_vll(&self) -> bool {
        // println!("compiling vll...");
        let mut final_src: String = "".to_string();
        for src in &self.sources {
            final_src = src.to_string();
        }

        for src in &self.sources {
            let is_final: bool;
            let mut vll_fname: String = src.to_string();

            if vll_fname.ends_with(".vnt") {
                let mut baselen = vll_fname.len();
                if baselen < 4 {
                    println!("ERROR: Invalid source filename, `{}`.", &src);
                    return true;
                }
                baselen -= 4;

                vll_fname = format!("{}.vll", &vll_fname[..baselen]).to_string();
            }
            // println!(" - compiling `{}`", vll_fname);

            let runcfg: RunCfg = runconfig::get_single_runcfg(
                "vll",
                &self.platform,
                &self.arch,
                self.debug,
                self.debug_lvl,
                &vll_fname,
            );

            if *src == final_src[..] {
                is_final = true;
            } else {
                is_final = false;
            }
            if process_vll(runcfg, is_final) {
                return true;
            }
        }
        return false;
    }

    fn compile_final(&self) -> bool {
        let final_suffix: String = match &self.final_lang[..] {
            "asm" => ".s".to_string(),
            _ => {
                errmsg::errmsg_nofile(&format!(
                    "Unsupported final_lang `{}` in build description file.",
                    &self.final_lang
                ));
                return true;
            }
        };

        let mut final_src: String = "".to_string();
        for src in &self.sources {
            final_src = src.to_string();
        }

        // println!("compiling final...");
        for src in &self.sources {
            let mut final_fname: String = src.to_string();
            let basename: String;
            let is_final: bool;

            if final_fname.ends_with(".vnt") {
                let mut baselen = final_fname.len();
                if baselen < 4 {
                    errmsg::errmsg_nofile(&format!("Invalid source filename, `{}`.", &src));
                    return true;
                }
                baselen -= 4;
                basename = final_fname[..baselen].to_string();

                final_fname = format!("{}{}", &basename, final_suffix).to_string();
            } else {
                errmsg::errmsg_nofile(&format!("Source file `{}`, must end with `.vnt`.", &src));
                return true;
            }
            // println!(" - compiling `{}`", final_fname);

            if *src == final_src[..] {
                is_final = true;
            } else {
                is_final = false;
            }

            if is_final {
                if self.final_step == "cc65" {
                    match &self.platform[..] {
                        "c64" => {
                            let output = Command::new("cl65")
                                .args([
                                    "-t",
                                    "c64",
                                    "-o",
                                    &self.executable,
                                    "-l",
                                    &format!("{}.list", basename),
                                    &final_fname,
                                ])
                                .output()
                                .expect("failed to execute process");

                            if !output.status.success() {
                                io::stdout().write_all(&output.stdout).unwrap();
                                io::stderr().write_all(&output.stderr).unwrap();
                                return true;
                            }
                        }
                        "f256k" => {
                            let output = Command::new("cl65")
                                .args([
                                    "-t",
                                    "cx16",
                                    "-o",
                                    &self.executable,
                                    "-l",
                                    &format!("{}.list", basename),
                                    &final_fname,
                                ])
                                .output()
                                .expect("failed to execute process");

                            if !output.status.success() {
                                io::stdout().write_all(&output.stdout).unwrap();
                                io::stderr().write_all(&output.stderr).unwrap();
                                return true;
                            }

                            //------------------------------------------------//
                            // trim off the leading 14 bytes associated with  //
                            // launching binaries on the X16                  //
                            //------------------------------------------------//
                            let prg_bytes = match fs::read(&self.executable) {
                                Ok(b) => b,
                                Err(_) => {
                                    errmsg::errmsg_nofile(&format!(
                                        "Unable to read data from file `{}`.",
                                        &self.executable
                                    ));
                                    return true;
                                }
                            };

                            if fs::write(&self.executable, prg_bytes.get(14..).unwrap_or(&[]))
                                .is_err()
                            {
                                errmsg::errmsg_nofile(&format!(
                                    "Unable to read past 14-byte header from file `{}`.",
                                    &self.executable
                                ));
                                return true;
                            }

                            if self.executable.ends_with(".pgx") {
                                if f256k_pgxify(&self.executable) {
                                    return true;
                                }
                            }
                        }
                        "x16" => {
                            let output = Command::new("cl65")
                                .args([
                                    "-t",
                                    "cx16",
                                    "-o",
                                    &self.executable,
                                    "-l",
                                    &format!("{}.list", basename),
                                    &final_fname,
                                ])
                                .output()
                                .expect("failed to execute process");

                            if !output.status.success() {
                                io::stdout().write_all(&output.stdout).unwrap();
                                io::stderr().write_all(&output.stderr).unwrap();
                                return true;
                            }
                        }
                        _ => {
                            errmsg::errmsg_nofile(&format!(
                                "Unsupported platform `{}` in build description file.",
                                &self.platform
                            ));
                            return true;
                        }
                    }
                }
            }
        }
        return false;
    }

    fn compile(&self) -> bool {
        if self.compile_vhl() {
            println!("    Compilation Failed!");
            return true;
        }
        if self.compile_vll() {
            println!("    Compilation Failed!");
            return true;
        }
        if self.compile_final() {
            println!("    Compilation Failed!");
            return true;
        }

        println!(
            "    {}{}",
            format!("Finished").bold().truecolor(115, 196, 143),
            format!(" compilation; executable is: `{}`", self.executable)
        );

        return false;
    }
}

pub fn process_build(cfg: &runconfig::RunCfg) -> bool {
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
        format!("Compiling").bold().truecolor(115, 196, 143),
        format!(": Project `{}`...", bld_desc.project)
    );

    if bld_desc.compile() {
        return true;
    }
    return false;
}
