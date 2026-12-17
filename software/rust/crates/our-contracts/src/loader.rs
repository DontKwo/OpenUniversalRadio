use crate::models::{
    BandPlanData, HardFloorData, HardwareProfile, InterfacePack, OurSystemConfig, SimScenario,
    TaskRecipe,
};
use crate::yaml::from_yaml_str;
use crate::ContractError;
use serde::de::DeserializeOwned;
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone)]
pub struct DataBundle {
    pub hardfloor: HardFloorData,
    pub bandplan_us: BandPlanData,
    pub bandplans: std::collections::HashMap<String, BandPlanData>,
    pub default_config: OurSystemConfig,
    pub default_config_raw_yaml: String,
    pub profiles: Vec<HardwareProfile>,
    pub tasks: Vec<TaskRecipe>,
    pub scenarios: Vec<SimScenario>,
    pub packs: Vec<InterfacePack>,
}

impl DataBundle {
    pub fn load_from_dir(root: &Path) -> Result<Self, ContractError> {
        let hf_raw = read_text(&root.join("hardfloor.yaml"))?;
        let hardfloor: HardFloorData = from_yaml_str(&hf_raw)?;
        hardfloor.validate()?;

        let loaded_bandplans: Vec<BandPlanData> = load_yaml_dir(&root.join("bandplans"))?;
        let mut bandplans = std::collections::HashMap::new();
        for bp in loaded_bandplans {
            bp.validate()?;
            bandplans.insert(bp.region.to_ascii_uppercase(), bp);
        }
        let bandplan_us = bandplans
            .get("US")
            .cloned()
            .ok_or_else(|| ContractError::Validation {
                entity: "BandPlanData".to_string(),
                message: "bandplans/us.yaml is required".to_string(),
            })?;

        let cfg_raw = read_text(&root.join("config").join("default_config.yaml"))?;
        let default_config: OurSystemConfig = from_yaml_str(&cfg_raw)?;
        default_config.validate()?;

        let profiles: Vec<HardwareProfile> = load_yaml_dir(&root.join("profiles"))?;
        for p in &profiles {
            p.validate()?;
        }

        let tasks: Vec<TaskRecipe> = load_yaml_dir(&root.join("tasks"))?;
        for t in &tasks {
            t.validate()?;
        }

        let scenarios: Vec<SimScenario> = load_yaml_dir(&root.join("scenarios"))?;
        for s in &scenarios {
            s.validate()?;
        }

        let packs: Vec<InterfacePack> = load_yaml_dir(&root.join("packs"))?;
        for pk in &packs {
            pk.validate()?;
        }

        Ok(Self {
            hardfloor,
            bandplan_us,
            bandplans,
            default_config,
            default_config_raw_yaml: cfg_raw,
            profiles,
            tasks,
            scenarios,
            packs,
        })
    }

    pub fn bandplan_for_region(&self, region: &str) -> &BandPlanData {
        let norm = region.trim().to_ascii_uppercase();
        let mapped = match norm.as_str() {
            "EU" | "UK" | "CEPT" | "REGION1" | "R1" | "IARU-R1" | "IARU_R1" => "IARU_R1",
            "FCC" | "US" | "IARU_R2" => "US",
            other => other,
        };
        self.bandplans.get(mapped).unwrap_or(&self.bandplan_us)
    }

    pub fn bandplan_regions(&self) -> Vec<String> {
        let mut keys: Vec<String> = self.bandplans.keys().cloned().collect();
        keys.sort();
        keys
    }

    pub fn profile_by_id(&self, id: &str) -> Option<&HardwareProfile> {
        self.profiles.iter().find(|p| p.id == id)
    }

    pub fn task_by_id(&self, id: &str) -> Option<&TaskRecipe> {
        self.tasks.iter().find(|t| t.id == id)
    }

    pub fn scenario_by_id(&self, id: &str) -> Option<&SimScenario> {
        self.scenarios.iter().find(|s| s.id == id)
    }
}

fn read_text(path: &Path) -> Result<String, ContractError> {
    fs::read_to_string(path).map_err(|e| ContractError::Io {
        path: path.display().to_string(),
        message: e.to_string(),
    })
}

fn load_yaml_dir<T: DeserializeOwned>(dir: &Path) -> Result<Vec<T>, ContractError> {
    let entries = fs::read_dir(dir).map_err(|e| ContractError::Io {
        path: dir.display().to_string(),
        message: e.to_string(),
    })?;
    let mut paths: Vec<PathBuf> = entries
        .filter_map(|res| res.ok().map(|e| e.path()))
        .filter(|p| {
            p.extension()
                .and_then(|s| s.to_str())
                .map(|ext| ext == "yaml" || ext == "yml")
                .unwrap_or(false)
        })
        .collect();
    paths.sort();

    let mut out = Vec::with_capacity(paths.len());
    for p in paths {
        let raw = read_text(&p)?;
        let parsed: T = from_yaml_str(&raw)?;
        out.push(parsed);
    }
    Ok(out)
}
