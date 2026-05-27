use crate::model::{Component, PumpCurve};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ComponentKind {
    Pipe,
    Pump,
    Valve,
}

impl ComponentKind {
    pub fn of(component: &Component) -> Self {
        match component {
            Component::Pipe { .. } => Self::Pipe,
            Component::Pump { .. } => Self::Pump,
            Component::Valve { .. } => Self::Valve,
        }
    }
}

pub fn pipe_pressure_drop_pa(
    flow_m3_s: f64,
    length_m: f64,
    diameter_m: f64,
    roughness_m: f64,
    minor_loss_k: f64,
) -> f64 {
    let rho = 997.0;
    let mu = 0.00089;
    let area = std::f64::consts::PI * diameter_m * diameter_m / 4.0;
    let velocity = flow_m3_s / area;
    let re = rho * velocity.abs() * diameter_m / mu;
    let f = if re < 1.0 {
        0.0
    } else if re < 2300.0 {
        64.0 / re
    } else {
        let rel = roughness_m / diameter_m;
        0.25 / ((rel / 3.7) + (5.74 / re.powf(0.9))).log10().powi(2)
    };
    let dynamic = rho * velocity * velocity / 2.0;
    let sign = flow_m3_s.signum();
    sign * (f * length_m / diameter_m + minor_loss_k) * dynamic
}

pub fn pump_pressure_gain_pa(flow_m3_s: f64, curve: &PumpCurve) -> f64 {
    match curve {
        PumpCurve::Quadratic {
            shutoff_head_pa,
            max_flow_m3_s,
        } => {
            let q = (flow_m3_s.abs() / max_flow_m3_s).min(2.0);
            shutoff_head_pa * (1.0 - q * q)
        }
    }
}

pub fn valve_pressure_drop_pa(flow_m3_s: f64, kv: f64, opening: f64) -> f64 {
    let effective_kv = (kv * opening.max(0.01)).max(1e-9);
    let q_m3_h = flow_m3_s * 3600.0;
    let bar = (q_m3_h / effective_kv).powi(2);
    flow_m3_s.signum() * bar * 100_000.0
}
