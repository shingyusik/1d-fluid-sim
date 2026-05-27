use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Case {
    pub version: String,
    #[serde(default = "default_units")]
    pub units: String,
    pub nodes: Vec<Node>,
    pub components: Vec<Component>,
    #[serde(default)]
    pub targets: Vec<FlowTarget>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FlowTarget {
    pub component: String,
    pub flow_m3_s: f64,
}

fn default_units() -> String {
    "si".to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Node {
    pub id: String,
    #[serde(default)]
    pub boundary: Option<Boundary>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Boundary {
    Pressure { pressure_pa: f64 },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Component {
    Pipe {
        id: String,
        from: String,
        to: String,
        length_m: f64,
        diameter_m: f64,
        roughness_m: f64,
        #[serde(default)]
        minor_loss_k: f64,
    },
    Pump {
        id: String,
        from: String,
        to: String,
        curve: PumpCurve,
    },
    Valve {
        id: String,
        from: String,
        to: String,
        kv: f64,
        opening: f64,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum PumpCurve {
    Quadratic {
        shutoff_head_pa: f64,
        max_flow_m3_s: f64,
    },
}

impl Component {
    pub fn id(&self) -> &str {
        match self {
            Self::Pipe { id, .. } | Self::Pump { id, .. } | Self::Valve { id, .. } => id,
        }
    }

    pub fn endpoints(&self) -> (&str, &str) {
        match self {
            Self::Pipe { from, to, .. }
            | Self::Pump { from, to, .. }
            | Self::Valve { from, to, .. } => (from, to),
        }
    }
}
