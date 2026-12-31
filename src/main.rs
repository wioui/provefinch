use std::process::ExitCode;

use clap::Parser;

use provefinch::cli::{Cli, json_error, json_usage_error, run};

fn raw_json_flag() -> bool {
    std::env::args().skip(1).any(|arg| arg == "--json")
}

fn print_json(value: &serde_json::Value) {
    match serde_json::to_string(value) {
        Ok(text) => println!("{text}"),
        Err(error) => eprintln!("error: could not serialize JSON output: {error}"),
    }
}

fn main() -> ExitCode {
    let maybe_json = raw_json_flag();
    let cli = match Cli::try_parse() {
        Ok(cli) => cli,
        Err(error) => {
            use clap::error::ErrorKind;
            if matches!(
                error.kind(),
                ErrorKind::DisplayHelp | ErrorKind::DisplayVersion
            ) {
                let _ = error.print();
                return ExitCode::SUCCESS;
            }
            if maybe_json {
                let message = error
                    .to_string()
                    .lines()
                    .next()
                    .unwrap_or("invalid command line")
                    .trim_start_matches("error: ")
                    .to_string();
                print_json(&json_usage_error(&message));
                eprintln!("error: {message}");
            } else {
                let _ = error.print();
            }
            return ExitCode::from(2);
        }
    };
    let json_mode = cli.json();
    match run(cli) {
        Ok(output) => {
            if json_mode {
                print_json(&output.json);
                for line in &output.human {
                    eprintln!("{line}");
                }
            } else {
                for line in &output.human {
                    println!("{line}");
                }
            }
            ExitCode::from(output.exit_code)
        }
        Err(error) => {
            if json_mode {
                print_json(&json_error(&error));
            }
            eprintln!("error: {error}");
            ExitCode::from(2)
        }
    }
}
