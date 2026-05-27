use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::{
    core::{EngineError, Result},
    graph::validate_and_build,
    model::{Case, Component},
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

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ValveOpeningSweepSpec {
    pub component: String,
    pub start: f64,
    pub end: f64,
    pub step: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ValveOpeningSweepScenario {
    pub opening: f64,
    pub converged: bool,
    pub rms_error_fraction: Option<f64>,
    pub max_abs_error_fraction: Option<f64>,
    pub run: RunResult,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ValveOpeningSweepResult {
    pub component: String,
    pub start: f64,
    pub end: f64,
    pub step: f64,
    pub best_index: usize,
    pub scenarios: Vec<ValveOpeningSweepScenario>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ValveOpeningSweepSummary {
    pub component: String,
    pub start: f64,
    pub end: f64,
    pub step: f64,
    pub scenario_count: usize,
    pub best_index: usize,
    pub best_opening: f64,
    pub best_rms_error_fraction: Option<f64>,
    pub best_rms_error_percent: Option<f64>,
    pub best_max_abs_error_fraction: Option<f64>,
    pub best_max_abs_error_percent: Option<f64>,
    pub scenarios: Vec<ValveOpeningSweepSummaryScenario>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ValveOpeningSweepSummaryScenario {
    pub opening: f64,
    pub rank: usize,
    pub converged: bool,
    pub rms_error_fraction: Option<f64>,
    pub rms_error_percent: Option<f64>,
    pub max_abs_error_fraction: Option<f64>,
    pub max_abs_error_percent: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FlowDiagnosis {
    pub component: String,
    pub status: String,
    pub best_opening: f64,
    pub best_rms_error_percent: Option<f64>,
    pub best_max_abs_error_percent: Option<f64>,
    pub message: String,
    pub recommendations: Vec<String>,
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

pub fn run_valve_opening_sweep(
    case: &Case,
    spec: ValveOpeningSweepSpec,
) -> Result<ValveOpeningSweepResult> {
    validate_sweep_spec(case, &spec)?;

    let mut scenarios = Vec::new();
    let mut opening = spec.start;
    while opening <= spec.end + 1e-12 {
        let mut scenario_case = case.clone();
        set_valve_opening(&mut scenario_case, &spec.component, opening)?;
        let run = run_case(&scenario_case)?;
        let rms_error_fraction = run.balancing.as_ref().map(|b| b.rms_error_fraction);
        let max_abs_error_fraction = run.balancing.as_ref().map(|b| b.max_abs_error_fraction);
        scenarios.push(ValveOpeningSweepScenario {
            opening,
            converged: run.solver.converged,
            rms_error_fraction,
            max_abs_error_fraction,
            run,
        });
        opening = ((opening + spec.step) * 1_000_000_000.0).round() / 1_000_000_000.0;
    }

    let best_index = scenarios
        .iter()
        .enumerate()
        .filter_map(|(idx, scenario)| scenario.rms_error_fraction.map(|score| (idx, score)))
        .min_by(|(_, a), (_, b)| a.total_cmp(b))
        .map(|(idx, _)| idx)
        .unwrap_or(0);

    Ok(ValveOpeningSweepResult {
        component: spec.component,
        start: spec.start,
        end: spec.end,
        step: spec.step,
        best_index,
        scenarios,
    })
}

pub fn summarize_valve_opening_sweep(sweep: &ValveOpeningSweepResult) -> ValveOpeningSweepSummary {
    let mut ranked: Vec<(usize, f64)> = sweep
        .scenarios
        .iter()
        .enumerate()
        .filter_map(|(idx, scenario)| scenario.rms_error_fraction.map(|score| (idx, score)))
        .collect();
    ranked.sort_by(|(_, a), (_, b)| a.total_cmp(b));

    let mut ranks = vec![sweep.scenarios.len(); sweep.scenarios.len()];
    for (rank_idx, (scenario_idx, _)) in ranked.iter().enumerate() {
        ranks[*scenario_idx] = rank_idx + 1;
    }

    let best = &sweep.scenarios[sweep.best_index];
    let scenarios = sweep
        .scenarios
        .iter()
        .enumerate()
        .map(|(idx, scenario)| ValveOpeningSweepSummaryScenario {
            opening: scenario.opening,
            rank: ranks[idx],
            converged: scenario.converged,
            rms_error_fraction: scenario.rms_error_fraction,
            rms_error_percent: scenario.rms_error_fraction.map(|value| value * 100.0),
            max_abs_error_fraction: scenario.max_abs_error_fraction,
            max_abs_error_percent: scenario.max_abs_error_fraction.map(|value| value * 100.0),
        })
        .collect();

    ValveOpeningSweepSummary {
        component: sweep.component.clone(),
        start: sweep.start,
        end: sweep.end,
        step: sweep.step,
        scenario_count: sweep.scenarios.len(),
        best_index: sweep.best_index,
        best_opening: best.opening,
        best_rms_error_fraction: best.rms_error_fraction,
        best_rms_error_percent: best.rms_error_fraction.map(|value| value * 100.0),
        best_max_abs_error_fraction: best.max_abs_error_fraction,
        best_max_abs_error_percent: best.max_abs_error_fraction.map(|value| value * 100.0),
        scenarios,
    }
}

pub fn diagnose_valve_opening_sweep(sweep: &ValveOpeningSweepResult) -> FlowDiagnosis {
    let summary = summarize_valve_opening_sweep(sweep);
    let best = &sweep.scenarios[sweep.best_index];
    let status = if (summary.best_opening - 1.0).abs() <= 1e-12
        && best
            .run
            .balancing
            .as_ref()
            .map(|balancing| {
                balancing
                    .components
                    .get(&sweep.component)
                    .map(|component| component.error_fraction < 0.0)
                    .unwrap_or(false)
            })
            .unwrap_or(false)
    {
        "under_target_at_full_open"
    } else if (summary.best_opening - 0.0).abs() <= 1e-12
        && best
            .run
            .balancing
            .as_ref()
            .map(|balancing| {
                balancing
                    .components
                    .get(&sweep.component)
                    .map(|component| component.error_fraction > 0.0)
                    .unwrap_or(false)
            })
            .unwrap_or(false)
    {
        "over_target_at_min_open"
    } else {
        "best_opening_found"
    };

    let (message, recommendations) = match status {
        "under_target_at_full_open" => (
            format!(
                "{} remains below target even at full opening; valve adjustment alone is insufficient.",
                sweep.component
            ),
            vec![
                "increase pump head or pump speed".to_string(),
                "reduce branch resistance: larger pipe diameter, shorter path, lower minor losses".to_string(),
                "reduce competing branch flow by throttling over-supplied branches".to_string(),
            ],
        ),
        "over_target_at_min_open" => (
            format!(
                "{} remains above target even at minimum opening; valve authority may be insufficient.",
                sweep.component
            ),
            vec![
                "select a valve with lower Kv/Cv".to_string(),
                "add balancing resistance on the over-supplied branch".to_string(),
                "review pump head and system differential pressure".to_string(),
            ],
        ),
        _ => (
            format!(
                "{} best opening is {:.3}; use this as the current balancing candidate.",
                sweep.component, summary.best_opening
            ),
            vec![
                "run a finer sweep around the best opening".to_string(),
                "verify target flows for all critical branches".to_string(),
            ],
        ),
    };

    FlowDiagnosis {
        component: sweep.component.clone(),
        status: status.to_string(),
        best_opening: summary.best_opening,
        best_rms_error_percent: summary.best_rms_error_percent,
        best_max_abs_error_percent: summary.best_max_abs_error_percent,
        message,
        recommendations,
    }
}

fn validate_sweep_spec(case: &Case, spec: &ValveOpeningSweepSpec) -> Result<()> {
    if spec.start > spec.end {
        return Err(EngineError::InvalidCase(
            "sweep start must be <= end".to_string(),
        ));
    }
    if spec.step <= 0.0 {
        return Err(EngineError::InvalidCase(
            "sweep step must be > 0".to_string(),
        ));
    }
    if spec.start < 0.0 || spec.end > 1.0 {
        return Err(EngineError::InvalidCase(
            "sweep opening range must be within 0..=1".to_string(),
        ));
    }

    let component = case
        .components
        .iter()
        .find(|component| component.id() == spec.component)
        .ok_or_else(|| {
            EngineError::InvalidCase(format!("unknown sweep component: {}", spec.component))
        })?;

    if !matches!(component, Component::Valve { .. }) {
        return Err(EngineError::InvalidCase(format!(
            "component is not a valve: {}",
            spec.component
        )));
    }

    Ok(())
}

fn set_valve_opening(case: &mut Case, component_id: &str, opening: f64) -> Result<()> {
    for component in &mut case.components {
        if component.id() == component_id {
            if let Component::Valve {
                opening: valve_opening,
                ..
            } = component
            {
                *valve_opening = opening;
                return Ok(());
            }
        }
    }
    Err(EngineError::InvalidCase(format!(
        "unknown sweep component: {component_id}"
    )))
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
