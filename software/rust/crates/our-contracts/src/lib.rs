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
pub fn load_workspace_bundle(manifest_dir: &str) -> Result<DataBundle, ContractError> {
    let dir = workspace_data_dir(manifest_dir);
    DataBundle::load_from_dir(&dir)
}

/// Map a task recipe identifier to its default OUR-Sim world scenario identifier.
pub fn scenario_id_for_task(task_id: &str) -> &'static str {
    match task_id {
        "track_adsb_1090" => "adsb_airport_approach",
        "decode_ft8_20m" | "tx_cw_40m" | "tune_hf_shortwave" => "hf_20m_digital_contest",
        "decode_aprs_2m" | "decode_noaa_apt_137" | "tx_aprs_2m" | "listen_airband" | "listen_noaa_weather" => {
            "vhf_safety_and_aprs"
        }
        "observe_hydrogen_line" => "hydrogen_line_zenith",
        "decode_ism_sensors" | "tx_ism_lora_915" => "ism_urban_sensors",
        _ => "fm_city_broadcast",
    }
}

/// Parse an operator mode label case-insensitively into `RadioMode`.
pub fn parse_radio_mode(mode: &str) -> RadioMode {
    match mode.to_ascii_uppercase().as_str() {
        "FM" => RadioMode::FM,
        "NFM" => RadioMode::NFM,
        "AM" => RadioMode::AM,
        "USB" => RadioMode::USB,
        "LSB" => RadioMode::LSB,
        "CW" => RadioMode::CW,
        "FT8" => RadioMode::FT8,
        "APRS" => RadioMode::APRS,
        _ => RadioMode::NFM,
    }
}
