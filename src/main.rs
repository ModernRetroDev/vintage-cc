mod errmsg;
mod process_build;
mod process_init;
mod process_run;
mod process_vhl;
mod process_vll;
mod runconfig;
mod vhl;
mod vll;

use process_build::process_build;
use process_init::process_init;
use process_run::process_run;
use process_vhl::process_vhl;
use process_vll::process_vll;
use std::env;

static VERSION: &str = "2026.12.30";

fn init() {
    process_vhl::init();
}

fn main() {
    let args: Vec<_> = env::args().collect();

    init();

    let runcfg: runconfig::RunCfg = match runconfig::process_args(args) {
        Some(cfg) => cfg,
        None => {
            return;
        }
    };

    if runcfg.version {
        println!("vintagecc version {}", VERSION);
        return;
    }

    if runcfg.init {
        process_init(runcfg);
        return;
    }

    if runcfg.run {
        if process_build(&runcfg) {
            std::process::exit(1);
        }
        if process_run(&runcfg) {
            std::process::exit(1);
        }
        return;
    } else if runcfg.build {
        if process_build(&runcfg) {
            std::process::exit(1);
        }
        return;
    }

    match &runcfg.level {
        Some(lvl) => match &lvl[..] {
            "vll" => {
                if process_vll(runcfg, true) {
                    std::process::exit(1);
                }
                return;
            }
            "vhl" => {
                if process_vhl(runcfg) {
                    std::process::exit(1);
                }
                return;
            }
            _ => {
                println!("ERROR: Unsupported compilation level `{}`.", lvl);
                std::process::exit(1);
            }
        },
        None => {
            let srcfile: String = runcfg.srcfile.clone().unwrap();

            if srcfile.ends_with(".vll") {
                if process_vll(runcfg, true) {
                    std::process::exit(1);
                }
                return;
            } else if srcfile.ends_with(".vnt") {
                if process_vhl(runcfg) {
                    std::process::exit(1);
                }
            }
        }
    }
}
