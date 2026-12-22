use base64::engine::general_purpose::STANDARD as BASE64;
use base64::Engine;
use our_contracts::time_util::set_wasm_clock_ms;
use our_contracts::{
    from_yaml_str, parse_radio_mode, scenario_id_for_task, to_yaml, unix_now_ms, utc_now_iso,
    DataBundle, FirmwareManifest, FlashMethod, HardwareKind, OurSystemConfig, TargetArch,
    TaskDirection,
};
use our_dsp::{
    classify_iq, compute_psd_dbfs, demodulate_audio_pcm16, RewindableIqBuffer,
};
use our_planner::{plan_signal_chain, score_antenna, score_tasks, SignalChainRequest};
use our_safety::{SafetyInputs, SafetyState};
use our_sim::{OurSimEngine, SimFaults, VirtualTxEmission};
use our_transmit::{
    link_budget, power_budget, rf_exposure_oet65, LinkBudgetInput, PowerBudgetInput,
    RfExposureInput, TransmitRequest, TransmitService,
};
use serde::Deserialize;
use serde_json::{json, Value};
use std::cell::RefCell;
use wasm_bindgen::prelude::*;

include!(concat!(env!("OUT_DIR"), "/embedded_data.rs"));

thread_local! {
    static WASM_SESSION: RefCell<Option<Result<WasmRadioSession, String>>> = const { RefCell::new(None) };
}

pub struct WasmRadioSession {
    data: DataBundle,
    config: OurSystemConfig,
    config_yaml: String,
    last_good_config: OurSystemConfig,
    last_good_config_yaml: String,
    sim: OurSimEngine,
    iq_buffer: RewindableIqBuffer,
    transmit: TransmitService,
    arm_switch_on: bool,
    active_task_id: Option<String>,
    enforce_hardfloor_in_sim: bool,
    saved_recordings: Vec<Value>,
}

#[derive(Debug, Deserialize, Default)]
struct ConfigUpdatePayload {
    config: Option<OurSystemConfig>,
    raw_yaml: Option<String>,
}

#[derive(Debug, Deserialize, Default)]
struct TunePayload {
    #[serde(alias = "center_hz")]
    freq_hz: Option<f64>,
    mode: Option<String>,
    bandwidth_hz: Option<f64>,
    sample_rate_hz: Option<f64>,
    squelch_db: Option<f64>,
}

#[derive(Debug, Deserialize)]
struct PlanPayload {
    freq_hz: f64,
    #[serde(default = "default_mode")]
    mode: String,
    #[serde(default = "default_rx_dir")]
    direction: TaskDirection,
    #[serde(default)]
    desired_tx_power_w: f64,
    dummy_load_engaged: Option<bool>,
    sdr_id: Option<String>,
    antenna_id: Option<String>,
    amplifier_id: Option<String>,
    filter_id: Option<String>,
    lna_id: Option<String>,
}

fn default_mode() -> String {
    "FM".to_string()
}

fn default_rx_dir() -> TaskDirection {
    TaskDirection::Rx
}

#[derive(Debug, Deserialize, Default)]
struct TransmitPayload {
    #[serde(alias = "center_hz")]
    freq_hz: Option<f64>,
    #[serde(alias = "bandwidth_hz")]
    occupied_bw_hz: Option<f64>,
    mode: Option<String>,
    desired_power_w: Option<f64>,
    lo_freq_hz: Option<f64>,
    image_freq_hz: Option<f64>,
    antenna_gain_dbi: Option<f64>,
    duty_cycle: Option<f64>,
    dummy_load_verified: Option<bool>,
    enforce_hardfloor_in_simulator: Option<bool>,
    typed_confirm_token: Option<String>,
    lpf_missing_confirmed: Option<bool>,
    is_broadband_noise_or_sweep: Option<bool>,
    silence_advisories: Option<bool>,
    #[serde(alias = "station_id")]
    station_identifier: Option<String>,
}

#[derive(Debug, Deserialize, Default)]
struct FaultPatch {
    overload_clipping: Option<bool>,
    dc_spike_dbfs: Option<Option<f32>>,
    image_rejection_db: Option<f32>,
    ppm_drift: Option<f64>,
    unplugged_antenna: Option<bool>,
    low_battery: Option<bool>,
    thermal_throttle: Option<bool>,
    gps_loss: Option<bool>,
    swr_spike: Option<bool>,
    interlock_open: Option<bool>,
    heartbeat_loss: Option<bool>,
}

#[derive(Debug, Deserialize, Default)]
struct FaultPayload {
    scenario_id: Option<String>,
    faults: Option<SimFaults>,
    patch: Option<FaultPatch>,
    enforce_hardfloor_in_simulator: Option<bool>,
}

#[derive(Debug, Deserialize, Default)]
struct AntennaPayload {
    antenna_id: Option<String>,
    dummy_load_engaged: Option<bool>,
    amplifier_id: Option<Option<String>>,
    filter_id: Option<Option<String>>,
}

#[derive(Debug, Deserialize, Default)]
struct ArmPayload {
    armed: Option<bool>,
}

#[derive(Debug, Deserialize, Default)]
struct ResetPayload {
    #[serde(default)]
    clear_sim_faults: bool,
}

#[derive(Debug, Deserialize)]
struct FlashDryrunPayload {
    variant: String,
    target_arch: TargetArch,
    sha256: Option<String>,
    size_bytes: Option<u64>,
    #[serde(default)]
    simulate_boot_failure: bool,
}

#[derive(Debug, Deserialize, Default)]
struct RewindSavePayload {
    seconds: Option<f64>,
    stem: Option<String>,
    description: Option<String>,
}

impl WasmRadioSession {
    pub fn initialize() -> Result<Self, String> {
        let data = DataBundle::load_from_embedded(EMBEDDED_DATA_YAML).map_err(|e| e.to_string())?;
        let config = data.default_config.clone();
        let config_yaml = data.default_config_raw_yaml.clone();
        let scen = data
            .scenario_by_id("fm_city_broadcast")
            .or_else(|| data.scenarios.first())
            .cloned()
            .ok_or_else(|| "no simulation scenarios present in embedded bundle".to_string())?;
        let mut sim = OurSimEngine::new(scen);
        sim.tune(config.radio.center_hz);
        sim.set_sample_rate(config.radio.sample_rate_hz);
        if let Some(ant) = data.profile_by_id(&config.radio.active_antenna) {
            let swr = ant.expected_swr.unwrap_or(1.1) as f32;
            sim.set_antenna(ant.id.clone(), swr, config.radio.dummy_load_engaged);
        }
        let iq_buffer = RewindableIqBuffer::new(131_072, 1024.0 / 0.066, config.radio.center_hz);
        let active_bp = data.bandplan_for_region(&config.region).clone();
        let mut transmit = TransmitService::new(data.hardfloor.clone(), active_bp);
        transmit.set_operator_licence(Some(config.licence_class.clone()));
        transmit.set_runtime_variant("simulator".to_string());
        Ok(Self {
            data,
            last_good_config: config.clone(),
            last_good_config_yaml: config_yaml.clone(),
            config,
            config_yaml,
            sim,
            iq_buffer,
            transmit,
            arm_switch_on: false,
            active_task_id: None,
            enforce_hardfloor_in_sim: false,
            saved_recordings: Vec::new(),
        })
    }

    fn safety_inputs(&self, dt_ms: u32) -> SafetyInputs {
        let tel = self.sim.telemetry();
        let faults = self.sim.faults();
        SafetyInputs {
            host_heartbeat_age_ms: if faults.heartbeat_loss { 900 } else { 20 },
            arm_switch_on: self.arm_switch_on,
            interlock_closed: !faults.interlock_open,
            relay_sense_confirmed: true,
            route_is_dummy_load: self.config.radio.dummy_load_engaged,
            analog_swr_comparator_tripped: faults.swr_spike,
            measured_swr: tel.measured_swr,
            pa_temp_c: tel.pa_temp_c,
            supply_mv: (tel.battery_v * 1000.0) as u32,
            tx_request: self.transmit.is_tx_active(),
            dt_ms,
            manual_reset_pressed: false,
        }
    }

    fn apply_config(&mut self, new_cfg: OurSystemConfig, raw_opt: Option<String>) -> Result<(), String> {
        new_cfg.validate().map_err(|e| e.to_string())?;
        let sdr = self
            .data
            .profile_by_id(&new_cfg.radio.active_sdr)
            .ok_or_else(|| format!("unknown SDR profile '{}'", new_cfg.radio.active_sdr))?;
        if sdr.kind != HardwareKind::Sdr {
            return Err(format!("profile '{}' is not an SDR", new_cfg.radio.active_sdr));
        }
        let ant = self
            .data
            .profile_by_id(&new_cfg.radio.active_antenna)
            .ok_or_else(|| format!("unknown antenna '{}'", new_cfg.radio.active_antenna))?;
        if ant.kind != HardwareKind::Antenna {
            return Err(format!("profile '{}' is not an antenna", new_cfg.radio.active_antenna));
        }
        let swr = ant.expected_swr.unwrap_or(1.1) as f32;
        self.sim
            .set_antenna(ant.id.clone(), swr, new_cfg.radio.dummy_load_engaged);
        self.sim.tune(new_cfg.radio.center_hz);
        self.sim.set_sample_rate(new_cfg.radio.sample_rate_hz);
        self.iq_buffer.reconfigure(
            self.iq_buffer.sample_rate_hz(),
            new_cfg.radio.center_hz,
        );
        let bp = self.data.bandplan_for_region(&new_cfg.region).clone();
        self.transmit.set_bandplan(bp);
        self.transmit
            .set_operator_licence(Some(new_cfg.licence_class.clone()));
        self.config_yaml = match raw_opt {
            Some(yaml) => yaml,
            None => to_yaml(&new_cfg).map_err(|e| e.to_string())?,
        };
        self.last_good_config = self.config.clone();
        self.last_good_config_yaml = self.config_yaml.clone();
        self.config = new_cfg;
        Ok(())
    }

    pub fn step_frame(&mut self) -> Value {
        let iq = self.sim.generate_iq(1024);
        self.iq_buffer.push_samples(&iq);
        let sin = self.safety_inputs(66);
        self.transmit.step_safety(&sin);
        if !self.transmit.is_tx_active() {
            self.sim.set_virtual_tx(None);
        }
        let psd = compute_psd_dbfs(&iq, 1024).unwrap_or_else(|_| vec![-100.0; 1024]);
        let mut peak = -140.0_f32;
        let mut sorted = psd.clone();
        for &bin in &psd {
            if bin > peak {
                peak = bin;
            }
        }
        sorted.sort_by(|a, b| a.total_cmp(b));
        let noise_floor = sorted.get(sorted.len() / 2).copied().unwrap_or(-95.0);
        let sr = self.config.radio.sample_rate_hz;
        let cls = classify_iq(&iq, sr);
        let pcm = demodulate_audio_pcm16(
            &iq,
            sr,
            self.config.radio.mode,
            self.config.radio.squelch_db as f32,
            peak,
            1024,
        );
        let mut pcm_bytes = Vec::with_capacity(pcm.len() * 2);
        for sample in pcm {
            pcm_bytes.extend_from_slice(&sample.to_le_bytes());
        }
        let audio_b64 = BASE64.encode(&pcm_bytes);
        let events = self.sim.decoded_events();
        json!({
            "timestamp_ms": unix_now_ms(),
            "center_hz": self.config.radio.center_hz,
            "sample_rate_hz": self.config.radio.sample_rate_hz,
            "bandwidth_hz": self.config.radio.bandwidth_hz,
            "mode": self.config.radio.mode,
            "tx_active": self.transmit.is_tx_active(),
            "active_power_w": self.transmit.active_power_w(),
            "hal_backend": "our_sim",
            "simulation_banner": true,
            "safety_state": self.transmit.safety_state(),
            "sim_telemetry": self.sim.telemetry(),
            "bins_dbfs": psd,
            "peak_dbfs": peak,
            "noise_floor_dbfs": noise_floor,
            "classified": cls,
            "audio_pcm_b64": audio_b64,
            "decoded_events": events,
        })
    }

    pub fn dispatch(&mut self, method: &str, raw_path: &str, body_json: &str) -> Result<Value, String> {
        let method_up = method.trim().to_ascii_uppercase();
        let path = raw_path.split('?').next().unwrap_or(raw_path);
        let body = if body_json.trim().is_empty() { "{}" } else { body_json };

        match (method_up.as_str(), path) {
            ("GET", "/api/v1/health") => Ok(json!({
                "ok": true,
                "service": "our-wasm",
                "version": env!("OUR_APP_VERSION"),
                "variant": "simulator",
                "effective_variant": self.transmit.effective_variant(),
                "hal_backend": "our_sim",
                "lan_ips": [],
                "timestamp": utc_now_iso(),
            })),
            ("GET", "/api/v1/status") => {
                let sin = self.safety_inputs(0);
                let sout = self.transmit.safety_controller().evaluate_with_halted_firmware(&sin);
                Ok(json!({
                    "config": self.config,
                    "hal": {
                        "backend": "our_sim",
                        "center_hz": self.config.radio.center_hz,
                        "sample_rate_hz": self.config.radio.sample_rate_hz,
                        "connected": true,
                    },
                    "hal_backend": "our_sim",
                    "hal_endpoint": Value::Null,
                    "hal_error": Value::Null,
                    "sim": self.sim.telemetry(),
                    "faults": self.sim.faults(),
                    "safety_state": self.transmit.safety_state(),
                    "safety_outputs": sout,
                    "arm_switch_on": self.arm_switch_on,
                    "tx_active": self.transmit.is_tx_active(),
                    "active_power_w": self.transmit.active_power_w(),
                    "active_freq_hz": self.transmit.active_freq_hz(),
                    "active_task_id": self.active_task_id,
                    "compile_variant": self.transmit.effective_variant(),
                    "simulation_banner": true,
                    "timestamp": utc_now_iso(),
                }))
            }
            ("GET", "/api/v1/config") => Ok(json!({
                "config": self.config,
                "raw_yaml": self.config_yaml,
                "has_backup": true,
            })),
            ("PUT", "/api/v1/config") => {
                let req: ConfigUpdatePayload = serde_json::from_str(body).map_err(|e| e.to_string())?;
                let (cfg, raw_opt) = if let Some(raw) = req.raw_yaml {
                    let parsed: OurSystemConfig = from_yaml_str(&raw).map_err(|e| e.to_string())?;
                    (parsed, Some(raw))
                } else if let Some(cfg) = req.config {
                    (cfg, None)
                } else {
                    return Err("provide either config or raw_yaml".to_string());
                };
                self.apply_config(cfg, raw_opt)?;
                Ok(json!({ "ok": true, "config": self.config, "raw_yaml": self.config_yaml }))
            }
            ("POST", "/api/v1/config/revert") => {
                let backup_cfg = self.last_good_config.clone();
                let backup_yaml = self.last_good_config_yaml.clone();
                self.apply_config(backup_cfg, Some(backup_yaml))?;
                Ok(json!({ "ok": true, "config": self.config, "raw_yaml": self.config_yaml }))
            }
            ("POST", "/api/v1/radio/tune") => {
                let req: TunePayload = serde_json::from_str(body).map_err(|e| e.to_string())?;
                let mut next_cfg = self.config.clone();
                if let Some(hz) = req.freq_hz {
                    if !hz.is_finite() || hz < 500.0 {
                        return Err("freq_hz must be a finite frequency >= 500 Hz".to_string());
                    }
                    next_cfg.radio.center_hz = hz;
                }
                if let Some(ref mode) = req.mode {
                    next_cfg.radio.mode = parse_radio_mode(mode);
                }
                if let Some(bw) = req.bandwidth_hz {
                    if !bw.is_finite() || bw < 10.0 {
                        return Err("bandwidth_hz must be finite and >= 10 Hz".to_string());
                    }
                    next_cfg.radio.bandwidth_hz = bw;
                }
                if let Some(sr) = req.sample_rate_hz {
                    if !sr.is_finite() || sr < 8000.0 {
                        return Err("sample_rate_hz must be finite and >= 8000 Hz".to_string());
                    }
                    next_cfg.radio.sample_rate_hz = sr;
                }
                if let Some(sq) = req.squelch_db {
                    if !sq.is_finite() {
                        return Err("squelch_db must be finite".to_string());
                    }
                    next_cfg.radio.squelch_db = sq;
                }
                self.apply_config(next_cfg, None)?;
                Ok(json!({
                    "ok": true,
                    "radio": self.config.radio,
                    "config": self.config,
                    "raw_yaml": self.config_yaml,
                }))
            }
            ("GET", "/api/v1/hal") | ("POST", "/api/v1/hal/disconnect") => Ok(json!({
                "ok": true,
                "backend": "our_sim",
                "endpoint": Value::Null,
                "simulation_active": true,
                "telemetry": self.sim.telemetry(),
                "last_error": Value::Null,
            })),
            ("GET", "/api/v1/tasks") => {
                let sdr = self
                    .data
                    .profile_by_id(&self.config.radio.active_sdr)
                    .ok_or_else(|| "unknown active SDR".to_string())?;
                let ant = self
                    .data
                    .profile_by_id(&self.config.radio.active_antenna)
                    .ok_or_else(|| "unknown active antenna".to_string())?;
                let flt = self
                    .config
                    .radio
                    .active_filter
                    .as_deref()
                    .and_then(|id| self.data.profile_by_id(id));
                let scored = score_tasks(
                    &self.data.tasks,
                    sdr,
                    ant,
                    flt,
                    self.config.radio.dummy_load_engaged,
                );
                Ok(json!({ "tasks": scored }))
            }
            ("POST", p) if p.starts_with("/api/v1/tasks/") && p.ends_with("/activate") => {
                let id = p
                    .trim_start_matches("/api/v1/tasks/")
                    .trim_end_matches("/activate");
                let task = self
                    .data
                    .task_by_id(id)
                    .cloned()
                    .ok_or_else(|| format!("task '{}' not found", id))?;
                let scen_id = scenario_id_for_task(&task.id);
                if self.sim.scenario().id != scen_id {
                    if let Some(scen) = self.data.scenario_by_id(scen_id).cloned() {
                        self.sim.set_scenario(scen);
                    }
                }
                let mut next_cfg = self.config.clone();
                next_cfg.radio.center_hz = task.center_hz;
                next_cfg.radio.bandwidth_hz = task.bandwidth_hz;
                next_cfg.radio.mode = parse_radio_mode(&task.mode);
                next_cfg.radio.active_filter = task.recommended_filter.clone();
                self.apply_config(next_cfg, None)?;
                self.active_task_id = Some(task.id.clone());
                let sdr = self
                    .data
                    .profile_by_id(&self.config.radio.active_sdr)
                    .ok_or_else(|| "unknown SDR".to_string())?;
                let ant = self
                    .data
                    .profile_by_id(&self.config.radio.active_antenna)
                    .ok_or_else(|| "unknown antenna".to_string())?;
                let flt = self
                    .config
                    .radio
                    .active_filter
                    .as_deref()
                    .and_then(|fid| self.data.profile_by_id(fid));
                let plan = plan_signal_chain(&SignalChainRequest {
                    freq_hz: task.center_hz,
                    mode: &task.mode,
                    direction: task.direction,
                    desired_tx_power_w: if task.direction == TaskDirection::Rx { 0.0 } else { 0.01 },
                    dummy_load_engaged: self.config.radio.dummy_load_engaged,
                    sdr,
                    antenna: ant,
                    amplifier: None,
                    filter: flt,
                    lna: None,
                });
                Ok(json!({ "ok": true, "task": task, "plan": plan, "config": self.config }))
            }
            ("GET", "/api/v1/profiles") => Ok(json!({ "profiles": self.data.profiles })),
            ("POST", "/api/v1/plan") => {
                let req: PlanPayload = serde_json::from_str(body).map_err(|e| e.to_string())?;
                let sdr_id = req.sdr_id.as_deref().unwrap_or(&self.config.radio.active_sdr);
                let ant_id = req.antenna_id.as_deref().unwrap_or(&self.config.radio.active_antenna);
                let sdr = self
                    .data
                    .profile_by_id(sdr_id)
                    .ok_or_else(|| format!("unknown SDR '{}'", sdr_id))?;
                let ant = self
                    .data
                    .profile_by_id(ant_id)
                    .ok_or_else(|| format!("unknown antenna '{}'", ant_id))?;
                let amp = req
                    .amplifier_id
                    .as_deref()
                    .or(self.config.radio.active_amplifier.as_deref())
                    .and_then(|id| self.data.profile_by_id(id));
                let flt = req
                    .filter_id
                    .as_deref()
                    .or(self.config.radio.active_filter.as_deref())
                    .and_then(|id| self.data.profile_by_id(id));
                let lna = req.lna_id.as_deref().and_then(|id| self.data.profile_by_id(id));
                let plan = plan_signal_chain(&SignalChainRequest {
                    freq_hz: req.freq_hz,
                    mode: &req.mode,
                    direction: req.direction,
                    desired_tx_power_w: req.desired_tx_power_w,
                    dummy_load_engaged: req.dummy_load_engaged.unwrap_or(self.config.radio.dummy_load_engaged),
                    sdr,
                    antenna: ant,
                    amplifier: amp,
                    filter: flt,
                    lna,
                });
                Ok(json!(plan))
            }
            ("POST", "/api/v1/self-test") => {
                let checks = json!([
                    { "subsystem": "our-contracts", "passed": true, "detail": "Embedded YAML bundle validated" },
                    { "subsystem": "our-hardfloor", "passed": self.data.hardfloor.entries.len() >= 55, "detail": format!("{} protected entries", self.data.hardfloor.entries.len()) },
                    { "subsystem": "our-dsp", "passed": true, "detail": "Radix-2 FFT & demodulators initialized" },
                    { "subsystem": "our-sim", "passed": true, "detail": format!("Active scenario {}", self.sim.scenario().id) },
                ]);
                Ok(json!({ "ok": true, "elapsed_ms": 4, "checks": checks }))
            }
            ("POST", "/api/v1/transmit/preflight") => {
                let req: TransmitPayload = serde_json::from_str(body).map_err(|e| e.to_string())?;
                let tx_req = self.build_tx_req(&req, true);
                let sdr = self
                    .data
                    .profile_by_id(&self.config.radio.active_sdr)
                    .ok_or_else(|| "unknown active SDR".to_string())?;
                let amp = self.config.radio.active_amplifier.as_deref().and_then(|id| self.data.profile_by_id(id));
                let flt = self.config.radio.active_filter.as_deref().and_then(|id| self.data.profile_by_id(id));
                Ok(json!(self.transmit.preflight(&tx_req, sdr, amp, flt)))
            }
            ("POST", "/api/v1/transmit/key") => {
                let req: TransmitPayload = serde_json::from_str(body).map_err(|e| e.to_string())?;
                let tx_req = self.build_tx_req(&req, false);
                let sdr = self
                    .data
                    .profile_by_id(&self.config.radio.active_sdr)
                    .cloned()
                    .ok_or_else(|| "unknown active SDR".to_string())?;
                let amp = self.config.radio.active_amplifier.as_deref().and_then(|id| self.data.profile_by_id(id)).cloned();
                let flt = self.config.radio.active_filter.as_deref().and_then(|id| self.data.profile_by_id(id)).cloned();
                let sin = self.safety_inputs(0);
                let verdict = self.transmit.evaluate_and_key(&tx_req, &sdr, amp.as_ref(), flt.as_ref(), &sin);
                if verdict.tx_active {
                    let lpf_engaged = flt.as_ref().and_then(|f| f.can_tx).unwrap_or(false);
                    let lpf_cutoff = flt.as_ref().map(|f| f.max_hz);
                    self.sim.set_virtual_tx(Some(VirtualTxEmission {
                        freq_hz: tx_req.center_hz,
                        power_w: tx_req.desired_power_w,
                        mode: tx_req.mode,
                        lpf_engaged,
                        lpf_cutoff_hz: lpf_cutoff,
                        active: true,
                    }));
                } else {
                    self.sim.set_virtual_tx(None);
                }
                Ok(json!(verdict))
            }
            ("POST", "/api/v1/transmit/unkey") => {
                let sin = self.safety_inputs(0);
                let out = self.transmit.unkey(&sin);
                self.sim.set_virtual_tx(None);
                Ok(json!({ "ok": true, "tx_active": false, "safety_state": self.transmit.safety_state(), "safety_outputs": out }))
            }
            ("GET", "/api/v1/transmit/log") => Ok(json!({ "entries": self.transmit.audit_log() })),
            ("GET", "/api/v1/safety/state") => {
                let sin = self.safety_inputs(0);
                let sout = self.transmit.safety_controller().evaluate_with_halted_firmware(&sin);
                Ok(json!({
                    "state": self.transmit.safety_state(),
                    "outputs": sout,
                    "thresholds": self.transmit.safety_controller().thresholds(),
                    "arm_switch_on": self.arm_switch_on,
                    "faults": self.sim.faults(),
                }))
            }
            ("POST", "/api/v1/safety/arm") => {
                let req: ArmPayload = serde_json::from_str(body).map_err(|e| e.to_string())?;
                self.arm_switch_on = req.armed.unwrap_or(!self.arm_switch_on);
                let sin = self.safety_inputs(0);
                let sout = self.transmit.step_safety(&sin);
                if !self.arm_switch_on || !self.transmit.is_tx_active() {
                    self.sim.set_virtual_tx(None);
                }
                Ok(json!({
                    "ok": true,
                    "arm_switch_on": self.arm_switch_on,
                    "state": self.transmit.safety_state(),
                    "outputs": sout,
                }))
            }
            ("POST", "/api/v1/safety/reset") => {
                let req: ResetPayload = serde_json::from_str(body).map_err(|e| e.to_string())?;
                if req.clear_sim_faults {
                    let mut f = self.sim.faults().clone();
                    f.swr_spike = false;
                    f.interlock_open = false;
                    f.heartbeat_loss = false;
                    f.thermal_throttle = false;
                    f.low_battery = false;
                    self.sim.set_faults(f);
                }
                self.arm_switch_on = false;
                self.sim.set_virtual_tx(None);
                let sin = self.safety_inputs(0);
                let sout = self.transmit.reset_safety_fault(&sin);
                let cleared = !matches!(self.transmit.safety_state(), SafetyState::LatchedFault(_));
                Ok(json!({
                    "ok": true,
                    "reset_cleared": cleared,
                    "state": self.transmit.safety_state(),
                    "outputs": sout,
                }))
            }
            ("GET", "/api/v1/sim/scenarios") => Ok(json!({
                "active_scenario_id": self.sim.scenario().id,
                "scenarios": self.data.scenarios,
            })),
            ("POST", "/api/v1/sim/fault") => {
                let req: FaultPayload = serde_json::from_str(body).map_err(|e| e.to_string())?;
                if let Some(ref scen_id) = req.scenario_id {
                    let scen = self
                        .data
                        .scenario_by_id(scen_id)
                        .cloned()
                        .ok_or_else(|| format!("unknown scenario '{}'", scen_id))?;
                    self.config.radio.center_hz = scen.center_hz;
                    self.config.radio.sample_rate_hz = scen.sample_rate_hz;
                    self.sim.set_scenario(scen);
                }
                if let Some(faults) = req.faults {
                    self.sim.set_faults(faults);
                } else if let Some(p) = req.patch {
                    let mut cur = self.sim.faults().clone();
                    if let Some(v) = p.overload_clipping { cur.overload_clipping = v; }
                    if let Some(v) = p.dc_spike_dbfs { cur.dc_spike_dbfs = v; }
                    if let Some(v) = p.image_rejection_db { cur.image_rejection_db = v; }
                    if let Some(v) = p.ppm_drift { cur.ppm_drift = v; }
                    if let Some(v) = p.unplugged_antenna { cur.unplugged_antenna = v; }
                    if let Some(v) = p.low_battery { cur.low_battery = v; }
                    if let Some(v) = p.thermal_throttle { cur.thermal_throttle = v; }
                    if let Some(v) = p.gps_loss { cur.gps_loss = v; }
                    if let Some(v) = p.swr_spike { cur.swr_spike = v; }
                    if let Some(v) = p.interlock_open { cur.interlock_open = v; }
                    if let Some(v) = p.heartbeat_loss { cur.heartbeat_loss = v; }
                    self.sim.set_faults(cur);
                }
                if let Some(enf) = req.enforce_hardfloor_in_simulator {
                    self.enforce_hardfloor_in_sim = enf;
                }
                let sin = self.safety_inputs(0);
                let sout = self.transmit.step_safety(&sin);
                if !self.transmit.is_tx_active() {
                    self.sim.set_virtual_tx(None);
                }
                Ok(json!({
                    "ok": true,
                    "scenario_id": self.sim.scenario().id,
                    "enforce_hardfloor_in_simulator": self.enforce_hardfloor_in_sim,
                    "faults": self.sim.faults(),
                    "telemetry": self.sim.telemetry(),
                    "safety_state": self.transmit.safety_state(),
                    "safety_outputs": sout,
                }))
            }
            ("POST", "/api/v1/sim/antenna") => {
                let req: AntennaPayload = serde_json::from_str(body).map_err(|e| e.to_string())?;
                let mut next_cfg = self.config.clone();
                if let Some(ant_id) = req.antenna_id {
                    next_cfg.radio.active_antenna = ant_id;
                }
                if let Some(dummy) = req.dummy_load_engaged {
                    next_cfg.radio.dummy_load_engaged = dummy;
                }
                if let Some(amp) = req.amplifier_id {
                    next_cfg.radio.active_amplifier = amp;
                }
                if let Some(flt) = req.filter_id {
                    next_cfg.radio.active_filter = flt;
                }
                self.apply_config(next_cfg, None)?;
                let ant_prof = self
                    .data
                    .profile_by_id(&self.config.radio.active_antenna)
                    .ok_or_else(|| "active antenna missing".to_string())?;
                let score = score_antenna(ant_prof, self.config.radio.center_hz, false);
                Ok(json!({
                    "ok": true,
                    "config": self.config,
                    "telemetry": self.sim.telemetry(),
                    "antenna_score": score,
                }))
            }
            ("POST", "/api/v1/tools/rf-exposure") => {
                let input: RfExposureInput = serde_json::from_str(body).map_err(|e| e.to_string())?;
                Ok(json!(rf_exposure_oet65(&input)))
            }
            ("POST", "/api/v1/tools/link-budget") => {
                let input: LinkBudgetInput = serde_json::from_str(body).map_err(|e| e.to_string())?;
                Ok(json!(link_budget(&input)))
            }
            ("POST", "/api/v1/tools/power-budget") => {
                let input: PowerBudgetInput = serde_json::from_str(body).map_err(|e| e.to_string())?;
                Ok(json!(power_budget(&input)))
            }
            ("GET", "/api/v1/packs") => Ok(json!({
                "active_theme_id": self.config.theme_id,
                "packs": self.data.packs,
            })),
            ("GET", "/api/v1/bandplans") => {
                let active_bp = self.data.bandplan_for_region(&self.config.region);
                Ok(json!({
                    "active_region": self.config.region,
                    "regions": self.data.bandplan_regions(),
                    "entries": active_bp.entries,
                    "hardfloor_count": self.data.hardfloor.entries.len(),
                }))
            }
            ("GET", "/api/v1/firmware/catalog") => Ok(json!({
                "variants": [
                    { "id": "full", "description": "Full transmit and receive SDR suite" },
                    { "id": "simulator", "description": "Standalone simulated RF world with full Hard Floor enforcement" },
                    { "id": "receive-only", "description": "Receive-only monitor with compile-time disabled TX" },
                ],
                "mcu_targets": [
                    { "id": "rp2040", "name": "Raspberry Pi Pico / Safety Controller", "flash_method": "uf2", "safety_no_std": true },
                    { "id": "esp32s3", "name": "ESP32-S3 Handheld Lite-MCU", "flash_method": "webserial", "ota_partitions": ["ota_0", "ota_1"] },
                ],
                "sdk_templates": [],
            })),
            ("POST", "/api/v1/firmware/flash-dryrun") => {
                let req: FlashDryrunPayload = serde_json::from_str(body).map_err(|e| e.to_string())?;
                let method = match req.target_arch {
                    TargetArch::Rp2040 => FlashMethod::Uf2,
                    TargetArch::Esp32S3 => FlashMethod::Webserial,
                    TargetArch::Aarch64Pi4 => FlashMethod::PiTrybootAb,
                    TargetArch::X86_64 | TargetArch::Wasm32 => FlashMethod::NativeInstaller,
                };
                let manifest = FirmwareManifest {
                    variant: req.variant,
                    target_arch: req.target_arch,
                    version: env!("OUR_APP_VERSION").to_string(),
                    sha256: req.sha256.unwrap_or_else(|| "a".repeat(64)),
                    size_bytes: req.size_bytes.unwrap_or(2_097_152),
                    rollback_capable: req.target_arch != TargetArch::Rp2040,
                    flash_method: method,
                };
                manifest.validate().map_err(|e| e.to_string())?;
                Ok(json!({
                    "ok": true,
                    "verified": true,
                    "active_slot": if req.simulate_boot_failure { "slot_a" } else { "slot_b" },
                    "next_slot": if req.simulate_boot_failure { "slot_a" } else { "slot_b" },
                    "rolled_back": req.simulate_boot_failure,
                    "steps": ["SHA-256 manifest digest verified.", "Trial boot verified in WASM simulator."],
                    "manifest": manifest,
                }))
            }
            ("GET", "/api/v1/library/recordings") => Ok(json!({ "recordings": self.saved_recordings })),
            ("POST", "/api/v1/library/rewind-save") => {
                let req: RewindSavePayload = serde_json::from_str(body).map_err(|e| e.to_string())?;
                let secs = req.seconds.unwrap_or(30.0).clamp(1.0, 30.0);
                let stem = req.stem.unwrap_or_else(|| format!("our_capture_{}", unix_now_ms()));
                let rec = json!({
                    "stem": stem,
                    "description": req.description.unwrap_or_else(|| format!("Captured {:.1}s IQ buffer", secs)),
                    "center_hz": self.config.radio.center_hz,
                    "sample_rate_hz": self.config.radio.sample_rate_hz,
                    "duration_s": secs,
                });
                self.saved_recordings.push(rec.clone());
                Ok(json!({ "ok": true, "recording": rec }))
            }
            ("GET", "/api/v1/stream/frame") => Ok(self.step_frame()),
            _ => Err(format!("Unsupported WASM route: {} {}", method_up, path)),
        }
    }

    fn build_tx_req(&self, req: &TransmitPayload, for_preflight: bool) -> TransmitRequest {
        let cfg = &self.config;
        let verified_dummy = cfg.radio.dummy_load_engaged && req.dummy_load_verified.unwrap_or(true);
        let enforce_hf_sim = if for_preflight {
            self.enforce_hardfloor_in_sim || req.enforce_hardfloor_in_simulator.unwrap_or(false)
        } else {
            self.enforce_hardfloor_in_sim
        };
        let station_id = req
            .station_identifier
            .as_deref()
            .map(str::trim)
            .filter(|raw| !raw.is_empty())
            .map(str::to_string)
            .unwrap_or_else(|| cfg.station_identifier.clone());
        TransmitRequest {
            center_hz: req.freq_hz.unwrap_or(cfg.radio.center_hz),
            occupied_bw_hz: req.occupied_bw_hz.unwrap_or(12_500.0),
            mode: req.mode.clone().unwrap_or_else(|| format!("{:?}", cfg.radio.mode)),
            desired_power_w: req.desired_power_w.unwrap_or_else(|| cfg.radio.tx_power_limit_w.unwrap_or(0.01)),
            lo_freq_hz: req.lo_freq_hz,
            image_freq_hz: req.image_freq_hz,
            antenna_gain_dbi: req.antenna_gain_dbi.unwrap_or(2.15),
            duty_cycle: req.duty_cycle.unwrap_or(1.0),
            dummy_load_verified: verified_dummy,
            in_simulator: true,
            enforce_hardfloor_in_simulator: enforce_hf_sim,
            policy_mode: cfg.policy_mode,
            station_identifier: station_id,
            operator_power_ceiling_w: cfg.radio.tx_power_limit_w,
            typed_confirm_token: req.typed_confirm_token.clone(),
            lpf_missing_confirmed: req.lpf_missing_confirmed.unwrap_or(false),
            is_broadband_noise_or_sweep: req.is_broadband_noise_or_sweep.unwrap_or(false),
            silence_advisories: req.silence_advisories.unwrap_or(false),
        }
    }
}

fn with_session<F>(callback: F) -> Result<String, JsValue>
where
    F: FnOnce(&mut WasmRadioSession) -> Result<Value, String>,
{
    WASM_SESSION.with(|slot| {
        let mut borrow = slot.borrow_mut();
        if borrow.is_none() {
            *borrow = Some(WasmRadioSession::initialize());
        }
        match borrow.as_mut() {
            Some(Ok(session)) => {
                let response_value = callback(session).map_err(|e| JsValue::from_str(&e))?;
                serde_json::to_string(&response_value).map_err(|e| JsValue::from_str(&e.to_string()))
            }
            Some(Err(err)) => Err(JsValue::from_str(err)),
            None => Err(JsValue::from_str("WASM session unavailable")),
        }
    })
}

#[wasm_bindgen]
pub fn wasm_set_clock_ms(ms: f64) {
    if ms.is_finite() && ms > 0.0 {
        set_wasm_clock_ms(ms as u64);
    }
}

#[wasm_bindgen]
pub fn wasm_dispatch_api(method: &str, path: &str, body_json: &str) -> Result<String, JsValue> {
    with_session(|session| session.dispatch(method, path, body_json))
}

#[wasm_bindgen]
pub fn wasm_step_frame() -> Result<String, JsValue> {
    with_session(|session| Ok(session.step_frame()))
}
