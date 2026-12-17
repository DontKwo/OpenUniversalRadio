use crate::state::{
    build_firmware_catalog, build_safety_inputs, save_rewind_sigmf, synthesize_workbench_preview,
    ActiveHal, DaemonState,
};
use axum::body::Body;
use axum::extract::{Path as AxumPath, State};
use axum::http::{header, HeaderValue, StatusCode, Uri};
use axum::response::{IntoResponse, Response};
use axum::Json;
use our_contracts::{
    to_yaml, utc_now_iso, FirmwareManifest, FlashMethod, HardwareKind, SimEmitter, TargetArch,
};
use our_dsp::{
    decode_adsb_iq, delete_sigmf_recording, list_sigmf_recordings, read_sigmf, validate_sigmf_stem,
};
use our_hal::{FileHal, NetworkHal, NetworkProtocol, RadioHal, RigHamlibHal};
use our_planner::score_antenna;
use our_sim::SimFaults;
use our_transmit::{
    link_budget, power_budget, rf_exposure_oet65, LinkBudgetInput, PowerBudgetInput,
    RfExposureInput,
};
use serde::Deserialize;
use serde_json::{json, Value};
use std::path::{Component, Path, PathBuf};

#[derive(Debug, Deserialize)]
pub struct HalConnectRequest {
    pub backend: String,
    pub endpoint: Option<String>,
    pub stem: Option<String>,
}

#[derive(Debug, Deserialize, Default)]
pub struct SimFaultPatch {
    pub overload_clipping: Option<bool>,
    pub dc_spike_dbfs: Option<Option<f32>>,
    pub image_rejection_db: Option<f32>,
    pub ppm_drift: Option<f64>,
    pub unplugged_antenna: Option<bool>,
    pub low_battery: Option<bool>,
    pub thermal_throttle: Option<bool>,
    pub gps_loss: Option<bool>,
    pub swr_spike: Option<bool>,
    pub interlock_open: Option<bool>,
    pub heartbeat_loss: Option<bool>,
}

#[derive(Debug, Deserialize, Default)]
pub struct SimFaultRequest {
    pub scenario_id: Option<String>,
    pub faults: Option<SimFaults>,
    pub patch: Option<SimFaultPatch>,
    pub enforce_hardfloor_in_simulator: Option<bool>,
    pub add_emitter: Option<SimEmitter>,
    pub remove_emitter_id: Option<String>,
}

#[derive(Debug, Deserialize, Default)]
pub struct SimAntennaRequest {
    pub antenna_id: Option<String>,
    pub dummy_load_engaged: Option<bool>,
    pub amplifier_id: Option<Option<String>>,
    pub filter_id: Option<Option<String>>,
}

#[derive(Debug, Deserialize)]
pub struct FlashDryrunRequest {
    pub variant: String,
    pub target_arch: TargetArch,
    pub sha256: Option<String>,
    pub size_bytes: Option<u64>,
    #[serde(default)]
    pub simulate_boot_failure: bool,
}

#[derive(Debug, Deserialize)]
pub struct WorkbenchRequest {
    pub prompt: String,
    #[serde(default = "default_artifact_kind")]
    pub artifact_kind: String,
}

fn default_artifact_kind() -> String {
    "task".to_string()
}

#[derive(Debug, Deserialize, Default)]
pub struct RewindSaveRequest {
    pub seconds: Option<f64>,
    pub stem: Option<String>,
    pub description: Option<String>,
}

pub async fn get_sim_scenarios(State(state): State<DaemonState>) -> Json<Value> {
    let g = state.inner.read().await;
    Json(json!({
        "active_scenario_id": g.sim_hal.engine().scenario().id,
        "scenarios": g.data.scenarios,
    }))
}

pub async fn post_sim_fault(
    State(state): State<DaemonState>,
    Json(req): Json<SimFaultRequest>,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    let mut g = state.inner.write().await;

    if let Some(ref scen_id) = req.scenario_id {
        let scen = g.data.scenario_by_id(scen_id).cloned().ok_or_else(|| {
            (
                StatusCode::NOT_FOUND,
                Json(json!({ "ok": false, "error": format!("unknown scenario '{}'", scen_id) })),
            )
        })?;
        g.config.radio.center_hz = scen.center_hz;
        g.config.radio.sample_rate_hz = scen.sample_rate_hz;
        let cap_rate = g.iq_buffer.sample_rate_hz();
        g.iq_buffer.reconfigure(cap_rate, scen.center_hz);
        g.sim_hal.engine_mut().set_scenario(scen);
        if let Ok(yaml_str) = to_yaml(&g.config) {
            g.config_yaml = yaml_str;
        }
    }

    if let Some(f) = req.faults {
        g.sim_hal.engine_mut().set_faults(f);
    } else if let Some(p) = req.patch {
        let mut cur = g.sim_hal.engine().faults().clone();
        if let Some(v) = p.overload_clipping {
            cur.overload_clipping = v;
        }
        if let Some(v) = p.dc_spike_dbfs {
            cur.dc_spike_dbfs = v;
        }
        if let Some(v) = p.image_rejection_db {
            cur.image_rejection_db = v;
        }
        if let Some(v) = p.ppm_drift {
            cur.ppm_drift = v;
        }
        if let Some(v) = p.unplugged_antenna {
            cur.unplugged_antenna = v;
        }
        if let Some(v) = p.low_battery {
            cur.low_battery = v;
        }
        if let Some(v) = p.thermal_throttle {
            cur.thermal_throttle = v;
        }
        if let Some(v) = p.gps_loss {
            cur.gps_loss = v;
        }
        if let Some(v) = p.swr_spike {
            cur.swr_spike = v;
        }
        if let Some(v) = p.interlock_open {
            cur.interlock_open = v;
        }
        if let Some(v) = p.heartbeat_loss {
            cur.heartbeat_loss = v;
        }
        g.sim_hal.engine_mut().set_faults(cur);
    }

    if let Some(em) = req.add_emitter {
        g.sim_hal.engine_mut().add_emitter(em);
    }
    if let Some(rem) = req.remove_emitter_id {
        g.sim_hal.engine_mut().remove_emitter(&rem);
    }
    if let Some(enf) = req.enforce_hardfloor_in_simulator {
        g.enforce_hardfloor_in_sim = enf;
    }

    let safety_in = build_safety_inputs(&g);
    let safety_out = g.transmit.step_safety(&safety_in);
    if !g.transmit.is_tx_active() {
        g.unkey_active_hal();
    }

    Ok(Json(json!({
        "ok": true,
        "scenario_id": g.sim_hal.engine().scenario().id,
        "enforce_hardfloor_in_simulator": g.enforce_hardfloor_in_sim,
        "faults": g.sim_hal.engine().faults(),
        "telemetry": g.sim_hal.engine().telemetry(),
        "safety_state": g.transmit.safety_state(),
        "safety_outputs": safety_out,
    })))
}

pub async fn post_sim_antenna(
    State(state): State<DaemonState>,
    Json(req): Json<SimAntennaRequest>,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    let mut g = state.inner.write().await;

    if let Some(ref ant_id) = req.antenna_id {
        let profile = g.data.profile_by_id(ant_id).cloned().ok_or_else(|| {
            (
                StatusCode::NOT_FOUND,
                Json(json!({ "ok": false, "error": format!("unknown antenna '{}'", ant_id) })),
            )
        })?;
        if profile.kind != HardwareKind::Antenna {
            return Err((
                StatusCode::BAD_REQUEST,
                Json(json!({ "ok": false, "error": "selected profile is not an antenna" })),
            ));
        }
        g.config.radio.active_antenna = ant_id.clone();
    }
    if let Some(dummy) = req.dummy_load_engaged {
        g.config.radio.dummy_load_engaged = dummy;
    }
    if let Some(amp) = req.amplifier_id {
        if let Some(ref amp_id) = amp {
            let p = g.data.profile_by_id(amp_id).ok_or_else(|| {
                (
                    StatusCode::NOT_FOUND,
                    Json(json!({ "ok": false, "error": format!("unknown amplifier '{}'", amp_id) })),
                )
            })?;
            if p.kind != HardwareKind::Amplifier {
                return Err((
                    StatusCode::BAD_REQUEST,
                    Json(json!({ "ok": false, "error": "selected profile is not an amplifier" })),
                ));
            }
        }
        g.config.radio.active_amplifier = amp;
    }
    if let Some(flt) = req.filter_id {
        if let Some(ref flt_id) = flt {
            let p = g.data.profile_by_id(flt_id).ok_or_else(|| {
                (
                    StatusCode::NOT_FOUND,
                    Json(json!({ "ok": false, "error": format!("unknown filter/LNA '{}'", flt_id) })),
                )
            })?;
            if !matches!(p.kind, HardwareKind::Filter | HardwareKind::Lna) {
                return Err((
                    StatusCode::BAD_REQUEST,
                    Json(json!({ "ok": false, "error": "selected profile is not a filter or LNA" })),
                ));
            }
        }
        g.config.radio.active_filter = flt;
    }
    if let Ok(yaml_str) = to_yaml(&g.config) {
        g.config_yaml = yaml_str;
    }

    let ant_profile = g
        .data
        .profile_by_id(&g.config.radio.active_antenna)
        .cloned()
        .ok_or_else(|| {
            (
                StatusCode::BAD_REQUEST,
                Json(json!({ "ok": false, "error": "active antenna missing" })),
            )
        })?;
    let swr = ant_profile.expected_swr.unwrap_or(1.4) as f32;
    let dummy_load_engaged = g.config.radio.dummy_load_engaged;
    let ant_id = ant_profile.id.clone();
    g.sim_hal.engine_mut().set_antenna(ant_id, swr, dummy_load_engaged);

    let score = score_antenna(&ant_profile, g.config.radio.center_hz, false);
    Ok(Json(json!({
        "ok": true,
        "config": g.config,
        "telemetry": g.sim_hal.engine().telemetry(),
        "antenna_score": score,
    })))
}

pub async fn post_tool_rf_exposure(Json(input): Json<RfExposureInput>) -> Json<Value> {
    Json(json!(rf_exposure_oet65(&input)))
}

pub async fn post_tool_link_budget(Json(input): Json<LinkBudgetInput>) -> Json<Value> {
    Json(json!(link_budget(&input)))
}

pub async fn post_tool_power_budget(Json(input): Json<PowerBudgetInput>) -> Json<Value> {
    Json(json!(power_budget(&input)))
}

pub async fn get_packs(State(state): State<DaemonState>) -> Json<Value> {
    let g = state.inner.read().await;
    Json(json!({
        "active_theme_id": g.config.theme_id,
        "packs": g.data.packs,
    }))
}

pub async fn get_firmware_catalog() -> Json<Value> {
    let variants = build_firmware_catalog();
    Json(json!({
        "variants": variants,
        "mcu_targets": [
            { "id": "rp2040", "name": "Raspberry Pi Pico / Safety Controller", "flash_method": "uf2", "safety_no_std": true },
            { "id": "esp32s3", "name": "ESP32-S3 Handheld Lite-MCU", "flash_method": "webserial", "ota_partitions": ["ota_0", "ota_1"] },
            { "id": "aarch64-pi4", "name": "Raspberry Pi 4 SBC Image", "flash_method": "pi_tryboot_ab", "rollback": true },
            { "id": "x86_64", "name": "x86_64 N100 Mini-PC / Laptop", "flash_method": "native_installer", "rollback": true }
        ],
        "sdk_templates": [
            { "id": "our_app_cw_beacon", "language": "cpp20", "macro": "REGISTER_OUR_APP", "description": "Class 3 Lite-MCU C++20 app template" },
            { "id": "safety_hook_custom", "language": "rust_no_std", "trait": "SafetyHook", "description": "RP2040 custom Safety Controller hook" },
            { "id": "wasm_dsp_demod", "language": "rust_wasm32", "target": "wasm32-unknown-unknown", "description": "Sandboxed browser/daemon DSP plugin" }
        ]
    }))
}

pub async fn post_firmware_flash_dryrun(
    Json(req): Json<FlashDryrunRequest>,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    let method = match req.target_arch {
        TargetArch::Rp2040 => FlashMethod::Uf2,
        TargetArch::Esp32S3 => FlashMethod::Webserial,
        TargetArch::Aarch64Pi4 => FlashMethod::PiTrybootAb,
        TargetArch::X86_64 | TargetArch::Wasm32 => FlashMethod::NativeInstaller,
    };
    let manifest = FirmwareManifest {
        variant: req.variant.clone(),
        target_arch: req.target_arch,
        version: "0.1.0".to_string(),
        sha256: req.sha256.unwrap_or_else(|| "a".repeat(64)),
        size_bytes: req.size_bytes.unwrap_or(2_097_152),
        rollback_capable: req.target_arch != TargetArch::Rp2040,
        flash_method: method,
    };
    manifest.validate().map_err(|e| {
        (
            StatusCode::BAD_REQUEST,
            Json(json!({ "ok": false, "verified": false, "error": e.to_string() })),
        )
    })?;

    let (active_slot, next_slot, rolled_back, steps) = if req.simulate_boot_failure {
        (
            "slot_a",
            "slot_a",
            true,
            vec![
                "SHA-256 manifest digest verified.".to_string(),
                "Staged image to slot_b / ota_1 inactive partition.".to_string(),
                "Armed tryboot / trial boot watchdog.".to_string(),
                "Simulated boot health probe timed out; automatic rollback restored slot_a.".to_string(),
            ],
        )
    } else {
        (
            "slot_b",
            "slot_b",
            false,
            vec![
                "SHA-256 manifest digest verified.".to_string(),
                "Staged image to slot_b / ota_1 inactive partition.".to_string(),
                "Trial boot healthy; committed slot_b as permanent active partition.".to_string(),
            ],
        )
    };

    Ok(Json(json!({
        "ok": true,
        "verified": true,
        "active_slot": active_slot,
        "next_slot": next_slot,
        "rolled_back": rolled_back,
        "steps": steps,
        "manifest": manifest,
    })))
}

pub async fn get_hal_status(State(state): State<DaemonState>) -> Json<Value> {
    let g = state.inner.read().await;
    let caps = match &g.active_hal {
        ActiveHal::Sim => g.sim_hal.capabilities(),
        ActiveHal::RtlTcp { hal, .. } => hal.capabilities(),
        ActiveHal::File { hal, .. } => hal.capabilities(),
        ActiveHal::RigHamlib { hal, .. } => hal.capabilities(),
    };
    Json(json!({
        "ok": true,
        "backend": g.active_hal_backend(),
        "endpoint": g.active_hal_endpoint(),
        "simulation_active": g.is_simulator_active(),
        "telemetry": g.active_hal_telemetry(),
        "capabilities": caps,
        "last_error": g.hal_last_error,
    }))
}

pub async fn post_hal_connect(
    State(state): State<DaemonState>,
    Json(req): Json<HalConnectRequest>,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    let backend = req.backend.trim().to_ascii_lowercase();
    let mut g = state.inner.write().await;
    g.unkey_active_hal();
    let safety_in = build_safety_inputs(&g);
    let _ = g.transmit.unkey(&safety_in);

    match backend.as_str() {
        "our_sim" | "sim" => {
            g.active_hal = ActiveHal::Sim;
            g.hal_last_error = None;
        }
        "rtl_tcp" => {
            let endpoint = req
                .endpoint
                .as_deref()
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .unwrap_or("127.0.0.1:1234")
                .to_string();
            let mut nhal = NetworkHal::new(endpoint.clone(), NetworkProtocol::RtlTcp);
            if let Err(err) = nhal.connect() {
                let msg = err.to_string();
                g.hal_last_error = Some(msg.clone());
                return Err((
                    StatusCode::BAD_GATEWAY,
                    Json(json!({ "ok": false, "error": msg })),
                ));
            }
            let _ = nhal.tune(g.config.radio.center_hz);
            let _ = nhal.set_sample_rate(g.config.radio.sample_rate_hz.clamp(225_000.0, 3_200_000.0));
            g.active_hal = ActiveHal::RtlTcp { hal: nhal, endpoint };
            g.hal_last_error = None;
        }
        "rig_hamlib" | "hamlib" => {
            let endpoint = req
                .endpoint
                .as_deref()
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .unwrap_or("127.0.0.1:4532")
                .to_string();
            let mut rig = RigHamlibHal::new(endpoint.clone());
            if let Err(err) = rig.connect() {
                let msg = err.to_string();
                g.hal_last_error = Some(msg.clone());
                return Err((
                    StatusCode::BAD_GATEWAY,
                    Json(json!({ "ok": false, "error": msg })),
                ));
            }
            let _ = rig.tune(g.config.radio.center_hz);
            g.active_hal = ActiveHal::RigHamlib { hal: rig, endpoint };
            g.hal_last_error = None;
        }
        "file" | "sigmf" => {
            let stem = req.stem.as_deref().unwrap_or("").trim().to_string();
            validate_sigmf_stem(&stem).map_err(|e| {
                (
                    StatusCode::BAD_REQUEST,
                    Json(json!({ "ok": false, "error": e.to_string() })),
                )
            })?;
            let meta_path = g.recordings_dir.join(format!("{}.sigmf-meta", stem));
            let fhal = FileHal::from_sigmf(meta_path, true).map_err(|e| {
                (
                    StatusCode::NOT_FOUND,
                    Json(json!({ "ok": false, "error": e.to_string() })),
                )
            })?;
            let tel = fhal.telemetry();
            g.config.radio.center_hz = tel.center_hz;
            g.config.radio.sample_rate_hz = tel.sample_rate_hz;
            g.active_hal = ActiveHal::File { hal: fhal, stem };
            g.hal_last_error = None;
        }
        _ => {
            return Err((
                StatusCode::BAD_REQUEST,
                Json(json!({ "ok": false, "error": format!("unsupported HAL backend '{}'", backend) })),
            ));
        }
    }

    Ok(Json(json!({
        "ok": true,
        "backend": g.active_hal_backend(),
        "endpoint": g.active_hal_endpoint(),
        "simulation_active": g.is_simulator_active(),
        "telemetry": g.active_hal_telemetry(),
    })))
}

pub async fn post_hal_disconnect(State(state): State<DaemonState>) -> Json<Value> {
    let mut g = state.inner.write().await;
    g.unkey_active_hal();
    let safety_in = build_safety_inputs(&g);
    let _ = g.transmit.unkey(&safety_in);
    g.active_hal = ActiveHal::Sim;
    g.hal_last_error = None;
    Json(json!({
        "ok": true,
        "backend": "our_sim",
        "simulation_active": true,
    }))
}

pub async fn post_workbench_generate(
    State(state): State<DaemonState>,
    Json(req): Json<WorkbenchRequest>,
) -> Json<Value> {
    let guard = state.inner.read().await;
    Json(synthesize_workbench_preview(&req.prompt, &req.artifact_kind, &guard.data.packs))
}

pub async fn get_recording_meta(
    State(state): State<DaemonState>,
    AxumPath(stem): AxumPath<String>,
) -> Response {
    if validate_sigmf_stem(&stem).is_err() {
        return (StatusCode::BAD_REQUEST, Json(json!({ "ok": false, "error": "invalid stem" }))).into_response();
    }
    let meta_path = { state.inner.read().await.recordings_dir.join(format!("{}.sigmf-meta", stem)) };
    match tokio::fs::read(&meta_path).await {
        Ok(bytes) => {
            let mut resp = Response::new(Body::from(bytes));
            *resp.status_mut() = StatusCode::OK;
            resp.headers_mut().insert(
                header::CONTENT_TYPE,
                HeaderValue::from_static("application/json; charset=utf-8"),
            );
            resp
        }
        Err(_) => (StatusCode::NOT_FOUND, "Recording metadata not found").into_response(),
    }
}

pub async fn get_recording_data(
    State(state): State<DaemonState>,
    AxumPath(stem): AxumPath<String>,
) -> Response {
    if validate_sigmf_stem(&stem).is_err() {
        return (StatusCode::BAD_REQUEST, "Invalid recording stem").into_response();
    }
    let data_path = { state.inner.read().await.recordings_dir.join(format!("{}.sigmf-data", stem)) };
    match tokio::fs::read(&data_path).await {
        Ok(bytes) => {
            let mut resp = Response::new(Body::from(bytes));
            *resp.status_mut() = StatusCode::OK;
            resp.headers_mut().insert(
                header::CONTENT_TYPE,
                HeaderValue::from_static("application/octet-stream"),
            );
            if let Ok(disp) = HeaderValue::from_str(&format!("attachment; filename=\"{}.sigmf-data\"", stem)) {
                resp.headers_mut().insert(header::CONTENT_DISPOSITION, disp);
            }
            resp
        }
        Err(_) => (StatusCode::NOT_FOUND, "Recording IQ data not found").into_response(),
    }
}

pub async fn delete_recording_handler(
    State(state): State<DaemonState>,
    AxumPath(stem): AxumPath<String>,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    validate_sigmf_stem(&stem).map_err(|e| {
        (
            StatusCode::BAD_REQUEST,
            Json(json!({ "ok": false, "error": e.to_string() })),
        )
    })?;
    let mut g = state.inner.write().await;
    if let ActiveHal::File { stem: ref active_stem, .. } = g.active_hal {
        if active_stem == &stem {
            g.active_hal = ActiveHal::Sim;
        }
    }
    let deleted = delete_sigmf_recording(&g.recordings_dir, &stem).map_err(|e| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "ok": false, "error": e.to_string() })),
        )
    })?;
    if !deleted {
        return Err((
            StatusCode::NOT_FOUND,
            Json(json!({ "ok": false, "error": format!("recording '{}' not found", stem) })),
        ));
    }
    Ok(Json(json!({ "ok": true, "deleted": stem })))
}

pub async fn post_recording_replay(
    State(state): State<DaemonState>,
    AxumPath(stem): AxumPath<String>,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    validate_sigmf_stem(&stem).map_err(|e| {
        (
            StatusCode::BAD_REQUEST,
            Json(json!({ "ok": false, "error": e.to_string() })),
        )
    })?;
    let mut g = state.inner.write().await;
    g.unkey_active_hal();
    let meta_path = g.recordings_dir.join(format!("{}.sigmf-meta", stem));
    let fhal = FileHal::from_sigmf(meta_path, true).map_err(|e| {
        (
            StatusCode::NOT_FOUND,
            Json(json!({ "ok": false, "error": e.to_string() })),
        )
    })?;
    let tel = fhal.telemetry();
    g.config.radio.center_hz = tel.center_hz;
    g.config.radio.sample_rate_hz = tel.sample_rate_hz.max(8000.0);
    g.active_hal = ActiveHal::File {
        hal: fhal,
        stem: stem.clone(),
    };
    g.hal_last_error = None;
    Ok(Json(json!({
        "ok": true,
        "backend": "file",
        "stem": stem,
        "center_hz": g.config.radio.center_hz,
        "sample_rate_hz": g.config.radio.sample_rate_hz,
    })))
}

pub async fn get_library_recordings(State(state): State<DaemonState>) -> Json<Value> {
    let g = state.inner.read().await;
    let recordings = list_sigmf_recordings(&g.recordings_dir).unwrap_or_default();
    Json(json!({
        "recordings_dir": g.recordings_dir.display().to_string(),
        "recordings": recordings,
    }))
}

pub async fn post_library_rewind_save(
    State(state): State<DaemonState>,
    Json(req): Json<RewindSaveRequest>,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    let g = state.inner.read().await;
    let secs = req.seconds.unwrap_or(2.0).clamp(0.1, 30.0);
    let default_stem = format!(
        "rewind_{}",
        utc_now_iso().replace(':', "-").replace('T', "_")
    );
    let stem = req
        .stem
        .as_deref()
        .map(sanitize_stem)
        .filter(|s| !s.is_empty())
        .unwrap_or(default_stem);
    let desc = req
        .description
        .unwrap_or_else(|| format!("OUR Rewind IQ ({:.1} s)", secs));
    let info = save_rewind_sigmf(&g, secs, &stem, &desc).map_err(|e| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "ok": false, "error": e.to_string() })),
        )
    })?;
    Ok(Json(json!({
        "ok": true,
        "recording": info,
    })))
}

fn sanitize_stem(raw: &str) -> String {
    raw.chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '_' || *c == '-')
        .collect()
}

fn is_missing_asset_path(rel: &str) -> bool {
    let ext = Path::new(rel)
        .extension()
        .and_then(|s| s.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    matches!(
        ext.as_str(),
        "js" | "mjs" | "css" | "wasm" | "png" | "jpg" | "jpeg" | "svg" | "ico" | "map" | "json" | "webmanifest"
    )
}

pub async fn static_ui_fallback(State(state): State<DaemonState>, uri: Uri) -> Response {
    let ui_dir = { state.inner.read().await.ui_dir.clone() };
    let rel = uri.path().trim_start_matches('/');
    if rel.starts_with("api/") {
        return (
            StatusCode::NOT_FOUND,
            Json(json!({ "ok": false, "error": "endpoint not found" })),
        )
            .into_response();
    }

    let safe_rel = sanitize_rel_path(rel);
    let safe_rel_str = safe_rel.to_string_lossy().replace('\\', "/");
    let candidate = if safe_rel.as_os_str().is_empty() {
        ui_dir.join("index.html")
    } else {
        ui_dir.join(&safe_rel)
    };

    if candidate.is_file() {
        if let (Ok(canon_root), Ok(canon_cand)) =
            (std::fs::canonicalize(&ui_dir), std::fs::canonicalize(&candidate))
        {
            if !canon_cand.starts_with(&canon_root) {
                return (StatusCode::FORBIDDEN, "Forbidden").into_response();
            }
            return serve_disk_ui_file(&canon_cand).await;
        }
        return (StatusCode::NOT_FOUND, "Not Found").into_response();
    }

    if let Some(bytes) = crate::embedded::lookup_embedded_ui(&safe_rel_str) {
        let mime_path = if safe_rel_str.is_empty() {
            Path::new("index.html")
        } else {
            Path::new(&safe_rel_str)
        };
        return build_static_response(bytes.to_vec(), content_type_for(mime_path));
    }

    if !safe_rel_str.is_empty() && is_missing_asset_path(&safe_rel_str) {
        return (StatusCode::NOT_FOUND, "Asset not found").into_response();
    }

    let disk_index = ui_dir.join("index.html");
    if disk_index.is_file() {
        if let (Ok(canon_root), Ok(canon_idx)) =
            (std::fs::canonicalize(&ui_dir), std::fs::canonicalize(&disk_index))
        {
            if canon_idx.starts_with(&canon_root) {
                return serve_disk_ui_file(&canon_idx).await;
            }
        }
    }

    if let Some(index_bytes) = crate::embedded::lookup_embedded_ui("index.html") {
        return build_static_response(index_bytes.to_vec(), "text/html; charset=utf-8");
    }

    build_static_response(
        b"<!doctype html><html><head><meta charset=\"utf-8\"><title>Open Universal Radio</title></head><body><h1>Open Universal Radio Daemon</h1><p>API running at <code>/api/v1/status</code>. Build frontend UI into <code>software/ui/dist</code>.</p></body></html>".to_vec(),
        "text/html; charset=utf-8",
    )
}

pub async fn get_bandplans(State(state): State<DaemonState>) -> Json<Value> {
    let g = state.inner.read().await;
    Json(json!({
        "ok": true,
        "active_region": g.config.region,
        "regions": g.data.bandplan_regions(),
        "bandplan": g.transmit.bandplan(),
    }))
}

const MAX_DECODER_INGEST_BYTES: usize = 1_048_576;

#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct DecoderIngestEnvelope {
    payload: String,
}

pub async fn post_decoder_ingest(
    State(state): State<DaemonState>,
    body: String,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    if body.len() > MAX_DECODER_INGEST_BYTES {
        return Err((
            StatusCode::PAYLOAD_TOO_LARGE,
            Json(json!({ "ok": false, "error": "decoder payload exceeds 1 MiB limit" })),
        ));
    }
    let payload_text = if let Ok(envelope) = serde_json::from_str::<DecoderIngestEnvelope>(&body) {
        envelope.payload
    } else {
        body
    };
    let events = crate::decoders::parse_external_decoder_payload(&payload_text);
    if events.is_empty() {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(json!({ "ok": false, "error": "no recognized readsb, AIS-catcher, or direwolf events in payload" })),
        ));
    }
    let added = events.len();
    let mut g = state.inner.write().await;
    g.push_external_events(events.clone());
    Ok(Json(json!({
        "ok": true,
        "added": added,
        "events": events,
    })))
}

pub async fn post_recording_decode_adsb(
    State(state): State<DaemonState>,
    AxumPath(stem): AxumPath<String>,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    validate_sigmf_stem(&stem).map_err(|e| {
        (
            StatusCode::BAD_REQUEST,
            Json(json!({ "ok": false, "error": e.to_string() })),
        )
    })?;
    let meta_path = { state.inner.read().await.recordings_dir.join(format!("{}.sigmf-meta", stem)) };
    let (meta, samples) = read_sigmf(&meta_path).map_err(|e| {
        (
            StatusCode::NOT_FOUND,
            Json(json!({ "ok": false, "error": e.to_string() })),
        )
    })?;
    let decoded = decode_adsb_iq(&samples, meta.global.sample_rate, None, None);
    let mut new_events = Vec::new();
    let ts = utc_now_iso();
    for (idx, m) in decoded.iter().enumerate() {
        let label = m.callsign.clone().unwrap_or_else(|| format!("ICAO {}", m.icao_hex));
        let alt_m = m.altitude_ft.map(|ft| (ft as f64) * 0.3048);
        let alt_str = m.altitude_ft.map(|ft| format!(" {} ft", ft)).unwrap_or_default();
        new_events.push(our_sim::DecodedEvent {
            id: format!("dec_adsb_{}_{}_{}", stem, m.icao_hex, idx),
            timestamp: ts.clone(),
            protocol: "ADSB".to_string(),
            freq_hz: meta
                .captures
                .first()
                .map(|c| c.frequency)
                .unwrap_or(1_090_000_000.0),
            summary: format!("Decoded Mode-S DF{} ICAO {}{} SNR {:.1} dB", m.downlink_format, m.icao_hex, alt_str, m.snr_db),
            callsign_or_id: label,
            lat: m.lat,
            lon: m.lon,
            altitude_m: alt_m,
            snr_db: m.snr_db,
            source: "decoded".to_string(),
        });
    }
    let mut g = state.inner.write().await;
    if !new_events.is_empty() {
        g.push_external_events(new_events.clone());
    }
    Ok(Json(json!({
        "ok": true,
        "stem": stem,
        "count": decoded.len(),
        "messages": decoded,
        "events": new_events,
    })))
}

async fn serve_disk_ui_file(path: &Path) -> Response {
    match tokio::fs::read(path).await {
        Ok(bytes) => build_static_response(bytes, content_type_for(path)),
        Err(_) => (StatusCode::NOT_FOUND, "Not Found").into_response(),
    }
}

fn build_static_response(bytes: Vec<u8>, mime: &'static str) -> Response {
    let mut resp = Response::new(Body::from(bytes));
    *resp.status_mut() = StatusCode::OK;
    resp.headers_mut()
        .insert(header::CONTENT_TYPE, HeaderValue::from_static(mime));
    resp
}

fn sanitize_rel_path(rel: &str) -> PathBuf {
    let mut out = PathBuf::new();
    for comp in Path::new(rel).components() {
        if let Component::Normal(part) = comp {
            out.push(part);
        }
    }
    out
}

fn content_type_for(path: &Path) -> &'static str {
    match path.extension().and_then(|s| s.to_str()).unwrap_or("") {
        "html" => "text/html; charset=utf-8",
        "js" | "mjs" => "application/javascript; charset=utf-8",
        "css" => "text/css; charset=utf-8",
        "json" => "application/json; charset=utf-8",
        "webmanifest" => "application/manifest+json; charset=utf-8",
        "svg" => "image/svg+xml",
        "png" => "image/png",
        "ico" => "image/x-icon",
        "wasm" => "application/wasm",
        _ => "application/octet-stream",
    }
}
