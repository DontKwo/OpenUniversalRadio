use crate::routes_ops::{
    delete_recording_handler, get_bandplans, get_firmware_catalog, get_hal_status,
    get_library_recordings, get_packs, get_recording_data, get_recording_meta, get_sim_scenarios,
    post_decoder_ingest, post_firmware_flash_dryrun, post_hal_connect, post_hal_disconnect,
    post_library_rewind_save, post_recording_decode_adsb, post_recording_replay, post_sim_antenna,
    post_sim_fault, post_tool_link_budget, post_tool_power_budget, post_tool_rf_exposure,
    post_workbench_generate, static_ui_fallback,
};
use crate::state::{apply_config_update, build_safety_inputs, AppInner, DaemonState};
use crate::ws::ws_stream_handler;
use axum::extract::{Path as AxumPath, State};
use axum::http::{HeaderValue, Method, StatusCode};
use axum::routing::{delete, get, post};
use axum::{Json, Router};
use our_contracts::{from_yaml_str, to_yaml, utc_now_iso, OurSystemConfig, RadioMode, TaskDirection};
use our_hal::RadioHal;
use our_planner::{plan_signal_chain, score_tasks, SignalChainRequest};
use our_sim::VirtualTxEmission;
use our_transmit::TransmitRequest;
use serde::Deserialize;
use serde_json::{json, Value};
use tower_http::cors::{AllowOrigin, CorsLayer};

fn extract_origin_host(origin: &str) -> Option<String> {
    let trimmed = origin.trim();
    let (_scheme, rest) = trimmed.split_once("://")?;
    let host_port = rest.split('/').next().unwrap_or("");
    let host = if host_port.starts_with('[') {
        host_port
            .split(']')
            .next()
            .map(|host_part| format!("{}]", host_part))
            .unwrap_or_default()
    } else {
        host_port.split(':').next().unwrap_or("").to_string()
    };
    if host.is_empty() {
        None
    } else {
        Some(host.to_ascii_lowercase())
    }
}

fn extract_header_host(host_header: &str) -> String {
    let trimmed = host_header.trim();
    if trimmed.starts_with('[') {
        trimmed
            .split(']')
            .next()
            .map(|host_part| format!("{}]", host_part).to_ascii_lowercase())
            .unwrap_or_default()
    } else {
        trimmed
            .split(':')
            .next()
            .unwrap_or("")
            .to_ascii_lowercase()
    }
}

pub fn is_allowed_loopback_origin(origin: &str) -> bool {
    let Some(host) = extract_origin_host(origin) else {
        return false;
    };
    matches!(host.as_str(), "127.0.0.1" | "localhost" | "[::1]")
}

fn is_private_or_local_host(host: &str) -> bool {
    if matches!(host, "127.0.0.1" | "localhost" | "[::1]") || host.ends_with(".local") {
        return true;
    }
    let bare = host.trim_start_matches('[').trim_end_matches(']');
    if let Ok(ip_addr) = bare.parse::<std::net::IpAddr>() {
        return match ip_addr {
            std::net::IpAddr::V4(ipv4_addr) => {
                let octets = ipv4_addr.octets();
                ipv4_addr.is_loopback()
                    || ipv4_addr.is_private()
                    || ipv4_addr.is_link_local()
                    || (octets[0] == 100 && (64..=127).contains(&octets[1]))
            }
            std::net::IpAddr::V6(ipv6_addr) => {
                ipv6_addr.is_loopback()
                    || ((ipv6_addr.segments()[0] & 0xfe00) == 0xfc00)
                    || ((ipv6_addr.segments()[0] & 0xffc0) == 0xfe80)
            }
        };
    }
    false
}

// Rejects requests whose Host is not loopback, private-network or .local (DNS rebinding guard).
async fn host_guard(req: axum::extract::Request, next: axum::middleware::Next) -> axum::response::Response {
    let header_host = req.headers().get(axum::http::header::HOST).and_then(|v| v.to_str().ok()).map(extract_header_host);
    let uri_host = req.uri().host().map(str::to_string);
    let host_ok = header_host.or(uri_host).map(|h| is_private_or_local_host(&h)).unwrap_or(false);
    if host_ok {
        next.run(req).await
    } else {
        axum::response::IntoResponse::into_response((StatusCode::FORBIDDEN, "host not allowed"))
    }
}

pub fn is_allowed_ws_origin(origin: &str, host_header: Option<&str>) -> bool {
    if is_allowed_loopback_origin(origin) {
        return true;
    }
    let Some(origin_host) = extract_origin_host(origin) else {
        return false;
    };
    let Some(req_host) = host_header.map(extract_header_host) else {
        return false;
    };
    !req_host.is_empty() && origin_host == req_host && is_private_or_local_host(&origin_host)
}

pub fn detect_lan_ipv4_addrs() -> Vec<String> {
    let mut found: Vec<String> = Vec::new();
    let probe_addr = std::net::SocketAddr::from(([192, 0, 2, 1], 80));
    if let Ok(sock) = std::net::UdpSocket::bind((std::net::Ipv4Addr::UNSPECIFIED, 0)) {
        if sock.connect(probe_addr).is_ok() {
            if let Ok(local) = sock.local_addr() {
                let ip_str = local.ip().to_string();
                if !local.ip().is_loopback() && !local.ip().is_unspecified() && !found.contains(&ip_str) {
                    found.push(ip_str);
                }
            }
        }
    }
    found
}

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
pub struct TuneApiRequest {
    #[serde(alias = "center_hz")]
    pub freq_hz: Option<f64>,
    pub mode: Option<String>,
    pub bandwidth_hz: Option<f64>,
    pub sample_rate_hz: Option<f64>,
    pub squelch_db: Option<f64>,
}

#[derive(Debug, Deserialize, Default)]
#[serde(deny_unknown_fields)]
pub struct TransmitApiRequest {
    #[serde(alias = "center_hz")]
    pub freq_hz: Option<f64>,
    #[serde(alias = "bandwidth_hz")]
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
    #[serde(alias = "station_id")]
    pub station_identifier: Option<String>,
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
        .route("/radio/tune", post(post_radio_tune))
        .route("/hal", get(get_hal_status))
        .route("/hal/connect", post(post_hal_connect))
        .route("/hal/disconnect", post(post_hal_disconnect))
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
        .route("/library/recordings/{stem}/meta", get(get_recording_meta))
        .route("/library/recordings/{stem}/data", get(get_recording_data))
        .route("/library/recordings/{stem}", delete(delete_recording_handler))
        .route("/library/recordings/{stem}/replay", post(post_recording_replay))
        .route("/library/recordings/{stem}/decode-adsb", post(post_recording_decode_adsb))
        .route("/bandplans", get(get_bandplans))
        .route("/decoders/ingest", post(post_decoder_ingest))
        .route("/ws/stream", get(ws_stream_handler));

    let cors = CorsLayer::new()
        .allow_origin(AllowOrigin::predicate(|origin: &HeaderValue, _parts| {
            origin
                .to_str()
                .map(is_allowed_loopback_origin)
                .unwrap_or(false)
        }))
        .allow_methods([Method::GET, Method::POST, Method::PUT, Method::DELETE, Method::OPTIONS])
        .allow_headers(tower_http::cors::Any);

    Router::new()
        .nest("/api/v1", api)
        .route("/ws/stream", get(ws_stream_handler))
        .fallback(static_ui_fallback)
        .layer(cors)
        .layer(axum::middleware::from_fn(host_guard))
        .with_state(state)
}

async fn get_health(State(state): State<DaemonState>) -> Json<Value> {
    let state_guard = state.inner.read().await;
    Json(json!({
        "ok": true,
        "service": "our-daemon",
        "version": env!("OUR_APP_VERSION"),
        "variant": state_guard.variant,
        "effective_variant": state_guard.transmit.effective_variant(),
        "hal_backend": state_guard.active_hal_backend(),
        "lan_ips": detect_lan_ipv4_addrs(),
        "timestamp": utc_now_iso(),
    }))
}

async fn get_status(State(state): State<DaemonState>) -> Json<Value> {
    let state_guard = state.inner.read().await;
    let safety_in = build_safety_inputs(&state_guard);
    let safety_out = state_guard.transmit.safety_controller().evaluate_with_halted_firmware(&safety_in);
    Json(json!({
        "config": state_guard.config,
        "hal": state_guard.active_hal_telemetry(),
        "hal_backend": state_guard.active_hal_backend(),
        "hal_endpoint": state_guard.active_hal_endpoint(),
        "hal_error": state_guard.hal_last_error,
        "sim": state_guard.sim_hal.engine().telemetry(),
        "faults": state_guard.sim_hal.engine().faults(),
        "safety_state": state_guard.transmit.safety_state(),
        "safety_outputs": safety_out,
        "arm_switch_on": state_guard.arm_switch_on,
        "tx_active": state_guard.transmit.is_tx_active(),
        "active_power_w": state_guard.transmit.active_power_w(),
        "active_freq_hz": state_guard.transmit.active_freq_hz(),
        "active_task_id": state_guard.active_task_id,
        "compile_variant": state_guard.transmit.effective_variant(),
        "simulation_banner": state_guard.is_simulator_active(),
        "timestamp": utc_now_iso(),
    }))
}

async fn get_config(State(state): State<DaemonState>) -> Json<Value> {
    let state_guard = state.inner.read().await;
    Json(json!({
        "config": state_guard.config,
        "raw_yaml": state_guard.config_yaml,
        "has_backup": true,
    }))
}

async fn put_config(
    State(state): State<DaemonState>,
    Json(req): Json<ConfigUpdateRequest>,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    let (new_cfg, raw_opt) = if let Some(raw) = req.raw_yaml {
        let parsed: OurSystemConfig = from_yaml_str(&raw).map_err(|err| {
            (
                StatusCode::BAD_REQUEST,
                Json(json!({ "ok": false, "error": err.to_string() })),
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

    let mut state_guard = state.inner.write().await;
    apply_config_update(&mut state_guard, new_cfg, raw_opt).map_err(|err| {
        (
            StatusCode::BAD_REQUEST,
            Json(json!({ "ok": false, "error": err })),
        )
    })?;

    Ok(Json(json!({
        "ok": true,
        "config": state_guard.config,
        "raw_yaml": state_guard.config_yaml,
    })))
}

async fn post_config_revert(
    State(state): State<DaemonState>,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    let mut state_guard = state.inner.write().await;
    let backup_cfg = state_guard.last_good_config.clone();
    let backup_yaml = state_guard.last_good_config_yaml.clone();
    apply_config_update(&mut state_guard, backup_cfg, Some(backup_yaml)).map_err(|err| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "ok": false, "error": err })),
        )
    })?;
    Ok(Json(json!({
        "ok": true,
        "config": state_guard.config,
        "raw_yaml": state_guard.config_yaml,
    })))
}

async fn post_radio_tune(
    State(state): State<DaemonState>,
    Json(req): Json<TuneApiRequest>,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    let mut state_guard = state.inner.write().await;
    let mut next_cfg = state_guard.config.clone();
    if let Some(hz) = req.freq_hz {
        if !hz.is_finite() || hz < 500.0 {
            return Err((
                StatusCode::BAD_REQUEST,
                Json(json!({ "ok": false, "error": "freq_hz must be a finite frequency >= 500 Hz" })),
            ));
        }
        next_cfg.radio.center_hz = hz;
    }
    if let Some(ref mode) = req.mode {
        next_cfg.radio.mode = parse_radio_mode(mode);
    }
    if let Some(bw) = req.bandwidth_hz {
        if !bw.is_finite() || bw < 10.0 {
            return Err((
                StatusCode::BAD_REQUEST,
                Json(json!({ "ok": false, "error": "bandwidth_hz must be finite and >= 10 Hz" })),
            ));
        }
        next_cfg.radio.bandwidth_hz = bw;
    }
    if let Some(sr) = req.sample_rate_hz {
        if !sr.is_finite() || sr < 8000.0 {
            return Err((
                StatusCode::BAD_REQUEST,
                Json(json!({ "ok": false, "error": "sample_rate_hz must be finite and >= 8000 Hz" })),
            ));
        }
        next_cfg.radio.sample_rate_hz = sr;
    }
    if let Some(sq) = req.squelch_db {
        if !sq.is_finite() {
            return Err((
                StatusCode::BAD_REQUEST,
                Json(json!({ "ok": false, "error": "squelch_db must be finite" })),
            ));
        }
        next_cfg.radio.squelch_db = sq;
    }

    apply_config_update(&mut state_guard, next_cfg, None).map_err(|err| {
        (
            StatusCode::BAD_REQUEST,
            Json(json!({ "ok": false, "error": err })),
        )
    })?;
    state_guard.latest_frame.center_hz = state_guard.config.radio.center_hz;
    state_guard.latest_frame.bandwidth_hz = state_guard.config.radio.bandwidth_hz;
    state_guard.latest_frame.sample_rate_hz = state_guard.config.radio.sample_rate_hz;
    state_guard.latest_frame.mode = state_guard.config.radio.mode;

    Ok(Json(json!({
        "ok": true,
        "radio": state_guard.config.radio,
        "config": state_guard.config,
        "raw_yaml": state_guard.config_yaml,
    })))
}

async fn get_tasks(State(state): State<DaemonState>) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    let state_guard = state.inner.read().await;
    let sdr = state_guard.data.profile_by_id(&state_guard.config.radio.active_sdr).ok_or_else(|| {
        (
            StatusCode::BAD_REQUEST,
            Json(json!({ "ok": false, "error": format!("unknown SDR '{}'", state_guard.config.radio.active_sdr) })),
        )
    })?;
    let ant = state_guard.data.profile_by_id(&state_guard.config.radio.active_antenna).ok_or_else(|| {
        (
            StatusCode::BAD_REQUEST,
            Json(json!({ "ok": false, "error": format!("unknown antenna '{}'", state_guard.config.radio.active_antenna) })),
        )
    })?;
    let flt = state_guard
        .config
        .radio
        .active_filter
        .as_deref()
        .and_then(|id| state_guard.data.profile_by_id(id));
    let scored = score_tasks(&state_guard.data.tasks, sdr, ant, flt, state_guard.config.radio.dummy_load_engaged);
    Ok(Json(json!({ "tasks": scored })))
}

fn scenario_id_for_task(task_id: &str) -> &'static str {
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

async fn post_task_activate(
    State(state): State<DaemonState>,
    AxumPath(id): AxumPath<String>,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    let mut state_guard = state.inner.write().await;
    let task = state_guard.data.task_by_id(&id).cloned().ok_or_else(|| {
        (
            StatusCode::NOT_FOUND,
            Json(json!({ "ok": false, "error": format!("task '{}' not found", id) })),
        )
    })?;

    let target_scen_id = scenario_id_for_task(&task.id);
    if state_guard.sim_hal.engine().scenario().id != target_scen_id {
        if let Some(scen) = state_guard.data.scenario_by_id(target_scen_id).cloned() {
            state_guard.sim_hal.engine_mut().set_scenario(scen);
        }
    }

    let mut next_cfg = state_guard.config.clone();
    next_cfg.radio.center_hz = task.center_hz;
    next_cfg.radio.bandwidth_hz = task.bandwidth_hz;
    next_cfg.radio.mode = parse_radio_mode(&task.mode);
    next_cfg.radio.active_filter = task.recommended_filter.clone();
    let next_yaml = to_yaml(&next_cfg).map_err(|err| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "ok": false, "error": err.to_string() })),
        )
    })?;
    apply_config_update(&mut state_guard, next_cfg, Some(next_yaml)).map_err(|err| {
        (
            StatusCode::BAD_REQUEST,
            Json(json!({ "ok": false, "error": err })),
        )
    })?;
    state_guard.active_task_id = Some(task.id.clone());

    let sdr = state_guard.data.profile_by_id(&state_guard.config.radio.active_sdr).ok_or_else(|| {
        (
            StatusCode::BAD_REQUEST,
            Json(json!({ "ok": false, "error": format!("unknown SDR '{}'", state_guard.config.radio.active_sdr) })),
        )
    })?;
    let ant = state_guard.data.profile_by_id(&state_guard.config.radio.active_antenna).ok_or_else(|| {
        (
            StatusCode::BAD_REQUEST,
            Json(json!({ "ok": false, "error": format!("unknown antenna '{}'", state_guard.config.radio.active_antenna) })),
        )
    })?;
    let flt = state_guard
        .config
        .radio
        .active_filter
        .as_deref()
        .and_then(|fid| state_guard.data.profile_by_id(fid));

    let plan = plan_signal_chain(&SignalChainRequest {
        freq_hz: task.center_hz,
        mode: &task.mode,
        direction: task.direction,
        desired_tx_power_w: if task.direction == TaskDirection::Rx {
            0.0
        } else {
            0.01
        },
        dummy_load_engaged: state_guard.config.radio.dummy_load_engaged,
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
        "config": state_guard.config,
    })))
}

async fn get_profiles(State(state): State<DaemonState>) -> Json<Value> {
    let state_guard = state.inner.read().await;
    Json(json!({ "profiles": state_guard.data.profiles }))
}

async fn post_plan(
    State(state): State<DaemonState>,
    Json(req): Json<PlanApiRequest>,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    let state_guard = state.inner.read().await;
    let sdr_id = req.sdr_id.as_deref().unwrap_or(&state_guard.config.radio.active_sdr);
    let ant_id = req
        .antenna_id
        .as_deref()
        .unwrap_or(&state_guard.config.radio.active_antenna);

    let sdr = state_guard.data.profile_by_id(sdr_id).ok_or_else(|| {
        (
            StatusCode::BAD_REQUEST,
            Json(json!({ "ok": false, "error": format!("unknown SDR '{}'", sdr_id) })),
        )
    })?;
    let ant = state_guard.data.profile_by_id(ant_id).ok_or_else(|| {
        (
            StatusCode::BAD_REQUEST,
            Json(json!({ "ok": false, "error": format!("unknown antenna '{}'", ant_id) })),
        )
    })?;

    let amp = req
        .amplifier_id
        .as_deref()
        .or(state_guard.config.radio.active_amplifier.as_deref())
        .and_then(|id| state_guard.data.profile_by_id(id));
    let flt = req
        .filter_id
        .as_deref()
        .or(state_guard.config.radio.active_filter.as_deref())
        .and_then(|id| state_guard.data.profile_by_id(id));
    let lna = req
        .lna_id
        .as_deref()
        .and_then(|id| state_guard.data.profile_by_id(id));

    let plan = plan_signal_chain(&SignalChainRequest {
        freq_hz: req.freq_hz,
        mode: &req.mode,
        direction: req.direction,
        desired_tx_power_w: req.desired_tx_power_w,
        dummy_load_engaged: req
            .dummy_load_engaged
            .unwrap_or(state_guard.config.radio.dummy_load_engaged),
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
    inner: &AppInner,
    for_preflight: bool,
) -> TransmitRequest {
    let cfg = &inner.config;
    let sim_active = inner.is_simulator_active();
    // Never let HTTP clients forge dummy_load_verified=true or disable simulator mode.
    let verified_dummy = cfg.radio.dummy_load_engaged && req.dummy_load_verified.unwrap_or(true);
    let enforce_hf_sim = if for_preflight {
        inner.enforce_hardfloor_in_sim || req.enforce_hardfloor_in_simulator.unwrap_or(false)
    } else {
        inner.enforce_hardfloor_in_sim
    };
    let station_id = req
        .station_identifier
        .as_deref()
        .map(str::trim)
        .filter(|raw_id| !raw_id.is_empty())
        .map(|raw_id| raw_id.to_string())
        .unwrap_or_else(|| cfg.station_identifier.clone());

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
        dummy_load_verified: verified_dummy,
        in_simulator: sim_active,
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

async fn post_transmit_preflight(
    State(state): State<DaemonState>,
    Json(req): Json<TransmitApiRequest>,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    let state_guard = state.inner.read().await;
    let tx_req = build_tx_request(&req, &state_guard, true);
    let sdr = state_guard.data.profile_by_id(&state_guard.config.radio.active_sdr).ok_or_else(|| {
        (
            StatusCode::BAD_REQUEST,
            Json(json!({ "ok": false, "error": format!("unknown active_sdr '{}'", state_guard.config.radio.active_sdr) })),
        )
    })?;
    let amp = state_guard
        .config
        .radio
        .active_amplifier
        .as_deref()
        .and_then(|id| state_guard.data.profile_by_id(id));
    let flt = state_guard
        .config
        .radio
        .active_filter
        .as_deref()
        .and_then(|id| state_guard.data.profile_by_id(id));
    let verdict = state_guard.transmit.preflight(&tx_req, sdr, amp, flt);
    Ok(Json(json!(verdict)))
}

async fn post_transmit_key(
    State(state): State<DaemonState>,
    Json(req): Json<TransmitApiRequest>,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    let mut state_guard = state.inner.write().await;
    let tx_req = build_tx_request(&req, &state_guard, false);
    let sdr = state_guard
        .data
        .profile_by_id(&state_guard.config.radio.active_sdr)
        .cloned()
        .ok_or_else(|| {
            (
                StatusCode::BAD_REQUEST,
                Json(json!({ "ok": false, "error": format!("unknown active_sdr '{}'", state_guard.config.radio.active_sdr) })),
            )
        })?;
    let amp = state_guard
        .config
        .radio
        .active_amplifier
        .as_deref()
        .and_then(|id| state_guard.data.profile_by_id(id))
        .cloned();
    let flt = state_guard
        .config
        .radio
        .active_filter
        .as_deref()
        .and_then(|id| state_guard.data.profile_by_id(id))
        .cloned();

    let safety_in = build_safety_inputs(&state_guard);
    let verdict =
        state_guard
            .transmit
            .evaluate_and_key(&tx_req, &sdr, amp.as_ref(), flt.as_ref(), &safety_in);

    if verdict.tx_active {
        let lpf_engaged = flt.as_ref().map(|flt_prof| flt_prof.can_tx.unwrap_or(false)).unwrap_or(false);
        let lpf_cutoff = flt.as_ref().map(|flt_prof| flt_prof.max_hz);
        state_guard.sim_hal.set_tx_active(true).ok();
        state_guard.sim_hal.engine_mut().set_virtual_tx(Some(VirtualTxEmission {
            freq_hz: tx_req.center_hz,
            power_w: tx_req.desired_power_w,
            mode: tx_req.mode,
            lpf_engaged,
            lpf_cutoff_hz: lpf_cutoff,
            active: true,
        }));
    } else {
        state_guard.unkey_active_hal();
    }

    Ok(Json(json!(verdict)))
}

async fn post_transmit_unkey(State(state): State<DaemonState>) -> Json<Value> {
    let mut state_guard = state.inner.write().await;
    let safety_in = build_safety_inputs(&state_guard);
    let out = state_guard.transmit.unkey(&safety_in);
    state_guard.unkey_active_hal();
    Json(json!({
        "ok": true,
        "tx_active": false,
        "safety_state": state_guard.transmit.safety_state(),
        "safety_outputs": out,
    }))
}

async fn get_transmit_log(State(state): State<DaemonState>) -> Json<Value> {
    let state_guard = state.inner.read().await;
    Json(json!({ "entries": state_guard.transmit.audit_log() }))
}

async fn get_safety_state(State(state): State<DaemonState>) -> Json<Value> {
    let state_guard = state.inner.read().await;
    let safety_in = build_safety_inputs(&state_guard);
    let out = state_guard
        .transmit
        .safety_controller()
        .evaluate_with_halted_firmware(&safety_in);
    Json(json!({
        "state": state_guard.transmit.safety_state(),
        "outputs": out,
        "thresholds": state_guard.transmit.safety_controller().thresholds(),
        "arm_switch_on": state_guard.arm_switch_on,
        "faults": state_guard.sim_hal.engine().faults(),
    }))
}

async fn post_safety_arm(
    State(state): State<DaemonState>,
    Json(req): Json<SafetyArmRequest>,
) -> Json<Value> {
    let mut state_guard = state.inner.write().await;
    state_guard.arm_switch_on = req.armed.unwrap_or(!state_guard.arm_switch_on);
    let safety_in = build_safety_inputs(&state_guard);
    let out = state_guard.transmit.step_safety(&safety_in);
    if !state_guard.arm_switch_on || !state_guard.transmit.is_tx_active() {
        state_guard.unkey_active_hal();
    }
    Json(json!({
        "ok": true,
        "arm_switch_on": state_guard.arm_switch_on,
        "state": state_guard.transmit.safety_state(),
        "outputs": out,
    }))
}

async fn post_safety_reset(
    State(state): State<DaemonState>,
    Json(req): Json<SafetyResetRequest>,
) -> Json<Value> {
    let mut state_guard = state.inner.write().await;
    if req.clear_sim_faults {
        let mut faults_cfg = state_guard.sim_hal.engine().faults().clone();
        faults_cfg.swr_spike = false;
        faults_cfg.interlock_open = false;
        faults_cfg.heartbeat_loss = false;
        faults_cfg.thermal_throttle = false;
        faults_cfg.low_battery = false;
        state_guard.sim_hal.engine_mut().set_faults(faults_cfg);
    }
    state_guard.arm_switch_on = false;
    state_guard.unkey_active_hal();

    let safety_in = build_safety_inputs(&state_guard);
    let out = state_guard.transmit.reset_safety_fault(&safety_in);
    let cleared = !matches!(
        state_guard.transmit.safety_state(),
        our_safety::SafetyState::LatchedFault(_)
    );
    Json(json!({
        "ok": true,
        "reset_cleared": cleared,
        "state": state_guard.transmit.safety_state(),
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
