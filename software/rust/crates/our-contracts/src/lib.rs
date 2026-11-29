pub mod loader;
pub mod models;
pub mod time_util;
pub mod yaml;

use thiserror::Error;

#[derive(Debug, Error)]
pub enum ContractError {
    #[error("YAML parse error on line {line}: {message}")]
    YamlParse { line: usize, message: String },
    #[error("Schema validation failed for {entity}: {message}")]
    Validation { entity: String, message: String },
    #[error("I/O error at {path}: {message}")]
    Io { path: String, message: String },
    #[error("JSON conversion error: {0}")]
    Json(#[from] serde_json::Error),
}

pub use loader::DataBundle;
pub use models::*;
pub use time_util::{format_utc_iso, unix_now_ms, utc_now_iso};
pub use yaml::{from_yaml_str, parse_yaml_to_json, to_yaml};
