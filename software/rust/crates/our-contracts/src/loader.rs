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
        let loaded_bandplans: Vec<BandPlanData> = load_yaml_dir(&root.join("bandplans"))?;
        let cfg_raw = read_text(&root.join("config").join("default_config.yaml"))?;
        let profiles: Vec<HardwareProfile> = load_yaml_dir(&root.join("profiles"))?;
        let tasks: Vec<TaskRecipe> = load_yaml_dir(&root.join("tasks"))?;
        let scenarios: Vec<SimScenario> = load_yaml_dir(&root.join("scenarios"))?;
        let packs: Vec<InterfacePack> = load_yaml_dir(&root.join("packs"))?;
        Self::assemble_and_validate(hardfloor, loaded_bandplans, cfg_raw, profiles, tasks, scenarios, packs)
    }

    pub fn load_from_embedded(entries: &[(&str, &str)]) -> Result<Self, ContractError> {
        let mut hf_raw: Option<&str> = None;
        let mut cfg_raw: Option<&str> = None;
        let mut bandplan_raws: Vec<&str> = Vec::new();
        let mut profile_raws: Vec<&str> = Vec::new();
        let mut task_raws: Vec<&str> = Vec::new();
        let mut scenario_raws: Vec<&str> = Vec::new();
        let mut pack_raws: Vec<&str> = Vec::new();

        for &(rel_path, content) in entries {
            let norm = rel_path.replace('\\', "/");
            if norm == "hardfloor.yaml" {
                hf_raw = Some(content);
            } else if norm == "config/default_config.yaml" {
                cfg_raw = Some(content);
            } else if norm.starts_with("bandplans/") {
                bandplan_raws.push(content);
            } else if norm.starts_with("profiles/") {
                profile_raws.push(content);
            } else if norm.starts_with("tasks/") {
                task_raws.push(content);
            } else if norm.starts_with("scenarios/") {
                scenario_raws.push(content);
            } else if norm.starts_with("packs/") {
                pack_raws.push(content);
            }
        }

        let hf_str = hf_raw.ok_or_else(|| ContractError::Validation {
            entity: "HardFloorData".to_string(),
            message: "hardfloor.yaml is required".to_string(),
        })?;
        let hardfloor: HardFloorData = from_yaml_str(hf_str)?;
        let cfg_str = cfg_raw.ok_or_else(|| ContractError::Validation {
            entity: "OurSystemConfig".to_string(),
            message: "config/default_config.yaml is required".to_string(),
        })?;

        Self::assemble_and_validate(
            hardfloor,
            parse_yaml_slice(bandplan_raws)?,
            cfg_str.to_string(),
            parse_yaml_slice(profile_raws)?,
            parse_yaml_slice(task_raws)?,
            parse_yaml_slice(scenario_raws)?,
            parse_yaml_slice(pack_raws)?,
        )
    }

    fn assemble_and_validate(
        hardfloor: HardFloorData,
        loaded_bandplans: Vec<BandPlanData>,
        cfg_raw: String,
        profiles: Vec<HardwareProfile>,
        tasks: Vec<TaskRecipe>,
        scenarios: Vec<SimScenario>,
        packs: Vec<InterfacePack>,
    ) -> Result<Self, ContractError> {
        hardfloor.validate()?;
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
        let default_config: OurSystemConfig = from_yaml_str(&cfg_raw)?;
        default_config.validate()?;
        for p in &profiles {
            p.validate()?;
        }
        for t in &tasks {
            t.validate()?;
        }
        for s in &scenarios {
            s.validate()?;
        }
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

fn parse_yaml_slice<T: DeserializeOwned>(items: Vec<&str>) -> Result<Vec<T>, ContractError> {
    let mut out = Vec::with_capacity(items.len());
    for raw in items {
        out.push(from_yaml_str(raw)?);
    }
    Ok(out)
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
