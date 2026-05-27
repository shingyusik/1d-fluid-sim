use std::{fs, path::PathBuf};

use anyhow::Result;
use clap::{Parser, Subcommand};

#[derive(Debug, Parser)]
#[command(name = "oracle-1d")]
#[command(about = "Rust 1D hydraulic network solver for HVAC flow balancing")]
struct Args {
    #[command(subcommand)]
    command: Option<Command>,

    /// JSON case file path. Kept for backward-compatible `oracle-1d case.json` usage.
    case: Option<PathBuf>,
}

#[derive(Debug, Subcommand)]
enum Command {
    /// Run one case and print JSON result.
    Run {
        /// JSON case file path
        case: PathBuf,
    },
    /// Sweep one valve opening range and print JSON result.
    SweepValve {
        /// JSON case file path
        case: PathBuf,
        /// Valve component ID
        component: String,
        /// Start opening, 0..=1
        start: f64,
        /// End opening, 0..=1
        end: f64,
        /// Opening step
        step: f64,
        /// Print compact summary instead of full scenario run payloads
        #[arg(long)]
        summary: bool,
        /// Print diagnosis/recommendation instead of sweep payloads
        #[arg(long)]
        diagnose: bool,
    },
}

fn main() -> Result<()> {
    let args = Args::parse();
    match args.command {
        Some(Command::Run { case }) => run_case_file(case),
        Some(Command::SweepValve {
            case,
            component,
            start,
            end,
            step,
            summary,
            diagnose,
        }) => sweep_valve(case, component, start, end, step, summary, diagnose),
        None => {
            let case = args
                .case
                .ok_or_else(|| anyhow::anyhow!("missing case file path"))?;
            run_case_file(case)
        }
    }
}

fn run_case_file(case: PathBuf) -> Result<()> {
    let input = fs::read_to_string(&case)?;
    let case = engine::io::case_from_json_str(&input)?;
    let result = engine::run_case(&case)?;
    println!("{}", engine::io::result_to_json_pretty(&result)?);
    Ok(())
}

fn sweep_valve(
    case: PathBuf,
    component: String,
    start: f64,
    end: f64,
    step: f64,
    summary: bool,
    diagnose: bool,
) -> Result<()> {
    let input = fs::read_to_string(&case)?;
    let case = engine::io::case_from_json_str(&input)?;
    let result = engine::run_valve_opening_sweep(
        &case,
        engine::ValveOpeningSweepSpec {
            component,
            start,
            end,
            step,
        },
    )?;
    if diagnose {
        let diagnosis = engine::diagnose_valve_opening_sweep(&result);
        println!("{}", engine::io::result_to_json_pretty(&diagnosis)?);
    } else if summary {
        let summary = engine::summarize_valve_opening_sweep(&result);
        println!("{}", engine::io::result_to_json_pretty(&summary)?);
    } else {
        println!("{}", engine::io::result_to_json_pretty(&result)?);
    }
    Ok(())
}
