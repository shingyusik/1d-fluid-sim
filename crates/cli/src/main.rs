use std::{fs, path::PathBuf};

use anyhow::Result;
use clap::Parser;

#[derive(Debug, Parser)]
#[command(name = "oracle-1d")]
#[command(about = "Rust 1D hydraulic network solver for HVAC flow balancing")]
struct Args {
    /// JSON case file path
    case: PathBuf,
}

fn main() -> Result<()> {
    let args = Args::parse();
    let input = fs::read_to_string(&args.case)?;
    let case = engine::io::case_from_json_str(&input)?;
    let result = engine::run_case(&case)?;
    println!("{}", engine::io::result_to_json_pretty(&result)?);
    Ok(())
}
