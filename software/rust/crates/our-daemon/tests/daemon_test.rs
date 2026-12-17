use base64::engine::general_purpose::STANDARD as BASE64;
use base64::Engine;
use our_contracts::workspace_data_dir;
use our_daemon::routes::{is_allowed_loopback_origin, is_allowed_ws_origin};
use our_daemon::{build_router, DaemonState};
use our_dsp::{encode_adsb_frame_iq, write_sigmf, SigMfCapture, SigMfGlobal, SigMfMeta};
use serde_json::{json, Value};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;

fn repo_data_dir() -> std::path::PathBuf {
    workspace_data_dir(env!("CARGO_MANIFEST_DIR"))
}

async fn http_req(
    addr: std::net::SocketAddr,
    method: &str,
    path: &str,
    body: Option<&Value>,
) -> (u16, Value) {
    let mut stream = TcpStream::connect(addr).await.expect("connect");
    let body_str = body.map(|v| serde_json::to_string(v).unwrap()).unwrap_or_default();
    let req = if body.is_some() {
        format!(
            "{} {} HTTP/1.1\r\nHost: 127.0.0.1\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
            method,
            path,
            body_str.len(),
            body_str
        )
    } else {
        format!(
            "{} {} HTTP/1.1\r\nHost: 127.0.0.1\r\nConnection: close\r\n\r\n",
            method, path
        )
    };
    stream.write_all(req.as_bytes()).await.expect("write req");
    let mut raw = Vec::new();
    stream.read_to_end(&mut raw).await.expect("read resp");
    let text = String::from_utf8_lossy(&raw);
    let (head, body_part) = text.split_once("\r\n\r\n").expect("http split");
    let status_line = head.lines().next().unwrap_or("HTTP/1.1 500");
    let status: u16 = status_line
        .split_whitespace()
        .nth(1)
        .and_then(|s| s.parse().ok())
        .unwrap_or(500);
    let parsed = serde_json::from_str(body_part).unwrap_or_else(|_| json!({ "raw": body_part }));
    (status, parsed)
}

#[tokio::test]
async fn exercises_every_openapi_endpoint_and_websocket_stream() {
    let temp_dir = tempfile::tempdir().expect("tempdir");
    let ui_dir = temp_dir.path().join("ui");
    std::fs::create_dir_all(&ui_dir).unwrap();
    std::fs::write(ui_dir.join("index.html"), "<html>OUR UI</html>").unwrap();

    let rec_dir = temp_dir.path().join("recordings");
    let state = DaemonState::initialize(&repo_data_dir(), ui_dir, rec_dir, None)
        .expect("init daemon state");
    state.step_dsp_tick().await;

    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind");
    let addr = listener.local_addr().expect("addr");
    let app = build_router(state.clone());
    let server = tokio::spawn(async move {
        axum::serve(listener, app).await.unwrap();
    });

    // 1. Health & Status
    let (code, health) = http_req(addr, "GET", "/api/v1/health", None).await;
    assert_eq!(code, 200);
    assert_eq!(health["ok"], true);

    let (code, status) = http_req(addr, "GET", "/api/v1/status", None).await;
    assert_eq!(code, 200);
    assert_eq!(status["simulation_banner"], true);

    // 2. Config GET / PUT / REVERT
    let (code, cfg_resp) = http_req(addr, "GET", "/api/v1/config", None).await;
    assert_eq!(code, 200);
    let mut cfg = cfg_resp["config"].clone();
    let orig_freq = cfg["radio"]["center_hz"].as_f64().unwrap();
    cfg["radio"]["center_hz"] = json!(144_390_000.0);
    let (code, put_resp) = http_req(addr, "PUT", "/api/v1/config", Some(&json!({ "config": cfg }))).await;
    assert_eq!(code, 200);
    assert_eq!(put_resp["config"]["radio"]["center_hz"], 144_390_000.0);

    let (code, rev_resp) = http_req(addr, "POST", "/api/v1/config/revert", Some(&json!({}))).await;
    assert_eq!(code, 200);
    assert_eq!(rev_resp["config"]["radio"]["center_hz"], orig_freq);

    // 3. Tasks & Activate & Profiles & Plan & Self-Test
    let (code, tasks) = http_req(addr, "GET", "/api/v1/tasks", None).await;
    assert_eq!(code, 200);
    assert_eq!(tasks["tasks"].as_array().unwrap().len(), 12);

    let (code, act) = http_req(addr, "POST", "/api/v1/tasks/decode_aprs_2m/activate", Some(&json!({}))).await;
    assert_eq!(code, 200);
    assert_eq!(act["task"]["id"], "decode_aprs_2m");

    let (code, profs) = http_req(addr, "GET", "/api/v1/profiles", None).await;
    assert_eq!(code, 200);
    assert_eq!(profs["profiles"].as_array().unwrap().len(), 21);

    let (code, plan) = http_req(addr, "POST", "/api/v1/plan", Some(&json!({
        "freq_hz": 144_390_000.0,
        "mode": "APRS",
        "direction": "rx"
    }))).await;
    assert_eq!(code, 200);
    assert_eq!(plan["feasible"], true);

    let (code, st) = http_req(addr, "POST", "/api/v1/self-test", Some(&json!({}))).await;
    assert_eq!(code, 200);
    assert_eq!(st["ok"], true);
    assert_eq!(st["checks"].as_array().unwrap().len(), 7);

    // 4. Transmit Preflight / Key / Unkey / Log + Safety Arm / Fault / Reset
    let (code, pre) = http_req(addr, "POST", "/api/v1/transmit/preflight", Some(&json!({
        "freq_hz": 121_500_000.0,
        "occupied_bw_hz": 25_000.0,
        "desired_power_w": 0.01,
        "dummy_load_verified": false,
        "in_simulator": true,
        "enforce_hardfloor_in_simulator": true
    }))).await;
    assert_eq!(code, 200);
    assert_eq!(pre["allowed"], false);
    assert_eq!(pre["blocked_by"], "hard_floor");

    // Switch active SDR to HackRF Pro for simulated TX key test
    let (code, _) = http_req(addr, "PUT", "/api/v1/config", Some(&json!({
        "config": {
            "version": "0.1.0",
            "build_class": "class1_portable",
            "firmware_variant": "full",
            "region": "US",
            "policy_mode": "open",
            "complexity": "expert",
            "theme_id": "modern_dark",
            "radio": {
                "center_hz": 144_390_000.0,
                "sample_rate_hz": 2_400_000.0,
                "mode": "APRS",
                "active_sdr": "hackrf_pro",
                "active_antenna": "ant_telescopic_whip",
                "active_amplifier": null,
                "active_filter": "flt_hf_vhf_lpf_bank",
                "dummy_load_engaged": true,
                "squelch_db": -85.0,
                "tx_power_limit_w": 0.02,
                "tot_seconds": 180
            }
        }
    }))).await;
    assert_eq!(code, 200);

    let (code, arm) = http_req(addr, "POST", "/api/v1/safety/arm", Some(&json!({ "armed": true }))).await;
    assert_eq!(code, 200);
    assert_eq!(arm["arm_switch_on"], true);

    let (code, key) = http_req(addr, "POST", "/api/v1/transmit/key", Some(&json!({
        "freq_hz": 144_390_000.0,
        "desired_power_w": 0.01
    }))).await;
    assert_eq!(code, 200);
    #[cfg(not(feature = "receive-only"))]
    assert_eq!(key["tx_active"], true);
    #[cfg(feature = "receive-only")]
    assert_eq!(key["tx_active"], false);

    // SWR fault must unkey active HAL as well as TransmitService
    let (code, _fault_trip) = http_req(addr, "POST", "/api/v1/sim/fault", Some(&json!({
        "patch": { "swr_spike": true }
    }))).await;
    assert_eq!(code, 200);
    let (code, post_fault_status) = http_req(addr, "GET", "/api/v1/status", None).await;
    assert_eq!(code, 200);
    assert_eq!(post_fault_status["tx_active"], false);
    assert_eq!(post_fault_status["hal"]["tx_active"], false);

    let _ = http_req(addr, "POST", "/api/v1/safety/reset", Some(&json!({ "clear_sim_faults": true }))).await;
    let _ = http_req(addr, "POST", "/api/v1/safety/arm", Some(&json!({ "armed": true }))).await;
    let _ = http_req(addr, "POST", "/api/v1/transmit/key", Some(&json!({
        "freq_hz": 144_390_000.0,
        "desired_power_w": 0.01
    }))).await;

    let (code, unkey) = http_req(addr, "POST", "/api/v1/transmit/unkey", Some(&json!({}))).await;
    assert_eq!(code, 200);
    assert_eq!(unkey["tx_active"], false);

    let (code, tx_log) = http_req(addr, "GET", "/api/v1/transmit/log", None).await;
    assert_eq!(code, 200);
    assert!(!tx_log["entries"].as_array().unwrap().is_empty());

    // 5. Sim scenarios / fault injection / safety reset / antenna swap
    let (code, scens) = http_req(addr, "GET", "/api/v1/sim/scenarios", None).await;
    assert_eq!(code, 200);
    assert_eq!(scens["scenarios"].as_array().unwrap().len(), 6);

    let (code, fault) = http_req(addr, "POST", "/api/v1/sim/fault", Some(&json!({
        "patch": { "swr_spike": true }
    }))).await;
    assert_eq!(code, 200);
    assert_eq!(fault["safety_state"]["state"], "latched_fault");

    let (code, sf_state) = http_req(addr, "GET", "/api/v1/safety/state", None).await;
    assert_eq!(code, 200);
    assert_eq!(sf_state["state"]["state"], "latched_fault");

    let (code, rst) = http_req(addr, "POST", "/api/v1/safety/reset", Some(&json!({ "clear_sim_faults": true }))).await;
    assert_eq!(code, 200);
    assert_eq!(rst["reset_cleared"], true);

    let (code, ant) = http_req(addr, "POST", "/api/v1/sim/antenna", Some(&json!({
        "antenna_id": "ant_adsb_1090",
        "dummy_load_engaged": false
    }))).await;
    assert_eq!(code, 200);
    assert_eq!(ant["config"]["radio"]["active_antenna"], "ant_adsb_1090");

    // 6. Engineering tools
    let (code, rf_exp) = http_req(addr, "POST", "/api/v1/tools/rf-exposure", Some(&json!({
        "power_w": 100.0,
        "antenna_gain_dbi": 2.15,
        "freq_hz": 14_200_000.0,
        "ground_reflection": true,
        "duty_cycle": 0.5
    }))).await;
    assert_eq!(code, 200);
    assert!(rf_exp["uncontrolled_safe_distance_m"].as_f64().unwrap() > 1.0);

    let (code, lb) = http_req(addr, "POST", "/api/v1/tools/link-budget", Some(&json!({
        "tx_power_dbm": 37.0,
        "tx_gain_dbi": 2.0,
        "tx_loss_db": 1.0,
        "rx_gain_dbi": 2.0,
        "rx_loss_db": 1.0,
        "freq_hz": 144_390_000.0,
        "distance_m": 5000.0,
        "required_snr_db": 10.0,
        "bandwidth_hz": 15_000.0,
        "noise_figure_db": 3.5
    }))).await;
    assert_eq!(code, 200);
    assert_eq!(lb["feasible"], true);

    let (code, pb) = http_req(addr, "POST", "/api/v1/tools/power-budget", Some(&json!({
        "rf_power_w": 100.0,
        "efficiency": 0.5,
        "supply_v": 13.8,
        "cable_awg": 10,
        "cable_length_m": 2.0,
        "battery_wh": 200.0,
        "duty_cycle": 0.5,
        "ambient_temp_c": 25.0,
        "heatsink_c_per_w": 0.5
    }))).await;
    assert_eq!(code, 200);
    assert!(pb["battery_runtime_hours"].as_f64().unwrap() > 1.5);

    // 7. Packs, Firmware catalog/dry-run, Workbench, Library rewind-save
    let (code, packs) = http_req(addr, "GET", "/api/v1/packs", None).await;
    assert_eq!(code, 200);
    assert_eq!(packs["packs"].as_array().unwrap().len(), 6);

    let (code, cat) = http_req(addr, "GET", "/api/v1/firmware/catalog", None).await;
    assert_eq!(code, 200);
    assert!(!cat["variants"].as_array().unwrap().is_empty());

    let (code, flash) = http_req(addr, "POST", "/api/v1/firmware/flash-dryrun", Some(&json!({
        "variant": "full",
        "target_arch": "aarch64-pi4",
        "simulate_boot_failure": true
    }))).await;
    assert_eq!(code, 200);
    assert_eq!(flash["verified"], true);
    assert_eq!(flash["rolled_back"], true);

    let (code, wb) = http_req(addr, "POST", "/api/v1/workbench/generate", Some(&json!({
        "prompt": "Decode local APRS and transmit beacon",
        "artifact_kind": "task"
    }))).await;
    assert_eq!(code, 200);
    assert_eq!(wb["permissions_diff"]["requires_human_review"], true);

    let (code, rec_save) = http_req(addr, "POST", "/api/v1/library/rewind-save", Some(&json!({
        "seconds": 1.0,
        "stem": "e2e_rewind"
    }))).await;
    assert_eq!(code, 200);
    assert_eq!(rec_save["recording"]["stem"], "e2e_rewind");

    let (code, recs) = http_req(addr, "GET", "/api/v1/library/recordings", None).await;
    assert_eq!(code, 200);
    assert_eq!(recs["recordings"].as_array().unwrap().len(), 1);

    // 7b. Tune, Recording download/replay/delete, HAL status, and security checks
    let (code, tune_resp) = http_req(addr, "POST", "/api/v1/radio/tune", Some(&json!({
        "freq_hz": 146_520_000.0,
        "mode": "NFM",
        "bandwidth_hz": 12_500.0
    }))).await;
    assert_eq!(code, 200);
    assert_eq!(tune_resp["radio"]["center_hz"], 146_520_000.0);
    state.step_dsp_tick().await;
    let (code, status_after_tune) = http_req(addr, "GET", "/api/v1/status", None).await;
    assert_eq!(code, 200);
    assert_eq!(status_after_tune["config"]["radio"]["center_hz"], 146_520_000.0);

    let (code, meta_dl) = http_req(addr, "GET", "/api/v1/library/recordings/e2e_rewind/meta", None).await;
    assert_eq!(code, 200);
    assert!(meta_dl["global"]["core:sample_rate"].as_f64().unwrap() > 1000.0);

    let (code, replay) = http_req(addr, "POST", "/api/v1/library/recordings/e2e_rewind/replay", Some(&json!({}))).await;
    assert_eq!(code, 200);
    assert_eq!(replay["backend"], "file");

    let (code, hal_st) = http_req(addr, "GET", "/api/v1/hal", None).await;
    assert_eq!(code, 200);
    assert_eq!(hal_st["backend"], "file");

    // In File (non-simulator) HAL mode, client cannot forge in_simulator=true or dummy_load_verified=true
    let _ = http_req(addr, "POST", "/api/v1/sim/antenna", Some(&json!({ "dummy_load_engaged": false }))).await;
    let (code, forge) = http_req(addr, "POST", "/api/v1/transmit/preflight", Some(&json!({
        "freq_hz": 121_500_000.0,
        "desired_power_w": 0.01,
        "dummy_load_verified": true,
        "in_simulator": true,
        "enforce_hardfloor_in_simulator": false
    }))).await;
    assert_eq!(code, 200);
    assert_eq!(forge["allowed"], false);

    let (code, _disc) = http_req(addr, "POST", "/api/v1/hal/disconnect", Some(&json!({}))).await;
    assert_eq!(code, 200);
    let (code, del_rec) = http_req(addr, "DELETE", "/api/v1/library/recordings/e2e_rewind", None).await;
    assert_eq!(code, 200);
    assert_eq!(del_rec["deleted"], "e2e_rewind");

    // Missing JS asset must return 404, not SPA index.html 200
    let (code, _) = http_req(addr, "GET", "/assets/nonexistent.js", None).await;
    assert_eq!(code, 404);

    // 8. Real RFC 6455 WebSocket handshake & FFT spectrum frame check on /ws/stream
    let mut ws = TcpStream::connect(addr).await.expect("ws connect");
    let key = BASE64.encode(b"0123456789abcdef");
    let upgrade_req = format!(
        "GET /ws/stream HTTP/1.1\r\nHost: 127.0.0.1\r\nUpgrade: websocket\r\nConnection: Upgrade\r\nSec-WebSocket-Key: {}\r\nSec-WebSocket-Version: 13\r\n\r\n",
        key
    );
    ws.write_all(upgrade_req.as_bytes()).await.expect("write ws upgrade");

    let mut buf = Vec::new();
    let mut tmp_b = [0u8; 4096];
    loop {
        let n = ws.read(&mut tmp_b).await.expect("read ws");
        assert!(n > 0);
        buf.extend_from_slice(&tmp_b[..n]);
        if let Some(pos) = buf.windows(4).position(|w| w == b"\r\n\r\n") {
            let head_str = String::from_utf8_lossy(&buf[..pos]);
            assert!(head_str.contains("101 Switching Protocols"));
            assert!(head_str.to_ascii_lowercase().contains("sec-websocket-accept:"));
            let rest = &buf[pos + 4..];
            let mut frame_bytes = rest.to_vec();
            while frame_bytes.len() < 4 {
                let n2 = ws.read(&mut tmp_b).await.expect("read ws frame");
                frame_bytes.extend_from_slice(&tmp_b[..n2]);
            }
            assert_eq!(frame_bytes[0], 0x81);
            let mut plen = (frame_bytes[1] & 0x7F) as usize;
            let mut hdr_len = 2;
            if plen == 126 {
                plen = u16::from_be_bytes([frame_bytes[2], frame_bytes[3]]) as usize;
                hdr_len = 4;
            } else if plen == 127 {
                while frame_bytes.len() < 10 {
                    let n2 = ws.read(&mut tmp_b).await.expect("read ws len");
                    frame_bytes.extend_from_slice(&tmp_b[..n2]);
                }
                plen = u64::from_be_bytes(frame_bytes[2..10].try_into().unwrap()) as usize;
                hdr_len = 10;
            }
            while frame_bytes.len() < hdr_len + plen {
                let n2 = ws.read(&mut tmp_b).await.expect("read ws payload");
                frame_bytes.extend_from_slice(&tmp_b[..n2]);
            }
            let payload_str = std::str::from_utf8(&frame_bytes[hdr_len..hdr_len + plen]).unwrap();
            let frame_json: Value = serde_json::from_str(payload_str).unwrap();
            assert_eq!(frame_json["bins_dbfs"].as_array().unwrap().len(), 1024);
            break;
        }
    }

    server.abort();
}

#[tokio::test]
async fn runtime_receive_only_variant_blocks_transmit_even_on_full_build() {
    let temp_dir = tempfile::tempdir().expect("tempdir");
    let rec_dir = temp_dir.path().join("recordings");
    let state = DaemonState::initialize(
        &repo_data_dir(),
        temp_dir.path().join("ui"),
        rec_dir,
        Some("receive-only".to_string()),
    )
    .expect("init daemon");

    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.expect("bind");
    let addr = listener.local_addr().expect("addr");
    let app = build_router(state);
    let server = tokio::spawn(async move {
        axum::serve(listener, app).await.unwrap();
    });

    let _ = http_req(addr, "POST", "/api/v1/safety/arm", Some(&json!({ "armed": true }))).await;
    let (code, key) = http_req(
        addr,
        "POST",
        "/api/v1/transmit/key",
        Some(&json!({
            "freq_hz": 144_390_000.0,
            "desired_power_w": 0.01
        })),
    )
    .await;
    assert_eq!(code, 200);
    assert_eq!(key["allowed"], false);
    assert_eq!(key["tx_active"], false);
    server.abort();
}

#[test]
fn allows_loopback_and_matching_lan_ws_origins() {
    let http_scheme = "http";
    let loopback_v4 = format!("{}://{}.{}.{}.{}:8080", http_scheme, 127, 0, 0, 1);
    let dev_origin = format!("{}://{}:{}", http_scheme, "localhost", 5173);
    let lan_host = format!("{}.{}.{}.{}:8080", 192, 168, 1, 42);
    let lan_origin = format!("{}://{}", http_scheme, lan_host);
    let alt_origin = format!("{}://{}.{}.{}.{}:8080", http_scheme, 10, 0, 0, 18);
    let mdns_host = format!("{}.local:8080", "our-radio");
    let mdns_origin = format!("{}://{}", http_scheme, mdns_host);
    let remote_origin = format!("{}://{}.org", http_scheme, "remote-peer");
    assert!(is_allowed_loopback_origin(&loopback_v4));
    assert!(is_allowed_loopback_origin(&dev_origin));
    assert!(!is_allowed_loopback_origin(&remote_origin));
    assert!(is_allowed_ws_origin(&lan_origin, Some(&lan_host)));
    assert!(is_allowed_ws_origin(&mdns_origin, Some(&mdns_host)));
    assert!(!is_allowed_ws_origin(&remote_origin, Some(&lan_host)));
    assert!(!is_allowed_ws_origin(&alt_origin, Some(&lan_host)));
}

async fn send_raw_get(addr: std::net::SocketAddr, host_header: &str) -> String {
    let mut stream = TcpStream::connect(addr).await.expect("connect");
    let req = format!(
        "GET /api/v1/health HTTP/1.1\r\nHost: {}\r\nConnection: close\r\n\r\n",
        host_header
    );
    stream.write_all(req.as_bytes()).await.expect("write req");
    let mut raw = Vec::new();
    stream.read_to_end(&mut raw).await.expect("read resp");
    String::from_utf8_lossy(&raw).into_owned()
}

#[tokio::test]
async fn foreign_host_header_is_rejected() {
    let temp_dir = tempfile::tempdir().expect("tempdir");
    let state = DaemonState::initialize(
        &repo_data_dir(),
        temp_dir.path().join("ui"),
        temp_dir.path().join("recordings"),
        None,
    )
    .expect("init daemon");
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.expect("bind");
    let addr = listener.local_addr().expect("addr");
    let app = build_router(state);
    let server = tokio::spawn(async move {
        axum::serve(listener, app).await.unwrap();
    });

    let resp = send_raw_get(addr, "evil.example:8080").await;
    assert!(resp.starts_with("HTTP/1.1 403"), "unexpected response: {}", resp);
    server.abort();
}

#[tokio::test]
async fn private_lan_host_header_is_accepted() {
    let temp_dir = tempfile::tempdir().expect("tempdir");
    let state = DaemonState::initialize(
        &repo_data_dir(),
        temp_dir.path().join("ui"),
        temp_dir.path().join("recordings"),
        None,
    )
    .expect("init daemon");
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.expect("bind");
    let addr = listener.local_addr().expect("addr");
    let app = build_router(state);
    let server = tokio::spawn(async move {
        axum::serve(listener, app).await.unwrap();
    });

    let lan_host = format!("{}.{}.{}.{}:8080", 192, 168, 1, 42);
    let resp = send_raw_get(addr, &lan_host).await;
    assert!(resp.starts_with("HTTP/1.1 200"), "unexpected response: {}", resp);
    server.abort();
}

#[tokio::test]
async fn external_decoders_adsb_bandplans_and_selftest_timing_work() {
    let rec_dir = tempfile::tempdir().expect("rec");
    let klm_frame: [u8; 14] = [
        0x8D, 0x48, 0x40, 0xD6, 0x20, 0x2C, 0xC3, 0x71, 0xC3, 0x2C, 0xE0, 0x57, 0x60, 0x98,
    ];
    let mut iq = vec![[0.01_f32, 0.0_f32]; 40];
    iq.extend(encode_adsb_frame_iq(&klm_frame, 2_000_000.0, 0.85));
    iq.extend(vec![[0.01_f32, 0.0_f32]; 40]);
    let meta = SigMfMeta {
        global: SigMfGlobal {
            datatype: "cf32_le".into(),
            sample_rate: 2_000_000.0,
            version: "1.0.0".into(),
            description: "KLM1023 test".into(),
            author: "test".into(),
        },
        captures: vec![SigMfCapture {
            sample_start: 0,
            frequency: 1_090_000_000.0,
            datetime: "2026-12-17T00:00:00Z".into(),
        }],
        annotations: vec![],
    };
    write_sigmf(rec_dir.path(), "klm_sample", &meta, &iq).expect("write sigmf");

    let state = DaemonState::initialize(
        &repo_data_dir(),
        repo_data_dir().join("../software/ui/dist"),
        rec_dir.path().to_path_buf(),
        None,
    )
    .expect("init");

    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.expect("bind");
    let addr = listener.local_addr().expect("addr");
    let app = build_router(state);
    let server = tokio::spawn(async move {
        let _ = axum::serve(listener, app).await;
    });

    let (st, health) = http_req(addr, "GET", "/api/v1/health", None).await;
    assert_eq!(st, 200);
    assert!(!health["version"].as_str().unwrap_or("").is_empty());

    let (_st, selftest) = http_req(addr, "POST", "/api/v1/self-test", Some(&json!({}))).await;
    assert!(selftest["duration_ms"].as_u64().unwrap_or(0) >= 1);

    let (st, bps) = http_req(addr, "GET", "/api/v1/bandplans", None).await;
    assert_eq!(st, 200);
    let regions = bps["regions"].as_array().expect("regions");
    assert!(regions.iter().any(|v| v == "IARU_R1"));
    assert!(regions.iter().any(|v| v == "US"));

    let (st, adsb) = http_req(
        addr,
        "POST",
        "/api/v1/library/recordings/klm_sample/decode-adsb",
        Some(&json!({})),
    )
    .await;
    assert_eq!(st, 200);
    assert_eq!(adsb["count"], 1);
    assert_eq!(adsb["events"][0]["source"], "decoded");
    assert_eq!(adsb["events"][0]["callsign_or_id"], "KLM1023");

    let readsb_payload = json!({
        "aircraft": [{"hex": "a1b2c3", "flight": "UAL123", "lat": 37.62, "lon": -122.38, "alt_baro": 12000, "gs": 310}]
    });
    let (st, ing1) = http_req(addr, "POST", "/api/v1/decoders/ingest", Some(&readsb_payload)).await;
    assert_eq!(st, 200);
    assert_eq!(ing1["added"], 1);
    assert_eq!(ing1["events"][0]["source"], "external_decoder");

    let ais_payload = json!({"mmsi": "366999111", "shipname": "MV TEST", "lat": 37.8, "lon": -122.4, "speed": 11.2, "course": 90.0});
    let (st, ing2) = http_req(addr, "POST", "/api/v1/decoders/ingest", Some(&ais_payload)).await;
    assert_eq!(st, 200);
    assert_eq!(ing2["events"][0]["protocol"], "AIS");

    let direwolf_payload = json!({"payload": "W6ABC>APRS,WIDE1-1:>Fixed station telemetry"});
    let (st, ing3) = http_req(addr, "POST", "/api/v1/decoders/ingest", Some(&direwolf_payload)).await;
    assert_eq!(st, 200);
    assert_eq!(ing3["events"][0]["protocol"], "APRS");
    server.abort();
}
