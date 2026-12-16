#![forbid(unsafe_code)]

use std::env;
use std::process::ExitCode;

fn main() -> ExitCode {
    let arg = env::args().nth(1);
    match arg.as_deref() {
        Some("--version") => {
            println!("sirkaf-kb-cli {}", env!("CARGO_PKG_VERSION"));
            ExitCode::SUCCESS
        }
        Some("--schema-version") => {
            println!("{}", sirkaf_kb_cli::supported_schema_version());
            ExitCode::SUCCESS
        }
        Some("--help") | Some("-h") | None => {
            println!(
                "sirkaf-kb-cli {} (schema v{})\nUsage: sirkaf-kb-cli [--version | --schema-version]",
                env!("CARGO_PKG_VERSION"),
                sirkaf_kb_cli::supported_schema_version()
            );
            ExitCode::SUCCESS
        }
        Some(other) => {
            eprintln!("unknown argument: {other}");
            ExitCode::FAILURE
        }
    }
}
