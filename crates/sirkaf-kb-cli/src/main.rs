#![forbid(unsafe_code)]

use std::env;
use std::fs;
use std::path::PathBuf;
use std::process::ExitCode;

use sirkaf_kb_cli::{
    build_pack_from_dir, load_kb_directory, supported_schema_version, verify_pack_files,
};
use sirkaf_safety::IsoDateUtc;

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    match run(&args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("error: {err}");
            ExitCode::FAILURE
        }
    }
}

fn run(args: &[String]) -> Result<(), String> {
    match args.first().map(String::as_str) {
        Some("--version") => {
            println!("sirkaf-kb-cli {}", env!("CARGO_PKG_VERSION"));
            Ok(())
        }
        Some("--schema-version") => {
            println!("{}", supported_schema_version());
            Ok(())
        }
        Some("--help") | Some("-h") | None => {
            print_usage();
            Ok(())
        }
        Some("lint") => cmd_lint(&args[1..]),
        Some("build") => cmd_build(&args[1..]),
        Some("verify") => cmd_verify(&args[1..]),
        Some(other) => Err(format!("unknown subcommand `{other}` (run `--help`)")),
    }
}

fn print_usage() {
    println!(
        "sirkaf-kb-cli {} (schema v{})\n\
         Usage:\n\
         \x20 sirkaf-kb-cli lint --input <kb_dir>\n\
         \x20 sirkaf-kb-cli build --input <kb_dir> --output <out.pack> --pack-version <u64> --created-utc <YYYY-MM-DD> [--sign-key-hex-file <path> --manifest-out <path>]\n\
         \x20 sirkaf-kb-cli verify --pack <in.pack> --manifest <in.manifest.json> --pubkey-hex <64-hex>\n\
         \x20 sirkaf-kb-cli --version | --schema-version",
        env!("CARGO_PKG_VERSION"),
        supported_schema_version()
    );
}

fn flag_value(args: &[String], flag: &str) -> Option<String> {
    args.windows(2)
        .find(|pair| pair[0] == flag)
        .map(|pair| pair[1].clone())
}

fn cmd_lint(args: &[String]) -> Result<(), String> {
    let input = flag_value(args, "--input").ok_or("missing `--input <kb_dir>`")?;
    let entries = load_kb_directory(&PathBuf::from(input))?;
    println!(
        "OK: validated {} knowledge entries (YAML 1.2 + copyright + zero-vendor policy)",
        entries.len()
    );
    Ok(())
}

fn cmd_build(args: &[String]) -> Result<(), String> {
    let input = flag_value(args, "--input").ok_or("missing `--input <kb_dir>`")?;
    let output = flag_value(args, "--output").ok_or("missing `--output <out.pack>`")?;
    let version_str = flag_value(args, "--pack-version").ok_or("missing `--pack-version <u64>`")?;
    let created_str =
        flag_value(args, "--created-utc").ok_or("missing `--created-utc <YYYY-MM-DD>`")?;

    let pack_version: u64 = version_str
        .parse()
        .map_err(|_| format!("invalid --pack-version `{version_str}`"))?;
    let created_utc = IsoDateUtc::parse(&created_str)
        .map_err(|_| format!("invalid --created-utc `{created_str}`"))?;

    let sign_seed = match flag_value(args, "--sign-key-hex-file") {
        Some(path) => Some(
            fs::read_to_string(&path)
                .map_err(|e| format!("failed reading signing key file {path}: {e}"))?,
        ),
        None => None,
    };
    let manifest_out = flag_value(args, "--manifest-out").map(PathBuf::from);

    let summary = build_pack_from_dir(
        &PathBuf::from(input),
        &PathBuf::from(output),
        pack_version,
        created_utc,
        sign_seed.as_deref(),
        manifest_out.as_deref(),
    )?;

    println!(
        "OK: compiled {} docs -> sha256={}",
        summary.doc_count, summary.pack_sha256_hex
    );
    if let Some(pk) = summary.verifying_pubkey_hex {
        println!("Signed manifest (verifying_pubkey_hex={pk})");
    }
    Ok(())
}

fn cmd_verify(args: &[String]) -> Result<(), String> {
    let pack = flag_value(args, "--pack").ok_or("missing `--pack <in.pack>`")?;
    let manifest =
        flag_value(args, "--manifest").ok_or("missing `--manifest <in.manifest.json>`")?;
    let pubkey = flag_value(args, "--pubkey-hex").ok_or("missing `--pubkey-hex <64-hex>`")?;

    let verified = verify_pack_files(
        &PathBuf::from(pack),
        &PathBuf::from(manifest),
        &pubkey,
        None,
    )?;
    println!(
        "OK: verified pack_version={} schema_version={} doc_count={} sha256={}",
        verified.pack_version,
        verified.schema_version,
        verified.doc_count,
        verified.pack_sha256_hex
    );
    Ok(())
}
