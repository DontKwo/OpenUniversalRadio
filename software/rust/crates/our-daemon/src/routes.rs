use crate::routes_ops::{
    get_firmware_catalog, get_library_recordings, get_packs, get_sim_scenarios, post_firmware_flash_dryrun,
    post_library_rewind_save, post_sim_antenna, post_sim_fault, post_tool_link_budget,
    post_tool_power_budget, post_tool_rf_exposure, post_workbench_generate, static_ui_fallback,
};
use crate::state::{apply_config_update, build_safety_inputs, DaemonState};
use crate::ws::ws_stream_handler;
use axum::extract::{Path as AxumPath, State};
use axum::http::StatusCode;
use axum::routing::{get, post};
use axum::{Json, Router};
use our_contracts::{from_yaml_str, to_yaml, utc_now_iso, OurSystemConfig, RadioMode, TaskDirection};
use our_hal::RadioHal;
use our_planner::{plan_signal_chain, score_tasks, SignalChainRequest};
use our_sim::VirtualTxEmission;
use our_transmit::TransmitRequest;
use serde::Deserialize;
use serde_json::{json, Value};
use tower_http::cors::{Any, CorsLayer};

#[derive(Debug, Deserialize, Default)]
pub struct ConfigUpdateRequest {
    pub config: Option<OurSystemConfig>,
    pub raw_yaml: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct PlanApiRequest {
    pub freq_hz: f64,
    #[serde(default = "default_mode_str")]
    pub mode: String,
    #[serde(default = "default_dir_rx")]
    pub direction: TaskDirection,
    #[serde(default)]
    pub desired_tx_power_w: f64,
    pub dummy_load_engaged: Option<bool>,
    pub sdr_id: Option<String>,
    pub antenna_id: Option<String>,
    pub amplifier_id: Option<String>,
    pub filter_id: Option<String>,
    pub lna_id: Option<String>,
}

fn default_mode_str() -> String {
    "FM".to_string()
}

fn default_dir_rx() -> TaskDirection {
    TaskDirection::Rx
}

#[derive(Debug, Deserialize, Default)]
pub struct TransmitApiRequest {
    pub freq_hz: Option<f64>,
    pub occupied_bw_hz: Option<f64>,
    pub mode: Option<String>,
    pub desired_power_w: Option<f64>,
    pub lo_freq_hz: Option<f64>,
    pub image_freq_hz: Option<f64>,
    pub antenna_gain_dbi: Option<f64>,
    pub duty_cycle: Option<f64>,
    pub dummy_load_verified: Option<bool>,
    pub in_simulator: Option<bool>,
    pub enforce_hardfloor_in_simulator: Option<bool>,
    pub typed_confirm_token: Option<String>,
    pub lpf_missing_confirmed: Option<bool>,
    pub is_broadband_noise_or_sweep: Option<bool>,
    pub silence_advisories: Option<bool>,
}

#[derive(Debug, Deserialize, Default)]
pub struct SafetyArmRequest {
    pub armed: Option<bool>,
}

#[derive(Debug, Deserialize, Default)]
pub struct SafetyResetRequest {
    #[serde(default)]
    pub clear_sim_faults: bool,
}

pub fn build_router(state: DaemonState) -> Router {
    let api = Router::new()
        .route("/health", get(get_health))
        .route("/status", get(get_status))
        .route("/config", get(get_config).put(put_config))
        .route("/config/revert", post(post_config_revert))
        .route("/tasks", get(get_tasks))
        .route("/tasks/{id}/activate", post(post_task_activate))
        .route("/profiles", get(get_profiles))
        .route("/plan", post(post_plan))
        .route("/self-test", post(post_self_test))
        .route("/transmit/preflight", post(post_transmit_preflight))
        .route("/transmit/key", post(post_transmit_key))
        .route("/transmit/unkey", post(post_transmit_unkey))
        .route("/transmit/log", get(get_transmit_log))
        .route("/safety/state", get(get_safety_state))
        .route("/safety/arm", post(post_safety_arm))
        .route("/safety/reset", post(post_safety_reset))
        .route("/sim/scenarios", get(get_sim_scenarios))
        .route("/sim/fault", post(post_sim_fault))
        .route("/sim/antenna", post(post_sim_antenna))
        .route("/tools/rf-exposure", post(post_tool_rf_exposure))
        .route("/tools/link-budget", post(post_tool_link_budget))
        .route("/tools/power-budget", post(post_tool_power_budget))
        .route("/packs", get(get_packs))
        .route("/firmware/catalog", get(get_firmware_catalog))
        .route("/firmware/flash-dryrun", post(post_firmware_flash_dryrun))
        .route("/workbench/generate", post(post_workbench_generate))
        .route("/library/recordings", get(get_library_recordings))
        .route("/library/rewind-save", post(post_library_rewind_save))
        .route("/ws/stream", get(ws_stream_handler));

    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods(Any)
        .allow_headers(Any);

    Router::new()
        .nest("/api/v1", api)
        .route("/ws/stream", get(ws_stream_handler))
        .fallback(static_ui_fallback)
        .layer(cors)
        .with_state(state)
}

async fn get_health(State(state): State<DaemonState>) -> Json<Value> {
    let g = state.inner.read().await;
    Json(json!({
        "ok": true,
        "service": "our-daemon",
        "version": env!("CARGO_PKG_VERSION"),
        "variant": g.variant,
        "timestamp": utc_now_iso(),
    }))
}

async fn get_status(State(state): State<DaemonState>) -> Json<Value> {
    let g = state.inner.read().await;
    let safety_in = build_safety_inputs(&g);
    let safety_out = g.transmit.safety_controller().evaluate_with_halted_firmware(&safety_in);
    Json(json!({
        "config": g.config,
        "hal": g.sim_hal.telemetry(),
        "sim": g.sim_hal.engine().telemetry(),
        "faults": g.sim_hal.engine().faults(),
        "safety_state": g.transmit.safety_state(),
        "safety_outputs": safety_out,
        "arm_switch_on": g.arm_switch_on,
        "tx_active": g.transmit.is_tx_active(),
        "active_power_w": g.transmit.active_power_w(),
        "active_freq_hz": g.transmit.active_freq_hz(),
        "active_task_id": g.active_task_id,
        "compile_variant": g.variant,
        "simulation_banner": true,
        "timestamp": utc_now_iso(),
    }))
}

async fn get_config(State(state): State<DaemonState>) -> Json<Value> {
    let g = state.inner.read().await;
    Json(json!({
        "config": g.config,
        "raw_yaml": g.config_yaml,
        "has_backup": true,
    }))
}

async fn put_config(
    State(state): State<DaemonState>,
    Json(req): Json<ConfigUpdateRequest>,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    let (new_cfg, raw_opt) = if let Some(raw) = req.raw_yaml {
        let parsed: OurSystemConfig = from_yaml_str(&raw).map_err(|e| {
            (
                StatusCode::BAD_REQUEST,
                Json(json!({ "ok": false, "error": e.to_string() })),
            )
        })?;
        (parsed, Some(raw))
    } else if let Some(cfg) = req.config {
        (cfg, None)
    } else {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(json!({ "ok": false, "error": "provide either config or raw_yaml" })),
        ));
    };

    let mut g = state.inner.write().await;
    apply_config_update(&mut g, new_cfg, raw_opt).map_err(|err| {
        (
            StatusCode::BAD_REQUEST,
            Json(json!({ "ok": false, "error": err })),
        )
    })?;

    Ok(Json(json!({
        "ok": true,
        "config": g.config,
        "raw_yaml": g.config_yaml,
    })))
}

async fn post_config_revert(
    State(state): State<DaemonState>,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    let mut g = state.inner.write().await;
    let backup_cfg = g.last_good_config.clone();
    let backup_yaml = g.last_good_config_yaml.clone();
    apply_config_update(&mut g, backup_cfg, Some(backup_yaml)).map_err(|e| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "ok": false, "error": e })),
        )
    })?;
    Ok(Json(json!({
        "ok": true,
        "config": g.config,
        "raw_yaml": g.config_yaml,
    })))
}

async fn get_tasks(State(state): State<DaemonState>) -> Json<Value> {
    let g = state.inner.read().await;
    let sdr = g
        .data
        .profile_by_id(&g.config.radio.active_sdr)
        .unwrap_or(&g.data.profiles[0]);
    let ant = g
        .data
        .profile_by_id(&g.config.radio.active_antenna)
        .unwrap_or(&g.data.profiles[0]);
    let flt = g
        .config
        .radio
        .active_filter
        .as_deref()
        .and_then(|id| g.data.profile_by_id(id));
    let scored = score_tasks(&g.data.tasks, sdr, ant, flt);
    Json(json!({ "tasks": scored }))
}

async fn post_task_activate(
    State(state): State<DaemonState>,
    AxumPath(id): AxumPath<String>,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    let mut g = state.inner.write().await;
    let task = g.data.task_by_id(&id).cloned().ok_or_else(|| {
        (
            StatusCode::NOT_FOUND,
            Json(json!({ "ok": false, "error": format!("task '{}' not found", id) })),
        )
    })?;

    let mut next_cfg = g.config.clone();
    next_cfg.radio.center_hz = task.center_hz;
    next_cfg.radio.mode = parse_radio_mode(&task.mode);
    if let Some(ref flt) = task.recommended_filter {
        next_cfg.radio.active_filter = Some(flt.clone());
    }
    let next_yaml = to_yaml(&next_cfg).map_err(|e| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "ok": false, "error": e.to_string() })),
        )
    })?;
    apply_config_update(&mut g, next_cfg, Some(next_yaml)).map_err(|e| {
        (
            StatusCode::BAD_REQUEST,
            Json(json!({ "ok": false, "error": e })),
        )
    })?;
    g.active_task_id = Some(task.id.clone());

    let sdr = g
        .data
        .profile_by_id(&g.config.radio.active_sdr)
        .unwrap_or(&g.data.profiles[0]);
    let ant = g
        .data
        .profile_by_id(&g.config.radio.active_antenna)
        .unwrap_or(&g.data.profiles[0]);
    let flt = g
        .config
        .radio
        .active_filter
        .as_deref()
        .and_then(|fid| g.data.profile_by_id(fid));

    let plan = plan_signal_chain(&SignalChainRequest {
        freq_hz: task.center_hz,
        mode: &task.mode,
        direction: task.direction,
        desired_tx_power_w: if task.direction == TaskDirection::Rx {
            0.0
        } else {
            0.01
        },
        dummy_load_engaged: g.config.radio.dummy_load_engaged,
        sdr,
        antenna: ant,
        amplifier: None,
        filter: flt,
        lna: None,
    });

    Ok(Json(json!({
        "ok": true,
        "task": task,
        "plan": plan,
        "config": g.config,
    })))
}

async fn get_profiles(State(state): State<DaemonState>) -> Json<Value> {
    let g = state.inner.read().await;
    Json(json!({ "profiles": g.data.profiles }))
}

async fn post_plan(
    State(state): State<DaemonState>,
    Json(req): Json<PlanApiRequest>,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    let g = state.inner.read().await;
    let sdr_id = req.sdr_id.as_deref().unwrap_or(&g.config.radio.active_sdr);
    let ant_id = req
        .antenna_id
        .as_deref()
        .unwrap_or(&g.config.radio.active_antenna);

    let sdr = g.data.profile_by_id(sdr_id).ok_or_else(|| {
        (
            StatusCode::BAD_REQUEST,
            Json(json!({ "ok": false, "error": format!("unknown SDR '{}'", sdr_id) })),
        )
    })?;
    let ant = g.data.profile_by_id(ant_id).ok_or_else(|| {
        (
            StatusCode::BAD_REQUEST,
            Json(json!({ "ok": false, "error": format!("unknown antenna '{}'", ant_id) })),
        )
    })?;

    let amp = req
        .amplifier_id
        .as_deref()
        .or(g.config.radio.active_amplifier.as_deref())
        .and_then(|id| g.data.profile_by_id(id));
    let flt = req
        .filter_id
        .as_deref()
        .or(g.config.radio.active_filter.as_deref())
        .and_then(|id| g.data.profile_by_id(id));
    let lna = req
        .lna_id
        .as_deref()
        .and_then(|id| g.data.profile_by_id(id));

    let plan = plan_signal_chain(&SignalChainRequest {
        freq_hz: req.freq_hz,
        mode: &req.mode,
        direction: req.direction,
        desired_tx_power_w: req.desired_tx_power_w,
        dummy_load_engaged: req
            .dummy_load_engaged
            .unwrap_or(g.config.radio.dummy_load_engaged),
        sdr,
        antenna: ant,
        amplifier: amp,
        filter: flt,
        lna,
    });
    Ok(Json(json!(plan)))
}

async fn post_self_test(State(state): State<DaemonState>) -> Json<Value> {
    let report = state.run_self_test().await;
    Json(json!(report))
}

fn build_tx_request(
    req: &TransmitApiRequest,
    cfg: &OurSystemConfig,
    enforce_hf_sim: bool,
) -> TransmitRequest {
    TransmitRequest {
        center_hz: req.freq_hz.unwrap_or(cfg.radio.center_hz),
        occupied_bw_hz: req.occupied_bw_hz.unwrap_or(12_500.0),
        mode: req
            .mode
            .clone()
            .unwrap_or_else(|| format!("{:?}", cfg.radio.mode)),
        desired_power_w: req
            .desired_power_w
            .unwrap_or_else(|| cfg.radio.tx_power_limit_w.unwrap_or(0.01)),
        lo_freq_hz: req.lo_freq_hz,
        image_freq_hz: req.image_freq_hz,
        antenna_gain_dbi: req.antenna_gain_dbi.unwrap_or(2.15),
        duty_cycle: req.duty_cycle.unwrap_or(1.0),
        dummy_load_verified: req
            .dummy_load_verified
            .unwrap_or(cfg.radio.dummy_load_engaged),
        in_simulator: req.in_simulator.unwrap_or(true),
        enforce_hardfloor_in_simulator: req
            .enforce_hardfloor_in_simulator
            .unwrap_or(enforce_hf_sim),
        policy_mode: cfg.policy_mode,
        station_identifier: cfg.station_identifier.clone(),
        operator_power_ceiling_w: cfg.radio.tx_power_limit_w,
        typed_confirm_token: req.typed_confirm_token.clone(),
        lpf_missing_confirmed: req.lpf_missing_confirmed.unwrap_or(false),
        is_broadband_noise_or_sweep: req.is_broadband_noise_or_sweep.unwrap_or(false),
        silence_advisories: req.silence_advisories.unwrap_or(false),
    }
}

async fn post_transmit_preflight(
    State(state): State<DaemonState>,
    Json(req): Json<TransmitApiRequest>,
) -> Json<Value> {
    let g = state.inner.read().await;
    let tx_req = build_tx_request(&req, &g.config, g.enforce_hardfloor_in_sim);
    let sdr = g
        .data
        .profile_by_id(&g.config.radio.active_sdr)
        .unwrap_or(&g.data.profiles[0]);
    let amp = g
        .config
        .radio
        .active_amplifier
        .as_deref()
        .and_then(|id| g.data.profile_by_id(id));
    let flt = g
        .config
        .radio
        .active_filter
        .as_deref()
        .and_then(|id| g.data.profile_by_id(id));
    let verdict = g.transmit.preflight(&tx_req, sdr, amp, flt);
    Json(json!(verdict))
}

async fn post_transmit_key(
    State(state): State<DaemonState>,
    Json(req): Json<TransmitApiRequest>,
) -> Json<Value> {
    let mut g = state.inner.write().await;
    let tx_req = build_tx_request(&req, &g.config, g.enforce_hardfloor_in_sim);
    let sdr = g
        .data
        .profile_by_id(&g.config.radio.active_sdr)
        .cloned()
        .unwrap_or_else(|| g.data.profiles[0].clone());
    let amp = g
        .config
        .radio
        .active_amplifier
        .as_deref()
        .and_then(|id| g.data.profile_by_id(id))
        .cloned();
    let flt = g
        .config
        .radio
        .active_filter
        .as_deref()
        .and_then(|id| g.data.profile_by_id(id))
        .cloned();

    let safety_in = build_safety_inputs(&g);
    let verdict =
        g.transmit
            .evaluate_and_key(&tx_req, &sdr, amp.as_ref(), flt.as_ref(), &safety_in);

    if verdict.tx_active {
        let lpf_engaged = flt.as_ref().map(|f| f.can_tx.unwrap_or(false)).unwrap_or(false);
        let lpf_cutoff = flt.as_ref().map(|f| f.max_hz);
        g.sim_hal.set_tx_active(true).ok();
        g.sim_hal.engine_mut().set_virtual_tx(Some(VirtualTxEmission {
            freq_hz: tx_req.center_hz,
            power_w: tx_req.desired_power_w,
            mode: tx_req.mode,
            lpf_engaged,
            lpf_cutoff_hz: lpf_cutoff,
            active: true,
        }));
    } else {
        g.sim_hal.set_tx_active(false).ok();
        g.sim_hal.engine_mut().set_virtual_tx(None);
    }

    Json(json!(verdict))
}

async fn post_transmit_unkey(State(state): State<DaemonState>) -> Json<Value> {
    let mut g = state.inner.write().await;
    let safety_in = build_safety_inputs(&g);
    let out = g.transmit.unkey(&safety_in);
    g.sim_hal.set_tx_active(false).ok();
    g.sim_hal.engine_mut().set_virtual_tx(None);
    Json(json!({
        "ok": true,
        "tx_active": false,
        "safety_state": g.transmit.safety_state(),
        "safety_outputs": out,
    }))
}

async fn get_transmit_log(State(state): State<DaemonState>) -> Json<Value> {
    let g = state.inner.read().await;
    Json(json!({ "entries": g.transmit.audit_log() }))
}

async fn get_safety_state(State(state): State<DaemonState>) -> Json<Value> {
    let g = state.inner.read().await;
    let safety_in = build_safety_inputs(&g);
    let out = g
        .transmit
        .safety_controller()
        .evaluate_with_halted_firmware(&safety_in);
    Json(json!({
        "state": g.transmit.safety_state(),
        "outputs": out,
        "thresholds": g.transmit.safety_controller().thresholds(),
        "arm_switch_on": g.arm_switch_on,
        "faults": g.sim_hal.engine().faults(),
    }))
}

async fn post_safety_arm(
    State(state): State<DaemonState>,
    Json(req): Json<SafetyArmRequest>,
) -> Json<Value> {
    let mut g = state.inner.write().await;
    g.arm_switch_on = req.armed.unwrap_or(!g.arm_switch_on);
    let safety_in = build_safety_inputs(&g);
    let out = g.transmit.step_safety(&safety_in);
    if !g.arm_switch_on {
        g.sim_hal.set_tx_active(false).ok();
        g.sim_hal.engine_mut().set_virtual_tx(None);
    }
    Json(json!({
        "ok": true,
        "arm_switch_on": g.arm_switch_on,
        "state": g.transmit.safety_state(),
        "outputs": out,
    }))
}

async fn post_safety_reset(
    State(state): State<DaemonState>,
    Json(req): Json<SafetyResetRequest>,
) -> Json<Value> {
    let mut g = state.inner.write().await;
    if req.clear_sim_faults {
        let mut f = g.sim_hal.engine().faults().clone();
        f.swr_spike = false;
        f.interlock_open = false;
        f.heartbeat_loss = false;
        f.thermal_throttle = false;
        f.low_battery = false;
        g.sim_hal.engine_mut().set_faults(f);
    }
    g.arm_switch_on = false;
    g.sim_hal.set_tx_active(false).ok();
    g.sim_hal.engine_mut().set_virtual_tx(None);

    let safety_in = build_safety_inputs(&g);
    let out = g.transmit.reset_safety_fault(&safety_in);
    let cleared = !matches!(
        g.transmit.safety_state(),
        our_safety::SafetyState::LatchedFault(_)
    );
    Json(json!({
        "ok": true,
        "reset_cleared": cleared,
        "state": g.transmit.safety_state(),
        "outputs": out,
    }))
}

fn parse_radio_mode(mode: &str) -> RadioMode {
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
