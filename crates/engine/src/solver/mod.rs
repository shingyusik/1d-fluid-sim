use serde::{Deserialize, Serialize};

use crate::{
    components::{pipe_pressure_drop_pa, pump_pressure_gain_pa, valve_pressure_drop_pa},
    core::{EngineError, Result},
    graph::Network,
    model::{Boundary, Case, Component},
};

const PRESSURE_SCALE: f64 = 100_000.0;
const FLOW_SCALE: f64 = 0.01;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SolverOptions {
    pub max_iterations: usize,
    pub tolerance: f64,
    pub damping: f64,
}

impl Default for SolverOptions {
    fn default() -> Self {
        Self {
            max_iterations: 40,
            tolerance: 1e-8,
            damping: 1.0,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NodeResult {
    pub pressure_pa: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ComponentResult {
    pub flow_m3_s: f64,
    pub pressure_delta_pa: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SolverResult {
    pub converged: bool,
    pub iterations: usize,
    pub residual_norm: f64,
    pub nodes: std::collections::BTreeMap<String, NodeResult>,
    pub components: std::collections::BTreeMap<String, ComponentResult>,
    pub diagnostics: Vec<String>,
}

pub fn solve(case: &Case, network: &Network, options: SolverOptions) -> Result<SolverResult> {
    let internal_nodes: Vec<usize> = case
        .nodes
        .iter()
        .enumerate()
        .filter_map(|(idx, node)| node.boundary.is_none().then_some(idx))
        .collect();

    let mut x = initial_unknowns(case, &internal_nodes);
    let mut residual_norm = f64::MAX;
    let mut converged = false;
    let mut iterations = 0;

    for iter in 0..options.max_iterations {
        iterations = iter + 1;
        let r = residual(case, network, &internal_nodes, &x)?;
        residual_norm = norm_inf(&r);
        if residual_norm < options.tolerance {
            converged = true;
            break;
        }

        let j = numerical_jacobian(case, network, &internal_nodes, &x, &r)?;
        let rhs: Vec<f64> = r.iter().map(|v| -v).collect();
        let dx = solve_dense_linear(j, rhs)?;

        let mut accepted = false;
        let mut damping = options.damping;
        for _ in 0..8 {
            let candidate: Vec<f64> = x
                .iter()
                .zip(dx.iter())
                .map(|(xi, dxi)| xi + damping * dxi)
                .collect();
            let candidate_r = residual(case, network, &internal_nodes, &candidate)?;
            if norm_inf(&candidate_r) < residual_norm || damping < 1e-3 {
                x = candidate;
                accepted = true;
                break;
            }
            damping *= 0.5;
        }

        if !accepted {
            return Err(EngineError::SolverFailed(
                "Newton step was not accepted".to_string(),
            ));
        }
    }

    let (pressure, flow) = unpack_unknowns(case, &internal_nodes, &x);
    let mut nodes = std::collections::BTreeMap::new();
    for (idx, node) in case.nodes.iter().enumerate() {
        nodes.insert(
            node.id.clone(),
            NodeResult {
                pressure_pa: pressure[idx],
            },
        );
    }

    let mut components = std::collections::BTreeMap::new();
    for (idx, component) in case.components.iter().enumerate() {
        let (from, to) = component.endpoints();
        let from_idx = network.node_index[from];
        let to_idx = network.node_index[to];
        components.insert(
            component.id().to_string(),
            ComponentResult {
                flow_m3_s: flow[idx],
                pressure_delta_pa: pressure[from_idx] - pressure[to_idx],
            },
        );
    }

    let mut diagnostics = Vec::new();
    if !converged {
        diagnostics.push("Newton solver reached max iterations before tolerance".to_string());
    }

    Ok(SolverResult {
        converged,
        iterations,
        residual_norm,
        nodes,
        components,
        diagnostics,
    })
}

fn initial_unknowns(case: &Case, internal_nodes: &[usize]) -> Vec<f64> {
    let mut x = Vec::with_capacity(internal_nodes.len() + case.components.len());
    for _ in internal_nodes {
        x.push(100_000.0);
    }
    for _ in &case.components {
        x.push(0.01);
    }
    x
}

fn unpack_unknowns(case: &Case, internal_nodes: &[usize], x: &[f64]) -> (Vec<f64>, Vec<f64>) {
    let mut pressure = vec![0.0; case.nodes.len()];
    for (idx, node) in case.nodes.iter().enumerate() {
        if let Some(Boundary::Pressure { pressure_pa }) = node.boundary {
            pressure[idx] = pressure_pa;
        }
    }
    for (local_idx, node_idx) in internal_nodes.iter().enumerate() {
        pressure[*node_idx] = x[local_idx];
    }
    let flow_offset = internal_nodes.len();
    let flow = x[flow_offset..flow_offset + case.components.len()].to_vec();
    (pressure, flow)
}

fn residual(
    case: &Case,
    network: &Network,
    internal_nodes: &[usize],
    x: &[f64],
) -> Result<Vec<f64>> {
    let (pressure, flow) = unpack_unknowns(case, internal_nodes, x);
    let mut out = Vec::with_capacity(case.components.len() + internal_nodes.len());
    let mut mass = vec![0.0; case.nodes.len()];

    for (idx, component) in case.components.iter().enumerate() {
        let (from, to) = component.endpoints();
        let from_idx = network.node_index[from];
        let to_idx = network.node_index[to];
        mass[from_idx] -= flow[idx];
        mass[to_idx] += flow[idx];
        let dp = pressure[from_idx] - pressure[to_idx];
        let component_residual = match component {
            Component::Pipe {
                length_m,
                diameter_m,
                roughness_m,
                minor_loss_k,
                ..
            } => {
                dp - pipe_pressure_drop_pa(
                    flow[idx],
                    *length_m,
                    *diameter_m,
                    *roughness_m,
                    *minor_loss_k,
                )
            }
            Component::Pump { curve, .. } => dp + pump_pressure_gain_pa(flow[idx], curve),
            Component::Valve { kv, opening, .. } => {
                dp - valve_pressure_drop_pa(flow[idx], *kv, *opening)
            }
        };
        out.push(component_residual / PRESSURE_SCALE);
    }

    for node_idx in internal_nodes {
        out.push(mass[*node_idx] / FLOW_SCALE);
    }

    if out.is_empty() {
        return Err(EngineError::SolverFailed(
            "empty residual vector".to_string(),
        ));
    }
    Ok(out)
}

fn numerical_jacobian(
    case: &Case,
    network: &Network,
    internal_nodes: &[usize],
    x: &[f64],
    r0: &[f64],
) -> Result<Vec<Vec<f64>>> {
    let n = x.len();
    let mut j = vec![vec![0.0; n]; n];
    for col in 0..n {
        let mut xp = x.to_vec();
        let step = (x[col].abs() * 1e-6).max(1e-7);
        xp[col] += step;
        let rp = residual(case, network, internal_nodes, &xp)?;
        for row in 0..n {
            j[row][col] = (rp[row] - r0[row]) / step;
        }
    }
    Ok(j)
}

fn solve_dense_linear(mut a: Vec<Vec<f64>>, mut b: Vec<f64>) -> Result<Vec<f64>> {
    let n = b.len();
    for pivot in 0..n {
        let mut best = pivot;
        for row in pivot + 1..n {
            if a[row][pivot].abs() > a[best][pivot].abs() {
                best = row;
            }
        }
        if a[best][pivot].abs() < 1e-14 {
            return Err(EngineError::SolverFailed(
                "singular Newton Jacobian".to_string(),
            ));
        }
        a.swap(pivot, best);
        b.swap(pivot, best);

        let diag = a[pivot][pivot];
        for col in pivot..n {
            a[pivot][col] /= diag;
        }
        b[pivot] /= diag;

        for row in 0..n {
            if row == pivot {
                continue;
            }
            let factor = a[row][pivot];
            for col in pivot..n {
                a[row][col] -= factor * a[pivot][col];
            }
            b[row] -= factor * b[pivot];
        }
    }
    Ok(b)
}

fn norm_inf(values: &[f64]) -> f64 {
    values.iter().map(|v| v.abs()).fold(0.0, f64::max)
}
