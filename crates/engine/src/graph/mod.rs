use std::collections::{HashMap, HashSet};

use crate::{
    core::{EngineError, Result},
    model::Case,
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
        component_index.insert(id, idx);
    }

    let pressure_boundary_count = case.nodes.iter().filter(|n| n.boundary.is_some()).count();
    if pressure_boundary_count == 0 {
        return Err(EngineError::InvalidCase(
            "at least one pressure boundary node is required".to_string(),
        ));
    }

    Ok(Network {
        node_index,
        component_index,
    })
}
