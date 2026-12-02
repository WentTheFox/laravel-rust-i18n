use std::path::PathBuf;
use std::process::ExitCode;

use laravel_rust_i18n::convert::{Options, convert_directory};

const USAGE: &str = "\
Usage: laravel-rust-i18n convert <PHP_LANG_DIR> <JSON_LANG_DIR> [options]

Converts lang/<locale>/<file>.php to ICU MessageFormat JSON, lang/<locale>/<file>.json.

Options:
  --skip <a,b>        file names (without .php) to leave out, e.g. validation,passwords
  --count-name <n>    the placeholder Laravel fills with a plural's number (default: count)
  --single-file       write one <locale>/_index.json per locale instead of one JSON file per PHP file
  --overwrite         replace JSON files that already exist (they are kept by default)
  --strict            exit with status 1 when any message needs review
  -h, --help          show this help";

fn main() -> ExitCode {
    let mut arguments = std::env::args().skip(1);

    match arguments.next().as_deref() {
        Some("convert") => convert(arguments.collect()),
        Some("-h" | "--help") | None => {
            println!("{USAGE}");
            ExitCode::SUCCESS
        }
        Some(other) => {
            eprintln!("unknown command `{other}`\n\n{USAGE}");
            ExitCode::from(2)
        }
    }
}

fn convert(arguments: Vec<String>) -> ExitCode {
    let mut options = Options::default();
    let mut strict = false;
    let mut directories = Vec::new();
    let mut arguments = arguments.into_iter();

    while let Some(argument) = arguments.next() {
        match argument.as_str() {
            "--skip" => match arguments.next() {
                Some(list) => options.skip = list.split(',').map(str::to_owned).collect(),
                None => return usage_error("--skip needs a value"),
            },
            "--count-name" => match arguments.next() {
                Some(name) => options.count_name = name,
                None => return usage_error("--count-name needs a value"),
            },
            "--single-file" => options.single_file = true,
            "--overwrite" => options.overwrite = true,
            "--strict" => strict = true,
            "-h" | "--help" => {
                println!("{USAGE}");
                return ExitCode::SUCCESS;
            }
            flag if flag.starts_with('-') => {
                return usage_error(&format!("unknown option `{flag}`"));
            }
            _ => directories.push(PathBuf::from(argument)),
        }
    }

    let [input, output] = directories.as_slice() else {
        return usage_error("expected an input and an output directory");
    };

    match convert_directory(input, output, &options) {
        Ok(report) => {
            for warning in &report.warnings {
                eprintln!("warning: {warning}");
            }

            println!(
                "{} file(s) written, {} kept, {} message(s) need review",
                report.written.len(),
                report.kept.len(),
                report.warnings.len()
            );

            if strict && !report.warnings.is_empty() {
                ExitCode::FAILURE
            } else {
                ExitCode::SUCCESS
            }
        }
        Err(error) => {
            eprintln!("error: {error}");
            ExitCode::FAILURE
        }
    }
}

fn usage_error(message: &str) -> ExitCode {
    eprintln!("{message}\n\n{USAGE}");
    ExitCode::from(2)
}
