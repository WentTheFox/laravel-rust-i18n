use std::path::PathBuf;
use std::process::ExitCode;

use laravel_rust_i18n::convert::{Error, Options, Report, convert_directory};
use laravel_rust_i18n::crowdin;
use laravel_rust_i18n::upgrade::upgrade_directory;

const USAGE: &str = "\
Usage: laravel-rust-i18n convert <PHP_LANG_DIR> <LANG_DIR> [options]
       laravel-rust-i18n upgrade <LANG_DIR> [options]
       laravel-rust-i18n crowdin split <LANG_DIR> <CROWDIN_DIR> [options]
       laravel-rust-i18n crowdin merge <CROWDIN_DIR> <LANG_DIR> [options]

convert   adds Laravel's lang/<locale>/<file>.php to lang/<locale>.json
crowdin split  writes each language as <locale>.json and, for plurals, <locale>.xml (Android), to upload to Crowdin
crowdin merge  writes lang/<locale>.json from the files Crowdin sends back
upgrade   merges the ICU files of version 0.9 and earlier, lang/<locale>/*.json, into lang/<locale>.json

Options:
  --skip <a,b>         file or namespace names to leave out
  --source-locale <l>  the language of the source messages (default: en)
  --count-name <n>     the placeholder Laravel fills with a plural's number (default: count)
  --english-keys <a,b> convert: files keyed by their English text (default: auth,pagination,passwords,validation)
  --overwrite          convert: replace messages <locale>.json already has (they are kept by default)
  --strict             exit with status 1 when any message needs review
  -h, --help           show this help";

fn main() -> ExitCode {
    let mut arguments = std::env::args().skip(1);
    let mut command = arguments.next();

    if command.as_deref() == Some("crowdin") {
        command = arguments.next().map(|action| format!("crowdin {action}"));
    }

    let mut options = Options::default();
    let mut strict = false;
    let mut directories = Vec::new();
    let list = |value: String| {
        value
            .split(',')
            .filter(|item| !item.is_empty())
            .map(str::to_owned)
            .collect()
    };

    while let Some(argument) = arguments.next() {
        let mut value = || arguments.next().ok_or(format!("{argument} needs a value"));
        let parsed = match argument.as_str() {
            "--skip" => value().map(|value| options.skip = list(value)),
            "--english-keys" => value().map(|value| options.english_keys = list(value)),
            "--source-locale" => value().map(|value| options.source_locale = value),
            "--count-name" => value().map(|value| options.count_name = value),
            "--overwrite" => {
                options.overwrite = true;
                Ok(())
            }
            "--strict" => {
                strict = true;
                Ok(())
            }
            "-h" | "--help" => return help(),
            flag if flag.starts_with('-') => Err(format!("unknown option `{flag}`")),
            _ => {
                directories.push(PathBuf::from(&argument));
                Ok(())
            }
        };

        if let Err(message) = parsed {
            return usage_error(&message);
        }
    }

    match (command.as_deref(), directories.as_slice()) {
        (Some("convert"), [input, output]) => {
            report(convert_directory(input, output, &options), strict)
        }
        (Some("upgrade"), [directory]) => report(upgrade_directory(directory, &options), strict),
        (Some("crowdin split"), [lang, directory]) => {
            report(crowdin::split(lang, directory, &options), strict)
        }
        (Some("crowdin merge"), [directory, lang]) => {
            report(crowdin::merge(directory, lang, &options), strict)
        }
        (Some("-h" | "--help") | None, _) => help(),
        (Some("convert" | "upgrade" | "crowdin split" | "crowdin merge"), _) => {
            usage_error("wrong number of directories")
        }
        (Some(other), _) => usage_error(&format!("unknown command `{other}`")),
    }
}

fn report(result: Result<Report, Error>, strict: bool) -> ExitCode {
    match result {
        Ok(report) => {
            for warning in &report.warnings {
                eprintln!("warning: {warning}");
            }

            println!(
                "{} file(s) written, {} message(s) need review",
                report.written.len(),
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

fn help() -> ExitCode {
    println!("{USAGE}");
    ExitCode::SUCCESS
}

fn usage_error(message: &str) -> ExitCode {
    eprintln!("{message}\n\n{USAGE}");
    ExitCode::from(2)
}
