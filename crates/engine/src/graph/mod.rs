use std::collections::{HashMap, HashSet};

use crate::{
    core::{EngineError, Result},
    model::{Case, Component, PumpCurve},
};

#[derive(Debug, Clone)]
pub struct Network {
    pub node_index: HashMap<String, usize>,
    pub component_index: HashMap<String, usize>,
}

pub fn validate_and_build(case: &Case) -> Result<Network> {
    let mut node_index = HashMap::new();
    let mut seen_nodes = HashSet::new();
    for (idx, node) in case.nodes.iter().enumerate() {
        if !seen_nodes.insert(node.id.clone()) {
            return Err(EngineError::DuplicateId(node.id.clone()));
        }
        node_index.insert(node.id.clone(), idx);
    }

    let mut component_index = HashMap::new();
    let mut seen_components = HashSet::new();
    for (idx, component) in case.components.iter().enumerate() {
        let id = component.id().to_string();
        if !seen_components.insert(id.clone()) {
            return Err(EngineError::DuplicateId(id));
        }
        let (from, to) = component.endpoints();
        if !node_index.contains_key(from) {
            return Err(EngineError::UnknownNode(from.to_string()));
        }
        if !node_index.contains_key(to) {
            return Err(EngineError::UnknownNode(to.to_string()));
        }
        validate_component_physics(component)?;
        component_index.insert(id, idx);
    }

    let pressure_boundary_count = case.nodes.iter().filter(|n| n.boundary.is_some()).count();
    if pressure_boundary_count == 0 {
        return Err(EngineError::InvalidCase(
            "at least one pressure boundary node is required".to_string(),
        ));
    }

    for target in &case.targets {
        if !component_index.contains_key(&target.component) {
            return Err(EngineError::InvalidCase(format!(
                "target references unknown component: {}",
                target.component
            )));
        }
        if target.flow_m3_s <= 0.0 {
            return Err(EngineError::InvalidCase(format!(
                "target {} flow_m3_s must be > 0",
                target.component
            )));
        }
    }

    Ok(Network {
        node_index,
        component_index,
    })
}

fn validate_component_physics(component: &Component) -> Result<()> {
    match component {
        Component::Pipe {
            id,
            length_m,
            diameter_m,
            roughness_m,
            minor_loss_k,
            ..
        } => {
            require_positive(*length_m, format!("pipe {id} length_m must be > 0"))?;
            require_positive(*diameter_m, format!("pipe {id} diameter_m must be > 0"))?;
            require_non_negative(*roughness_m, format!("pipe {id} roughness_m must be >= 0"))?;
            require_non_negative(
                *minor_loss_k,
                format!("pipe {id} minor_loss_k must be >= 0"),
            )?;
        }
        Component::Pump { id, curve, .. } => match curve {
            PumpCurve::Quadratic {
                shutoff_head_pa,
                max_flow_m3_s,
            } => {
                require_positive(
                    *shutoff_head_pa,
                    format!("pump {id} shutoff_head_pa must be > 0"),
                )?;
                require_positive(
                    *max_flow_m3_s,
                    format!("pump {id} max_flow_m3_s must be > 0"),
                )?;
            }
        },
        Component::Valve {
            id, kv, opening, ..
        } => {
            require_positive(*kv, format!("valve {id} kv must be > 0"))?;
            if !(0.0..=1.0).contains(opening) {
                return Err(EngineError::InvalidCase(format!(
                    "valve {id} opening must be between 0 and 1"
                )));
            }
        }
    }
    Ok(())
}

fn require_positive(value: f64, message: String) -> Result<()> {
    if value > 0.0 {
        Ok(())
    } else {
        Err(EngineError::InvalidCase(message))
    }
}

fn require_non_negative(value: f64, message: String) -> Result<()> {
    if value >= 0.0 {
        Ok(())
    } else {
        Err(EngineError::InvalidCase(message))
    }
}
