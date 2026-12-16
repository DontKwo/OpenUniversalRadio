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

/// Resolve repository `data/` directory from a crate's `CARGO_MANIFEST_DIR`.
pub fn workspace_data_dir(manifest_dir: &str) -> std::path::PathBuf {
    std::path::PathBuf::from(manifest_dir)
        .join("..")
        .join("..")
        .join("..")
        .join("..")
        .join("data")
}

/// Load and validate the repository `data/` bundle from `CARGO_MANIFEST_DIR`.
pub fn load_workspace_bundle(manifest_dir: &str) -> DataBundle {
    let dir = workspace_data_dir(manifest_dir);
    DataBundle::load_from_dir(&dir).expect("workspace data bundle loads")
}
