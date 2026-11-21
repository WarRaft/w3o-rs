//! `w3o-rs`: checks object collections, splits them into a map's object
//! data files and puts those together. See `usage`.

use std::path::Path;
use std::process::ExitCode;

use w3o_rs::{Collection, KINDS, parse};

fn usage() {
    eprintln!("usage: w3o-rs <file.w3o>                    check: read and write back");
    eprintln!("       w3o-rs --split <file.w3o> <folder>   each kind into <folder>/war3map.w3u ...");
    eprintln!("       w3o-rs --join <folder> <file.w3o>    <folder>/war3map.w3u ... into one");
}

fn run(args: &[&str]) -> Result<(), String> {
    let read = |path: &str| std::fs::read(path).map_err(|e| format!("{path}: {e}"));
    match args {
        ["--split", input, folder] => {
            let c = parse(&read(input)?).map_err(|e| format!("{input}: {e}"))?;
            for kind in KINDS {
                if let Some(data) = c.get(kind) {
                    let out = Path::new(folder).join(format!("war3map.{}", kind.extension()));
                    let bytes = data.to_bytes().map_err(|e| format!("{}: {e}", kind.extension()))?;
                    std::fs::write(&out, bytes).map_err(|e| format!("{}: {e}", out.display()))?;
                    println!("{}", out.display());
                }
            }
            Ok(())
        }
        ["--join", folder, output] => {
            let mut c = Collection::new();
            for kind in KINDS {
                let path = Path::new(folder).join(format!("war3map.{}", kind.extension()));
                if let Ok(bytes) = std::fs::read(&path) {
                    let data = w3abdhqtu_rs::parse(&bytes, kind).map_err(|e| format!("{}: {e}", path.display()))?;
                    c.set(kind, Some(data));
                }
            }
            std::fs::write(output, c.to_bytes().map_err(|e| e.to_string())?).map_err(|e| format!("{output}: {e}"))
        }
        [path] if !path.starts_with('-') => {
            let bytes = read(path)?;
            let c = parse(&bytes).map_err(|e| format!("{path}: {e}"))?;
            if c.to_bytes().ok() != Some(bytes) {
                return Err(format!("{path}: differs after writing"));
            }
            let kinds: Vec<&str> = KINDS.iter().filter(|k| c.get(**k).is_some()).map(|k| k.extension()).collect();
            println!("{path}: {}", if kinds.is_empty() { "empty".into() } else { kinds.join(", ") });
            Ok(())
        }
        _ => {
            usage();
            Err(String::new())
        }
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    match run(&args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            if !e.is_empty() {
                eprintln!("{e}");
            }
            ExitCode::FAILURE
        }
    }
}
