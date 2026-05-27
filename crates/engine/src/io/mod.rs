use crate::{core::Result, model::Case};

pub fn case_from_json_str(input: &str) -> Result<Case> {
    serde_json::from_str(input).map_err(|err| crate::core::EngineError::Io(err.to_string()))
}

pub fn result_to_json_pretty<T: serde::Serialize>(value: &T) -> Result<String> {
    serde_json::to_string_pretty(value).map_err(|err| crate::core::EngineError::Io(err.to_string()))
}
