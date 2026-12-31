use our_contracts::{from_yaml_str, workspace_data_dir, HardwareProfile, SimScenario};
use our_dsp::{write_sigmf, SigMfCapture, SigMfGlobal, SigMfMeta};
use our_hal::{
    AmplifierLinkHal, FileHal, NetworkHal, NetworkProtocol, RadioHal, RigHamlibHal, SerialLoRaHal,
    SimHal,
};
#[cfg(feature = "soapysdr")]
use our_hal::SoapyBridgeHal;
use our_sim::OurSimEngine;
use std::fs;
use std::io::{Read, Write};
use std::net::TcpListener;
use std::thread;

fn data_path() -> std::path::PathBuf {
    workspace_data_dir(env!("CARGO_MANIFEST_DIR"))
}

fn load_profile(name: &str) -> HardwareProfile {
    let raw = fs::read_to_string(data_path().join("profiles").join(name)).expect("profile exists");
    from_yaml_str(&raw).expect("profile parses")
}

#[test]
fn sim_hal_tunes_streams_and_reports_telemetry() {
    let raw = fs::read_to_string(data_path().join("scenarios").join("fm_city_broadcast.yaml"))
        .expect("scenario exists");
    let scen: SimScenario = from_yaml_str(&raw).expect("scenario parses");
    let mut hal = SimHal::new("sim_v4".into(), OurSimEngine::new(scen));
    hal.tune(100_100_000.0).expect("tune");
    hal.set_sample_rate(2_400_000.0).expect("sr");
    let iq = hal.read_iq(1024).expect("read iq");
    assert_eq!(iq.len(), 1024);
    assert_eq!(hal.telemetry().center_hz, 100_100_000.0);
}

#[test]
fn file_hal_replays_sigmf_with_loop() {
    let temp_dir = tempfile::tempdir().expect("tempdir");
    let meta = SigMfMeta {
        global: SigMfGlobal {
            datatype: "cf32_le".into(),
            sample_rate: 48_000.0,
            version: "1.0.0".into(),
            description: "HAL test".into(),
            author: "test".into(),
        },
        captures: vec![SigMfCapture {
            sample_start: 0,
            frequency: 14_074_000.0,
            datetime: "2026-11-28T00:00:00Z".into(),
        }],
        annotations: vec![],
    };
    let samples = vec![[0.1, 0.2], [0.3, 0.4]];
    let (meta_path, _) = write_sigmf(temp_dir.path(), "clip", &meta, &samples).expect("write sigmf");

    let mut fhal = FileHal::from_sigmf(meta_path, true).expect("file hal");
    let iq = fhal.read_iq(5).expect("looping read");
    assert_eq!(
        iq,
        vec![[0.1, 0.2], [0.3, 0.4], [0.1, 0.2], [0.3, 0.4], [0.1, 0.2]]
    );
    assert!(fhal.set_tx_active(true).is_err());
}

#[test]
fn network_hal_and_hamlib_tcp_loopback() {
    // Spawn mock rtl_tcp server verifying handshake and tune/gain/ppm/bias_tee commands
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind rtl_tcp mock");
    let addr = listener.local_addr().expect("addr");
    let handle = thread::spawn(move || {
        let (mut stream, _) = listener.accept().expect("accept");
        let hdr = *b"RTL0\x00\x00\x00\x05\x00\x00\x00\x1d";
        stream.write_all(&hdr).expect("send hdr");
        let mut cmds = [[0u8; 5]; 6];
        for slot in &mut cmds {
            stream.read_exact(slot).expect("read rtl_tcp cmd");
        }
        assert_eq!(cmds[0][0], 0x09); // direct sampling
        assert_eq!(cmds[1][0], 0x01); // tune freq
        assert_eq!(cmds[2][0], 0x03); // manual gain mode
        assert_eq!(cmds[3][0], 0x04); // gain tenths dB
        assert_eq!(cmds[4][0], 0x05); // clock ppm
        assert_eq!(cmds[5][0], 0x0E); // bias tee
        stream.write_all(&[255, 0, 127, 127]).expect("send iq");
    });

    let localhost_ep = format!("localhost:{}", addr.port());
    let mut nhal = NetworkHal::new(localhost_ep, NetworkProtocol::RtlTcp);
    nhal.connect().expect("connect rtl_tcp via hostname");
    assert!(nhal.tune(5_000_000_000.0).is_err());
    nhal.tune(144_390_000.0).expect("tune rtl_tcp");
    nhal.set_gain(32.5).expect("gain");
    nhal.set_clock_ppm(2.0).expect("ppm");
    nhal.set_bias_tee(true).expect("bias tee");
    let iq = nhal.read_iq(2).expect("read rtl_tcp iq");
    assert_eq!(iq.len(), 2);
    assert!(nhal.telemetry().bias_tee);
    handle.join().expect("join");

    // Hamlib command formatting & loopback
    assert_eq!(RigHamlibHal::format_rigctl_freq(14_074_000.0), "F 14074000\n");
    assert_eq!(RigHamlibHal::format_rigctl_ptt(true), "T 1\n");
}

#[test]
fn lora_amplifier_link_and_soapy_bridge_validate_profiles() {
    let lora_prof = load_profile("sx1262_lora.yaml");
    let mut lora = SerialLoRaHal::new(lora_prof);
    assert!(lora.tune(915_000_000.0).is_ok());
    assert!(lora.tune(50_000_000.0).is_err());
    lora.queue_packet(b"CQ TEST");
    assert_eq!(lora.queued_packets(), 1);

    let frame = AmplifierLinkHal::parse_telemetry_line("98.5,1.2,44.0,13.8,19.5,1,0,4")
        .expect("parse amp frame");
    assert!((frame.forward_w - 98.5).abs() < 0.01);
    assert!(frame.interlock_closed);
    assert!(!frame.dummy_load_route);
    assert_eq!(frame.band_bcd, 4);

    #[cfg(feature = "soapysdr")]
    {
        let v4 = load_profile("rtl_sdr_v4.yaml");
        let mut soapy = SoapyBridgeHal::from_profile(v4);
        assert!(soapy.tune(100_100_000.0).is_ok());
        assert!(soapy.read_iq(16).is_err());
        assert!(soapy.set_tx_active(true).is_err());
    }
}
