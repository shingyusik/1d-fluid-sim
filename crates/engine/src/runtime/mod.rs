use serde::{Deserialize, Serialize};

use crate::{
    core::Result,
    graph::validate_and_build,
    model::Case,
    solver::{self, SolverOptions, SolverResult},
};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RunResult {
    pub case_version: String,
    pub solver: SolverResult,
}

pub fn run_case(case: &Case) -> Result<RunResult> {
    let network = validate_and_build(case)?;
    let solver = solver::solve(case, &network, SolverOptions::default())?;
    Ok(RunResult {
        case_version: case.version.clone(),
        solver,
    })
}
