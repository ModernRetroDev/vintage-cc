#[allow(dead_code)]
pub struct RunCfg {
    pub help: bool,
    pub build: bool,
    pub init: bool,
    pub run: bool,
    pub version: bool,
    pub debug: bool,
    pub debug_lvl: u8,
    pub level: Option<String>,
    pub srcfile: Option<String>,
    pub target: Option<String>,
    pub arch: Option<String>,
}

pub fn get_single_runcfg(
    level: &str,
    target: &str,
    arch: &str,
    dbg: bool,
    dbg_lvl: u8,
    srcfile: &str,
) -> RunCfg {
    return RunCfg {
        help: false,
        build: false,
        init: false,
        run: false,
        version: false,
        debug: dbg,
        debug_lvl: dbg_lvl,
        level: Some(level.to_string()),
        srcfile: Some(srcfile.to_string()),
        target: Some(target.to_string()),
        arch: Some(arch.to_string()),
    };
}

pub fn show_usage() {
    println!("Usage: vintagecc [OPTION]... FILE");
    println!("Compiler for Vintage language code.");
    println!("Example: vintagecc -t x16 -l vll hello.vll");
    println!();
    println!("Options:");
    println!("  -h, --help        Show help/usage info (this text)");
    println!("  -b, --build       Compile program described by a `vbld` file");
    println!("  --ndebug          No debug; disables runtime error messages");
    println!("  --init            Initialize a new project directory and files");
    println!("  --debug_lvl=DBL   Set debug level (1-9); 1=all msgs, 9=least msgs");
    println!("  -l, --level=LVL   LVL is the compilation level: [vll, vhl]");
    println!("  -r, --run         Compile & run program described by a `vbld` file");
    println!("  -t, --target=TGT  TGT is the target platform: [c64, f256k, x16]");
    println!("  -a, --arch=ARCH   ARCH is the target architecture: [6502, 65816]");
    println!("  -v, --version     Print the compiler version number");
    println!();
}

pub fn process_args(args: Vec<String>) -> Option<RunCfg> {
    let cfg: RunCfg;
    let mut shortexp: String = "".to_string();
    //
    let mut help: bool = false;
    let mut build: bool = false;
    let mut init: bool = false;
    let mut run: bool = false;
    let mut version: bool = false;
    let mut debug: bool = true;
    let mut debug_lvl: u8 = 1;
    let mut level: Option<String> = None;
    let mut srcfile: Option<String> = None;
    let mut target: Option<String> = None;
    let mut arch: Option<String> = None;

    if args.len() == 1 {
        show_usage();
        return None;
    }

    for arg in &args[1..] {
        if shortexp == "" {
            if arg.starts_with("--") {
                // long-flag
                if arg == "--build" {
                    build = true;
                    continue;
                }
                if arg == "--ndebug" {
                    debug = false;
                    continue;
                }
                if arg == "--help" {
                    help = true;
                    continue;
                }
                if arg == "--init" {
                    init = true;
                    continue;
                }
                if arg == "--run" {
                    run = true;
                    continue;
                }
                if arg == "--version" {
                    version = true;
                    continue;
                }
                if arg.starts_with("--debug_lvl=") {
                    let debug_lvl_str: String = arg[12..].to_string();
                    debug_lvl = match debug_lvl_str.parse::<u8>() {
                        Ok(dbglvl) => dbglvl,
                        Err(_) => {
                            println!(
                                "ERROR: Invalid value `{}`, for `--debug_lvl`.",
                                debug_lvl_str
                            );
                            return None;
                        }
                    };
                    continue;
                }
                if arg.starts_with("--arch=") {
                    arch = Some(arg[7..].to_string());
                    continue;
                }
                if arg.starts_with("--level=") {
                    level = Some(arg[8..].to_string());
                    continue;
                }
                if arg.starts_with("--target=") {
                    target = Some(arg[9..].to_string());
                    continue;
                }

                println!("ERROR: Unsupported argument option `{}`.", arg);
                return None;
            } else if arg.starts_with("-") {
                // short-flag
                match &arg[..] {
                    "-a" => {
                        shortexp = "-a".to_string();
                        continue;
                    }
                    "-b" => {
                        build = true;
                        continue;
                    }
                    "-h" => {
                        help = true;
                        continue;
                    }
                    "-l" => {
                        shortexp = "-l".to_string();
                        continue;
                    }
                    "-r" => {
                        run = true;
                        continue;
                    }
                    "-v" => {
                        version = true;
                        continue;
                    }
                    "-t" => {
                        shortexp = "-t".to_string();
                        continue;
                    }
                    _ => {
                        println!("ERROR: Unsupported argument option `{}`.", arg);
                        return None;
                    }
                }
            } else {
                match srcfile {
                    Some(_) => {
                        println!(
                            "ERROR: Only one unmatched argument supported; got `{}`.",
                            arg
                        );
                        return None;
                    }
                    None => {
                        srcfile = Some(arg.clone());
                    }
                }
            }
        } else {
            if arg.starts_with("-") {
                println!(
                    "ERROR: Expected value for short-flag `{}`; not `{}`.",
                    shortexp, arg
                );
                return None;
            }

            match &shortexp[..] {
                "-a" => {
                    arch = Some(arg.clone());
                }
                "-l" => {
                    level = Some(arg.clone());
                }
                "-t" => {
                    target = Some(arg.clone());
                }
                _ => {
                    println!("ERROR: Unexpected value for short-flag `{}`.", shortexp);
                    return None;
                }
            }
            shortexp = "".to_string();
        }
    }

    if version {
        // just print the compiler version number
    } else if srcfile.is_none() {
        show_usage();
        return None;
    }

    cfg = RunCfg {
        help,
        build,
        init,
        run,
        version,
        debug,
        debug_lvl,
        level,
        srcfile,
        target,
        arch,
    };
    return Some(cfg);
}
