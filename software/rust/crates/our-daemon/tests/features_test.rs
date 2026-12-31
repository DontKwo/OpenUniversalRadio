use our_contracts::{workspace_data_dir, PolicyMode};
use our_daemon::rtl_tcp_server::spawn_rtl_tcp_server;
use our_daemon::DaemonState;
use our_planner::compute_drive_ladder;
use our_safety::SafetyInputs;
use our_transmit::{TransmitRequest, TransmitService};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;

#[tokio::test]
async fn rtl_tcp_server_streams_iq_and_honors_commands() {
    let data_root = workspace_data_dir(env!("CARGO_MANIFEST_DIR"));
    let rec_dir = tempfile::tempdir().expect("rec");
    let state = DaemonState::initialize(
        &data_root,
        data_root.join("../software/ui/dist"),
        rec_dir.path().to_path_buf(),
        None,
    )
    .expect("init");

    let tcp_addr = spawn_rtl_tcp_server(state.clone(), "127.0.0.1:0")
        .await
        .expect("spawn rtl_tcp server");

    let mut client = TcpStream::connect(tcp_addr).await.expect("connect rtl_tcp");
    let mut hdr = [0u8; 12];
    client.read_exact(&mut hdr).await.expect("read header");
    assert_eq!(&hdr[0..4], b"RTL0");

    let mut cmd_freq = [0u8; 5];
    cmd_freq[0] = 0x01;
    cmd_freq[1..5].copy_from_slice(&144_390_000_u32.to_be_bytes());
    client.write_all(&cmd_freq).await.expect("write freq");

    let mut cmd_sr = [0u8; 5];
    cmd_sr[0] = 0x02;
    cmd_sr[1..5].copy_from_slice(&2_048_000_u32.to_be_bytes());
    client.write_all(&cmd_sr).await.expect("write sr");

    let mut cmd_gain = [0u8; 5];
    cmd_gain[0] = 0x04;
    cmd_gain[1..5].copy_from_slice(&300_u32.to_be_bytes());
    client.write_all(&cmd_gain).await.expect("write gain");

    let mut iq_bytes = vec![0u8; 4096];
    client.read_exact(&mut iq_bytes).await.expect("read cu8 IQ stream");
    assert!(iq_bytes.iter().any(|&b| b != 0));

    tokio::time::sleep(std::time::Duration::from_millis(50)).await;
    let center = state.inner.read().await.config.radio.center_hz;
    assert_eq!(center, 144_390_000.0);

    // Verify outside_amplifier_range when amp covers HF (1.8-30 MHz) and TX is 146.52 MHz
    let g = state.inner.read().await;
    let sdr = g.data.profile_by_id("hackrf_pro").unwrap();
    let hf_amp = g.data.profile_by_id("amp_p2_hf_100w").unwrap();
    let dl = compute_drive_ladder(146_520_000.0, 10.0, sdr, Some(hf_amp), None);
    assert!(!dl.feasible);
    assert!(dl.outside_amplifier_range);

    // Verify callsign & licence class gate outside simulator
    let mut svc = TransmitService::new(g.data.hardfloor.clone(), g.data.bandplan_us.clone());
    svc.set_operator_licence(Some("unlicensed".to_string()));
    let safety = SafetyInputs {
        arm_switch_on: true,
        ..Default::default()
    };
    let req = TransmitRequest {
        center_hz: 14_060_000.0,
        occupied_bw_hz: 500.0,
        mode: "CW".to_string(),
        desired_power_w: 5.0,
        lo_freq_hz: None,
        image_freq_hz: None,
        antenna_gain_dbi: 2.15,
        duty_cycle: 1.0,
        dummy_load_verified: false,
        in_simulator: false,
        enforce_hardfloor_in_simulator: false,
        policy_mode: PolicyMode::Strict,
        station_identifier: "W1AW".to_string(),
        operator_power_ceiling_w: None,
        typed_confirm_token: None,
        lpf_missing_confirmed: true,
        is_broadband_noise_or_sweep: false,
        silence_advisories: false,
    };
    let lpf = g.data.profile_by_id("flt_hf_vhf_lpf_bank").unwrap();
    let v_unlic = svc.evaluate_and_key(&req, sdr, None, Some(lpf), &safety);
    assert!(!v_unlic.allowed);
    assert_eq!(v_unlic.blocked_by.as_deref(), Some("licence_class_required"));
}
