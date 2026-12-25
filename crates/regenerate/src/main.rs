//! `regenerate [--check] [<capnp-gen.toml>]`: run from a contract crate's repository root (default config `capnp-gen.toml` there).
//!
//! ```text
//! cargo run -p fs-core-contract-regenerate            # write the generated files
//! cargo run -p fs-core-contract-regenerate -- --check # compare only (CI); exit 1 when anything differs
//! ```

use std::path::{Path, PathBuf};
use std::process::ExitCode;

fn main() -> ExitCode {
    let mut check = false;
    let mut config_path = PathBuf::from("capnp-gen.toml");
    for arg in std::env::args().skip(1) {
        if arg == "--check" {
            check = true;
        } else {
            config_path = PathBuf::from(arg);
        }
    }
    let base = config_path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."))
        .to_path_buf();
    let config = match fs_core_contract_regenerate::read_config(&config_path) {
        Ok(c) => c,
        Err(e) => return fail(&e),
    };
    if check {
        let scratch = base.join("target").join("regenerate-check");
        return match fs_core_contract_regenerate::check(&config, &base, &scratch) {
            Ok(p) if p.is_empty() => {
                println!("committed generated code is what the schemas generate");
                ExitCode::SUCCESS
            }
            Ok(problems) => {
                for p in problems {
                    eprintln!("{p}");
                }
                ExitCode::FAILURE
            }
            Err(e) => fail(&e),
        };
    }
    match fs_core_contract_regenerate::run(&config, &base, None) {
        Ok(w) => {
            println!(
                "regenerated {} files in {}",
                w.files.len(),
                config.output_dir
            );
            ExitCode::SUCCESS
        }
        Err(e) => fail(&e),
    }
}

fn fail(why: &str) -> ExitCode {
    eprintln!("regenerate: {why}");
    ExitCode::FAILURE
}
