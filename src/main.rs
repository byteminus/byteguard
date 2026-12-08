#![forbid(unsafe_code)]

use byteguard::{compare, Inventory};
use std::env;
use std::fs;
use std::path::Path;
use std::process::ExitCode;

const USAGE: &str = "Usage: byteguard <reviewed-policy.tsv> <current-routes.tsv>\n\
Exit codes: 0 match, 1 policy differences, 2 input or usage error.";

fn load(path: &Path) -> Result<Inventory, String> {
    let input = fs::read_to_string(path).map_err(|err| format!("{}: {err}", path.display()))?;
    Inventory::parse(&input).map_err(|err| format!("{}: {err}", path.display()))
}

fn main() -> ExitCode {
    let args: Vec<_> = env::args_os().skip(1).collect();
    if args.len() == 1 && (args[0] == "--help" || args[0] == "-h") {
        println!("{USAGE}");
        return ExitCode::SUCCESS;
    }
    if args.len() != 2 {
        eprintln!("{USAGE}");
        return ExitCode::from(2);
    }
    let (expected, actual) = match (load(Path::new(&args[0])), load(Path::new(&args[1]))) {
        (Ok(expected), Ok(actual)) => (expected, actual),
        (Err(err), _) | (_, Err(err)) => {
            eprintln!("byteguard: {err}");
            return ExitCode::from(2);
        }
    };
    let findings = compare(&expected, &actual);
    if findings.is_empty() {
        println!("OK: {} reviewed routes match", expected.len());
        ExitCode::SUCCESS
    } else {
        for finding in &findings {
            println!("{finding}");
        }
        println!("FAIL: {} policy difference(s)", findings.len());
        ExitCode::from(1)
    }
}
