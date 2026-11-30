use crate::DspError;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SigMfGlobal {
    #[serde(rename = "core:datatype")]
    pub datatype: String,
    #[serde(rename = "core:sample_rate")]
    pub sample_rate: f64,
    #[serde(rename = "core:version")]
    pub version: String,
    #[serde(rename = "core:description", default)]
    pub description: String,
    #[serde(rename = "core:author", default)]
    pub author: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SigMfCapture {
    #[serde(rename = "core:sample_start")]
    pub sample_start: u64,
    #[serde(rename = "core:frequency")]
    pub frequency: f64,
    #[serde(rename = "core:datetime")]
    pub datetime: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SigMfAnnotation {
    #[serde(rename = "core:sample_start")]
    pub sample_start: u64,
    #[serde(rename = "core:sample_count")]
    pub sample_count: u64,
    #[serde(rename = "core:label")]
    pub label: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SigMfMeta {
    pub global: SigMfGlobal,
    pub captures: Vec<SigMfCapture>,
    #[serde(default)]
    pub annotations: Vec<SigMfAnnotation>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SigMfRecordingInfo {
    pub stem: String,
    pub meta_path: String,
    pub data_path: String,
    pub sample_rate_hz: f64,
    pub center_hz: f64,
    pub sample_count: usize,
    pub datetime: String,
    pub description: String,
}

const RESERVED_STEMS: [&str; 22] = [
    "CON", "PRN", "AUX", "NUL", "COM1", "COM2", "COM3", "COM4", "COM5", "COM6", "COM7", "COM8",
    "COM9", "LPT1", "LPT2", "LPT3", "LPT4", "LPT5", "LPT6", "LPT7", "LPT8", "LPT9",
];

pub fn validate_sigmf_stem(stem: &str) -> Result<(), DspError> {
    if stem.is_empty()
        || stem.contains('/')
        || stem.contains('\\')
        || stem.contains("..")
        || stem.contains('\0')
        || !stem
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
    {
        return Err(DspError::InvalidArchive(format!(
            "invalid SigMF recording stem '{}'",
            stem
        )));
    }
    let upper = stem.to_ascii_uppercase();
    if RESERVED_STEMS.contains(&upper.as_str()) {
        return Err(DspError::InvalidArchive(format!(
            "reserved device stem '{}' is not allowed",
            stem
        )));
    }
    Ok(())
}

pub fn write_sigmf(
    dir: &Path,
    stem: &str,
    meta: &SigMfMeta,
    iq: &[[f32; 2]],
) -> Result<(PathBuf, PathBuf), DspError> {
    validate_sigmf_stem(stem)?;
    fs::create_dir_all(dir)?;
    let meta_path = dir.join(format!("{}.sigmf-meta", stem));
    let data_path = dir.join(format!("{}.sigmf-data", stem));

    let meta_json = serde_json::to_string_pretty(meta)?;
    fs::write(&meta_path, meta_json)?;

    let mut bytes = Vec::with_capacity(iq.len() * 8);
    for &[re, im] in iq {
        bytes.extend_from_slice(&re.to_le_bytes());
        bytes.extend_from_slice(&im.to_le_bytes());
    }
    fs::write(&data_path, bytes)?;
    Ok((meta_path, data_path))
}

pub fn delete_sigmf_recording(dir: &Path, stem: &str) -> Result<bool, DspError> {
    validate_sigmf_stem(stem)?;
    let meta_path = dir.join(format!("{}.sigmf-meta", stem));
    let data_path = dir.join(format!("{}.sigmf-data", stem));
    let mut removed = false;
    if meta_path.exists() {
        fs::remove_file(&meta_path)?;
        removed = true;
    }
    if data_path.exists() {
        fs::remove_file(&data_path)?;
        removed = true;
    }
    Ok(removed)
}

pub fn read_sigmf(meta_path: &Path) -> Result<(SigMfMeta, Vec<[f32; 2]>), DspError> {
    let meta_str = fs::read_to_string(meta_path)?;
    let meta: SigMfMeta = serde_json::from_str(&meta_str)?;
    if meta.global.datatype != "cf32_le" {
        return Err(DspError::InvalidArchive(format!(
            "unsupported datatype '{}', expected 'cf32_le'",
            meta.global.datatype
        )));
    }
    let data_path = meta_path.with_extension("sigmf-data");
    let raw = fs::read(&data_path)?;
    if raw.len() % 8 != 0 {
        return Err(DspError::InvalidArchive(
            "sigmf-data length is not a multiple of 8 bytes".to_string(),
        ));
    }
    let mut iq = Vec::with_capacity(raw.len() / 8);
    for chunk in raw.chunks_exact(8) {
        let re = f32::from_le_bytes([chunk[0], chunk[1], chunk[2], chunk[3]]);
        let im = f32::from_le_bytes([chunk[4], chunk[5], chunk[6], chunk[7]]);
        iq.push([re, im]);
    }
    Ok((meta, iq))
}

pub fn list_sigmf_recordings(dir: &Path) -> Result<Vec<SigMfRecordingInfo>, DspError> {
    if !dir.exists() {
        return Ok(Vec::new());
    }
    let mut out = Vec::new();
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let path = entry.path();
        if path.extension().and_then(|s| s.to_str()) == Some("sigmf-meta") {
            let meta_str = fs::read_to_string(&path)?;
            if let Ok(meta) = serde_json::from_str::<SigMfMeta>(&meta_str) {
                let data_path = path.with_extension("sigmf-data");
                let sample_count = fs::metadata(&data_path)
                    .map(|m| (m.len() as usize) / 8)
                    .unwrap_or(0);
                let stem = path
                    .file_stem()
                    .and_then(|s| s.to_str())
                    .unwrap_or("")
                    .to_string();
                let (center_hz, datetime) = meta
                    .captures
                    .first()
                    .map(|c| (c.frequency, c.datetime.clone()))
                    .unwrap_or((0.0, String::new()));
                out.push(SigMfRecordingInfo {
                    stem,
                    meta_path: path.display().to_string(),
                    data_path: data_path.display().to_string(),
                    sample_rate_hz: meta.global.sample_rate,
                    center_hz,
                    sample_count,
                    datetime,
                    description: meta.global.description,
                });
            }
        }
    }
    out.sort_by(|a, b| a.stem.cmp(&b.stem));
    Ok(out)
}
