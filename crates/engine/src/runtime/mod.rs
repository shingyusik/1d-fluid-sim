use std::collections::BTreeMap;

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
    #[serde(skip_serializing_if = "Option::is_none")]
    pub balancing: Option<BalancingResult>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BalancingResult {
    pub component_count: usize,
    pub rms_error_fraction: f64,
    pub max_abs_error_fraction: f64,
    pub components: BTreeMap<String, ComponentBalancingResult>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ComponentBalancingResult {
    pub target_flow_m3_s: f64,
    pub actual_flow_m3_s: f64,
    pub error_m3_s: f64,
    pub error_fraction: f64,
    pub error_percent: f64,
    pub abs_error_fraction: f64,
}

pub fn run_case(case: &Case) -> Result<RunResult> {
    let network = validate_and_build(case)?;
    let solver = solver::solve(case, &network, SolverOptions::default())?;
    let balancing = compute_balancing(case, &solver);
    Ok(RunResult {
        case_version: case.version.clone(),
        solver,
        balancing,
    })
}

fn compute_balancing(case: &Case, solver: &SolverResult) -> Option<BalancingResult> {
    if case.targets.is_empty() {
        return None;
    }

    let mut components = BTreeMap::new();
    let mut sum_sq = 0.0;
    let mut max_abs_error_fraction = 0.0;

    for target in &case.targets {
        let actual_flow_m3_s = solver.components[&target.component].flow_m3_s;
        let error_m3_s = actual_flow_m3_s - target.flow_m3_s;
        let error_fraction = error_m3_s / target.flow_m3_s;
        let abs_error_fraction = error_fraction.abs();
        sum_sq += error_fraction * error_fraction;
        if abs_error_fraction > max_abs_error_fraction {
            max_abs_error_fraction = abs_error_fraction;
        }
        components.insert(
            target.component.clone(),
            ComponentBalancingResult {
                target_flow_m3_s: target.flow_m3_s,
                actual_flow_m3_s,
                error_m3_s,
                error_fraction,
                error_percent: error_fraction * 100.0,
                abs_error_fraction,
            },
        );
    }

    let component_count = components.len();
    let rms_error_fraction = (sum_sq / component_count as f64).sqrt();

    Some(BalancingResult {
        component_count,
        rms_error_fraction,
        max_abs_error_fraction,
        components,
    })
}
