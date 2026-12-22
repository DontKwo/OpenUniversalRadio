use our_wasm::WasmRadioSession;
use serde_json::Value;

#[test]
fn wasm_session_executes_real_sim_hardfloor_and_dsp_frames() {
    let mut session = WasmRadioSession::initialize().expect("embedded bundle loads");

    let health = session.dispatch("GET", "/api/v1/health", "{}").expect("health ok");
    assert_eq!(health["ok"], Value::Bool(true));

    let blocked = session
        .dispatch(
            "POST",
            "/api/v1/transmit/preflight",
            r#"{"freq_hz":121500000,"mode":"AM","occupied_bw_hz":12500,"desired_power_w":5,"dummy_load_verified":false}"#,
        )
        .expect("121.5 MHz preflight executes");
    assert_eq!(blocked["hardfloor"]["would_block"], Value::Bool(true));

    let nan_blocked = session
        .dispatch(
            "POST",
            "/api/v1/radio/tune",
            r#"{"freq_hz":100}"#,
        );
    assert!(nan_blocked.is_err());

    let frame = session.step_frame();
    let bins = frame["bins_dbfs"].as_array().expect("bins_dbfs array");
    assert_eq!(bins.len(), 1024);
    assert!(frame["audio_pcm_b64"].as_str().map_or(false, |s| !s.is_empty()));
}
