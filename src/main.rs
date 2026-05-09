use std::env;
use std::io::{self, BufRead, Write};
use upfmt::error::UptimeError;
use upfmt::{csv_header, format_csv_row, format_uptime};

#[derive(Debug, PartialEq, Eq)]
enum Mode {
    Single,
    Csv,
    Help,
}

#[derive(Debug, PartialEq, Eq)]
struct Options {
    mode: Mode,
    values: Vec<String>,
}

fn parse_args(args: impl IntoIterator<Item = String>) -> Result<Options, UptimeError> {
    let mut mode = Mode::Single;
    let mut values = Vec::new();
    for arg in args {
        if arg == "--csv" {
            mode = Mode::Csv;
        } else if arg == "--help" || arg == "-h" {
            mode = Mode::Help;
        } else if arg.starts_with('-') {
            return Err(UptimeError::UnknownFlag { flag: arg });
        } else {
            values.push(arg);
        }
    }
    if mode == Mode::Single && values.len() > 1 {
        return Err(UptimeError::UnexpectedArgument { value: values[1].clone() });
    }
    Ok(Options { mode, values })
}

fn usage() -> &'static str {
    "Usage: upfmt [--csv] <seconds>\n       upfmt --csv < seconds.txt\n\nFormats uptime seconds as days, hours, and minutes."
}

fn io_error(error: io::Error) -> UptimeError {
    UptimeError::Io { message: error.to_string() }
}

fn run() -> Result<(), UptimeError> {
    let options = parse_args(env::args().skip(1))?;
    let stdout = io::stdout();
    let mut out = stdout.lock();
    match options.mode {
        Mode::Help => {
            writeln!(out, "{}", usage()).map_err(io_error)?;
        }
        Mode::Single => {
            let value = options.values.first().ok_or(UptimeError::MissingValue { flag: "seconds" })?;
            writeln!(out, "{}", format_uptime(value)?).map_err(io_error)?;
        }
        Mode::Csv => {
            writeln!(out, "{}", csv_header()).map_err(io_error)?;
            if options.values.is_empty() {
                let stdin = io::stdin();
                for line in stdin.lock().lines() {
                    let line = line.map_err(io_error)?;
                    let value = line.trim();
                    if value.is_empty() {
                        continue;
                    }
                    writeln!(out, "{}", format_csv_row(value)?).map_err(io_error)?;
                }
            } else {
                for value in &options.values {
                    writeln!(out, "{}", format_csv_row(value)?).map_err(io_error)?;
                }
            }
        }
    }
    Ok(())
}

fn main() {
    if let Err(error) = run() {
        eprintln!("error: {error}");
        std::process::exit(error.exit_code());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(values: &[&str]) -> Vec<String> {
        values.iter().map(|value| value.to_string()).collect()
    }

    #[test]
    fn parses_single_value() {
        let parsed = parse_args(args(&["93784"])).unwrap();
        assert_eq!(parsed.mode, Mode::Single);
        assert_eq!(parsed.values, vec!["93784"]);
    }

    #[test]
    fn parses_csv_mode() {
        let parsed = parse_args(args(&["--csv", "60", "120"])).unwrap();
        assert_eq!(parsed.mode, Mode::Csv);
        assert_eq!(parsed.values.len(), 2);
    }

    #[test]
    fn rejects_unknown_flag() {
        assert!(matches!(parse_args(args(&["--wat"])), Err(UptimeError::UnknownFlag { .. })));
    }
}
