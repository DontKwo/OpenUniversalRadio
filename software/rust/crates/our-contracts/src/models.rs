use crate::ContractError;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BuildClass {
    Class0Laptop,
    Class1Portable,
    Class2Tethered,
    Class3LiteMcu,
    Class4PowerAddon,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum FirmwareVariant {
    #[serde(rename = "full")]
    Full,
    #[serde(rename = "ham")]
    Ham,
    #[serde(rename = "strict")]
    Strict,
    #[serde(rename = "receive-only")]
    ReceiveOnly,
    #[serde(rename = "classroom")]
    Classroom,
    #[serde(rename = "kiosk")]
    Kiosk,
    #[serde(rename = "tethered")]
    Tethered,
    #[serde(rename = "lite-mcu")]
    LiteMcu,
    #[serde(rename = "simulator")]
    Simulator,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PolicyMode {
    Open,
    Strict,
    Classroom,
    ReceiveOnly,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Complexity {
    Beginner,
    Intermediate,
    Expert,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum UnitSystem {
    Metric,
    Imperial,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum RadioMode {
    FM,
    NFM,
    AM,
    USB,
    LSB,
    CW,
    FT8,
    APRS,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RadioConfig {
    pub center_hz: f64,
    pub sample_rate_hz: f64,
    pub mode: RadioMode,
    pub active_sdr: String,
    pub active_antenna: String,
    pub active_amplifier: Option<String>,
    pub active_filter: Option<String>,
    #[serde(default)]
    pub dummy_load_engaged: bool,
    #[serde(default = "default_squelch")]
    pub squelch_db: f64,
    #[serde(default = "default_bandwidth")]
    pub bandwidth_hz: f64,
    pub tx_power_limit_w: Option<f64>,
    #[serde(default = "default_tot")]
    pub tot_seconds: u32,
}

fn default_squelch() -> f64 {
    -90.0
}

fn default_bandwidth() -> f64 {
    200_000.0
}

fn default_tot() -> u32 {
    180
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OurSystemConfig {
    pub version: String,
    pub build_class: BuildClass,
    pub firmware_variant: FirmwareVariant,
    pub region: String,
    pub policy_mode: PolicyMode,
    pub complexity: Complexity,
    pub theme_id: String,
    #[serde(default)]
    pub station_identifier: String,
    #[serde(default = "default_licence_class")]
    pub licence_class: String,
    #[serde(default = "default_lang")]
    pub language: String,
    #[serde(default = "default_units")]
    pub units: UnitSystem,
    #[serde(default)]
    pub startup_task: String,
    pub radio: RadioConfig,
}

fn default_licence_class() -> String {
    "unlicensed".to_string()
}

fn default_lang() -> String {
    "en".to_string()
}

fn default_units() -> UnitSystem {
    UnitSystem::Metric
}

impl OurSystemConfig {
    pub fn validate(&self) -> Result<(), ContractError> {
        let entity = "OurSystemConfig".to_string();
        if self.version.trim().is_empty() || self.theme_id.trim().is_empty() {
            return Err(ContractError::Validation {
                entity,
                message: "version and theme_id must be non-empty".to_string(),
            });
        }
        if self.region.len() < 2 {
            return Err(ContractError::Validation {
                entity,
                message: "region must be at least 2 characters".to_string(),
            });
        }
        if self.radio.center_hz < 500.0 || !self.radio.center_hz.is_finite() {
            return Err(ContractError::Validation {
                entity,
                message: "radio.center_hz must be >= 500 Hz".to_string(),
            });
        }
        if self.radio.sample_rate_hz < 8000.0 || !self.radio.sample_rate_hz.is_finite() {
            return Err(ContractError::Validation {
                entity,
                message: "radio.sample_rate_hz must be >= 8000 Hz".to_string(),
            });
        }
        if !self.radio.bandwidth_hz.is_finite()
            || self.radio.bandwidth_hz < 10.0
            || !self.radio.squelch_db.is_finite()
        {
            return Err(ContractError::Validation {
                entity,
                message: "radio bandwidth_hz and squelch_db must be finite (bandwidth >= 10 Hz)".to_string(),
            });
        }
        if self.radio.active_sdr.trim().is_empty() || self.radio.active_antenna.trim().is_empty() {
            return Err(ContractError::Validation {
                entity,
                message: "radio.active_sdr and radio.active_antenna must be non-empty".to_string(),
            });
        }
        if let Some(p) = self.radio.tx_power_limit_w {
            if p < 0.0 || !p.is_finite() {
                return Err(ContractError::Validation {
                    entity,
                    message: "radio.tx_power_limit_w must be >= 0".to_string(),
                });
            }
        }
        if !(10..=1800).contains(&self.radio.tot_seconds) {
            return Err(ContractError::Validation {
                entity,
                message: "radio.tot_seconds must be in 10..=1800".to_string(),
            });
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum HardFloorCategory {
    DistressSafety,
    PassiveScience,
    Radionavigation,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HardFloorEntry {
    pub id: String,
    pub name: String,
    pub category: HardFloorCategory,
    pub min_hz: f64,
    pub max_hz: f64,
    pub citation: String,
    pub last_checked: String,
    #[serde(default)]
    pub notes: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OpenExclusion {
    pub min_hz: f64,
    pub max_hz: f64,
    pub reason: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HardFloorData {
    pub edition: String,
    pub last_verified: String,
    pub entries: Vec<HardFloorEntry>,
    pub open_exclusions: Vec<OpenExclusion>,
}

impl HardFloorData {
    pub fn validate(&self) -> Result<(), ContractError> {
        let entity = "HardFloorData".to_string();
        if self.entries.len() < 10 {
            return Err(ContractError::Validation {
                entity,
                message: "must contain at least 10 ITU RR entries".to_string(),
            });
        }
        for e in &self.entries {
            if e.min_hz < 0.0 || e.max_hz <= e.min_hz {
                return Err(ContractError::Validation {
                    entity: e.id.clone(),
                    message: "invalid frequency bounds (min_hz < max_hz required)".to_string(),
                });
            }
            if e.citation.trim().is_empty() {
                return Err(ContractError::Validation {
                    entity: e.id.clone(),
                    message: "citation cannot be empty".to_string(),
                });
            }
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WarningLevel {
    None,
    Advisory,
    Sensitive,
    SafetyOfLife,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BandPlanEntry {
    pub id: String,
    pub name: String,
    pub min_hz: f64,
    pub max_hz: f64,
    pub service: String,
    pub allocation: String,
    pub tx_allowed_in_strict: bool,
    pub typical_max_power_w: f64,
    pub modes: Vec<String>,
    pub warning_level: WarningLevel,
    pub requires_typed_confirm: bool,
    pub warning_text: String,
    pub citation: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BandPlanData {
    pub region: String,
    pub edition: String,
    pub last_checked: String,
    pub entries: Vec<BandPlanEntry>,
}

impl BandPlanData {
    pub fn validate(&self) -> Result<(), ContractError> {
        for e in &self.entries {
            if e.min_hz < 0.0 || e.max_hz <= e.min_hz {
                return Err(ContractError::Validation {
                    entity: e.id.clone(),
                    message: "band plan min_hz must be < max_hz".to_string(),
                });
            }
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum HardwareKind {
    Sdr,
    Antenna,
    Amplifier,
    Filter,
    Lna,
    Converter,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HardwareProfile {
    pub id: String,
    pub kind: HardwareKind,
    pub name: String,
    pub min_hz: f64,
    pub max_hz: f64,
    pub max_sample_rate_hz: Option<f64>,
    pub can_tx: Option<bool>,
    pub full_duplex: Option<bool>,
    pub max_rx_input_dbm: Option<f64>,
    pub tx_power_max_w: Option<f64>,
    pub required_drive_dbm: Option<f64>,
    pub max_input_drive_dbm: Option<f64>,
    pub gain_db: Option<f64>,
    pub noise_figure_db: Option<f64>,
    pub efficiency: Option<f64>,
    pub dc_input_w: Option<f64>,
    pub supply_voltage_v: Option<f64>,
    pub clock_ppm: Option<f64>,
    pub bias_tee_v: Option<f64>,
    pub connector: String,
    pub expected_swr: Option<f64>,
    pub power_rating_w: Option<f64>,
    pub datasheet_source: String,
}

impl HardwareProfile {
    pub fn validate(&self) -> Result<(), ContractError> {
        let entity = self.id.clone();
        if self.id.trim().is_empty() || self.name.trim().is_empty() {
            return Err(ContractError::Validation {
                entity,
                message: "profile id and name must be non-empty".to_string(),
            });
        }
        if !self.min_hz.is_finite()
            || !self.max_hz.is_finite()
            || self.min_hz < 0.0
            || self.max_hz <= self.min_hz
        {
            return Err(ContractError::Validation {
                entity,
                message: "min_hz must be >= 0 and < max_hz".to_string(),
            });
        }
        if self.datasheet_source.trim().len() < 3 {
            return Err(ContractError::Validation {
                entity,
                message: "datasheet_source must be at least 3 chars".to_string(),
            });
        }
        if let Some(eff) = self.efficiency {
            if !(0.01..=0.95).contains(&eff) {
                return Err(ContractError::Validation {
                    entity,
                    message: "efficiency must lie in [0.01, 0.95]".to_string(),
                });
            }
            if let (Some(dc), Some(rf)) = (self.dc_input_w, self.tx_power_max_w) {
                if rf > dc * eff + 1e-6 {
                    return Err(ContractError::Validation {
                        entity,
                        message: "conservation violation: tx_power_max_w exceeds dc_input_w * efficiency".to_string(),
                    });
                }
            }
        }
        if let Some(swr) = self.expected_swr {
            if swr < 1.0 {
                return Err(ContractError::Validation {
                    entity,
                    message: "expected_swr must be >= 1.0".to_string(),
                });
            }
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TaskDirection {
    Rx,
    Tx,
    Trx,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TaskRecipe {
    pub id: String,
    pub title: String,
    pub category: String,
    pub direction: TaskDirection,
    pub center_hz: f64,
    pub search_min_hz: Option<f64>,
    pub search_max_hz: Option<f64>,
    pub mode: String,
    pub bandwidth_hz: f64,
    pub decoder: Option<String>,
    pub recommended_antenna: String,
    pub recommended_filter: Option<String>,
    pub summary: String,
    pub why_text: String,
}

impl TaskRecipe {
    pub fn validate(&self) -> Result<(), ContractError> {
        if self.center_hz < 500.0 || self.bandwidth_hz < 10.0 {
            return Err(ContractError::Validation {
                entity: self.id.clone(),
                message: "task center_hz must be >= 500 and bandwidth_hz >= 10".to_string(),
            });
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SimEmitter {
    pub id: String,
    pub label: String,
    pub freq_hz: f64,
    pub modulation: String,
    pub power_dbfs: f64,
    pub bandwidth_hz: f64,
    #[serde(default)]
    pub payload: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SimScenario {
    pub id: String,
    pub title: String,
    pub seed: u64,
    pub sample_rate_hz: f64,
    pub center_hz: f64,
    pub noise_floor_dbfs: f64,
    #[serde(default)]
    pub multi_band_world: Option<bool>,
    pub emitters: Vec<SimEmitter>,
}

impl SimScenario {
    pub fn validate(&self) -> Result<(), ContractError> {
        let entity = self.id.clone();
        if self.sample_rate_hz < 16_000.0 || self.center_hz < 500.0 || self.noise_floor_dbfs > 0.0 {
            return Err(ContractError::Validation {
                entity,
                message: "invalid scenario sample_rate_hz, center_hz, or noise_floor_dbfs".to_string(),
            });
        }
        for em in &self.emitters {
            if em.freq_hz < 500.0 || em.bandwidth_hz < 10.0 {
                return Err(ContractError::Validation {
                    entity: format!("{}:{}", self.id, em.id),
                    message: "emitter freq_hz < 500 or bandwidth_hz < 10".to_string(),
                });
            }
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PackPermission {
    Receive,
    Audio,
    Library,
    Position,
    Scripting,
    TransmitRequest,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PackTokens {
    pub bg: String,
    pub surface: String,
    pub text: String,
    pub accent: String,
    pub danger: String,
    pub font_scale: f64,
    #[serde(flatten)]
    pub extra: HashMap<String, serde_json::Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InterfacePack {
    pub id: String,
    pub name: String,
    pub version: String,
    pub author: String,
    pub license: String,
    pub screen_sizes: Vec<String>,
    pub permissions: Vec<PackPermission>,
    pub tokens: PackTokens,
}

impl InterfacePack {
    pub fn validate(&self) -> Result<(), ContractError> {
        if self.tokens.font_scale <= 0.0 || self.tokens.bg.is_empty() || self.tokens.text.is_empty() {
            return Err(ContractError::Validation {
                entity: self.id.clone(),
                message: "invalid pack theme tokens".to_string(),
            });
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TargetArch {
    #[serde(rename = "x86_64")]
    X86_64,
    #[serde(rename = "aarch64-pi4")]
    Aarch64Pi4,
    #[serde(rename = "rp2040")]
    Rp2040,
    #[serde(rename = "esp32s3")]
    Esp32S3,
    #[serde(rename = "wasm32")]
    Wasm32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FlashMethod {
    Uf2,
    Webserial,
    PiTrybootAb,
    NativeInstaller,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FirmwareManifest {
    pub variant: String,
    pub target_arch: TargetArch,
    pub version: String,
    pub sha256: String,
    pub size_bytes: u64,
    pub rollback_capable: bool,
    pub flash_method: FlashMethod,
}

impl FirmwareManifest {
    pub fn validate(&self) -> Result<(), ContractError> {
        let valid_hex = self.sha256.len() == 64
            && self
                .sha256
                .bytes()
                .all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'));
        if !valid_hex || self.size_bytes == 0 {
            return Err(ContractError::Validation {
                entity: self.variant.clone(),
                message: "sha256 must be 64 lowercase hex chars and size_bytes >= 1".to_string(),
            });
        }
        Ok(())
    }
}
