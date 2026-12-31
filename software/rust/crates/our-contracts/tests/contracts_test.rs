use our_contracts::{
    format_utc_iso, from_yaml_str, parse_yaml_to_json, to_yaml, workspace_data_dir, DataBundle,
    FirmwareManifest, FlashMethod, HardwareKind, HardwareProfile, OurSystemConfig, TargetArch,
};

#[test]
fn load_and_validate_entire_data_bundle() {
    let dir = workspace_data_dir(env!("CARGO_MANIFEST_DIR"));
    let bundle = DataBundle::load_from_dir(&dir).expect("data bundle must load and validate");
    assert_eq!(bundle.hardfloor.entries.len(), 55);
    assert_eq!(bundle.hardfloor.open_exclusions.len(), 2);
    assert_eq!(bundle.bandplan_us.entries.len(), 31);
    assert_eq!(bundle.profiles.len(), 21);
    assert_eq!(bundle.tasks.len(), 12);
    assert_eq!(bundle.scenarios.len(), 6);
    assert_eq!(bundle.packs.len(), 6);
    assert_eq!(
        bundle
            .profiles
            .iter()
            .filter(|p| p.kind == HardwareKind::Sdr)
            .count(),
        8
    );
    assert_eq!(
        bundle
            .profiles
            .iter()
            .filter(|p| p.kind == HardwareKind::Antenna)
            .count(),
        7
    );
    assert_eq!(
        bundle
            .profiles
            .iter()
            .filter(|p| p.kind == HardwareKind::Amplifier)
            .count(),
        3
    );
    assert_eq!(
        bundle
            .profiles
            .iter()
            .filter(|p| matches!(p.kind, HardwareKind::Filter | HardwareKind::Lna))
            .count(),
        3
    );
}

#[test]
fn yaml_roundtrip_default_config() {
    let dir = workspace_data_dir(env!("CARGO_MANIFEST_DIR"));
    let bundle = DataBundle::load_from_dir(&dir).expect("data bundle must load");
    let serialized = to_yaml(&bundle.default_config).expect("serialize config to yaml");
    let reparsed: OurSystemConfig = from_yaml_str(&serialized).expect("reparse serialized yaml");
    reparsed.validate().expect("reparsed config must validate");
    assert_eq!(reparsed.radio.center_hz, bundle.default_config.radio.center_hz);
    assert_eq!(reparsed.policy_mode, bundle.default_config.policy_mode);
}

fn sample_nested_yaml() -> &'static str {
    r#"
# Header comment
name: "Test"
enabled: true
empty_val: null
nums: [1, 2, 3.5]
obj: {a: "x", b: 42}
items:
  - id: "one"
    tags: ["alpha", "beta"]
  - id: "two"
    note: |
      line 1
      line 2
"#
}

fn sample_impossible_amp() -> HardwareProfile {
    HardwareProfile {
        id: "bad_amp".into(),
        kind: HardwareKind::Amplifier,
        name: "Impossible Amp".into(),
        min_hz: 1_000_000.0,
        max_hz: 30_000_000.0,
        max_sample_rate_hz: None,
        can_tx: Some(true),
        full_duplex: None,
        max_rx_input_dbm: None,
        tx_power_max_w: Some(100.0),
        required_drive_dbm: Some(10.0),
        max_input_drive_dbm: Some(15.0),
        gain_db: Some(20.0),
        noise_figure_db: None,
        efficiency: Some(0.99),
        dc_input_w: Some(120.0),
        supply_voltage_v: Some(13.8),
        clock_ppm: None,
        bias_tee_v: None,
        connector: "SO-239".into(),
        expected_swr: None,
        power_rating_w: Some(100.0),
        datasheet_source: "Test Spec".into(),
    }
}

fn sample_firmware_manifest() -> FirmwareManifest {
    FirmwareManifest {
        variant: "full".into(),
        target_arch: TargetArch::X86_64,
        version: "0.1.0".into(),
        sha256: "a".repeat(64),
        size_bytes: 1024,
        rollback_capable: true,
        flash_method: FlashMethod::PiTrybootAb,
    }
}

fn build_deeply_nested_yaml(depth_count: usize) -> String {
    let mut deeply_nested = String::new();
    for depth in 0..depth_count {
        deeply_nested.push_str(&"  ".repeat(depth));
        deeply_nested.push_str("k:\n");
    }
    deeply_nested
}

#[test]
fn yaml_parser_supports_nested_features_and_rejects_tabs() {
    let v = parse_yaml_to_json(sample_nested_yaml()).expect("parse sample yaml");
    assert_eq!(v["enabled"], true);
    assert_eq!(v["nums"][2], 3.5);
    assert_eq!(v["obj"]["b"], 42);
    assert_eq!(v["items"][0]["tags"][1], "beta");
    assert_eq!(v["items"][1]["note"], "line 1\nline 2");

    let bad = "\tindented: true";
    assert!(parse_yaml_to_json(bad).is_err());
}

#[test]
fn hardware_profile_rejects_impossible_efficiency_and_conservation_violation() {
    let bad_eff = sample_impossible_amp();
    assert!(bad_eff.validate().is_err());

    let over_unity = HardwareProfile {
        efficiency: Some(0.50),
        dc_input_w: Some(100.0),
        tx_power_max_w: Some(60.0),
        ..bad_eff
    };
    assert!(over_unity.validate().is_err());
}

#[test]
fn firmware_manifest_validation_checks_sha256_and_size() {
    let valid = sample_firmware_manifest();
    assert!(valid.validate().is_ok());

    let bad_hash = FirmwareManifest {
        sha256: "NOT_HEX".into(),
        ..valid
    };
    assert!(bad_hash.validate().is_err());
}

#[test]
fn utc_iso_formatter_epoch_and_known_date() {
    let epoch_iso = format_utc_iso(0);
    assert!(epoch_iso.ends_with('Z'));
    assert_eq!(epoch_iso, "1970-01-01T00:00:00Z");
    assert_eq!(format_utc_iso(1_700_000_000), "2023-11-14T22:13:20Z");
}

#[test]
fn yaml_enforces_depth_limit_and_roundtrips_cr_and_special_keys() {
    let deeply_nested = build_deeply_nested_yaml(80);
    assert!(parse_yaml_to_json(&deeply_nested).is_err());

    let mut special = serde_json::Map::new();
    special.insert(
        "key: with # special".to_string(),
        serde_json::Value::String("line1\r\nline2".to_string()),
    );
    let encoded = to_yaml(&serde_json::Value::Object(special)).expect("encode special yaml");
    let decoded = parse_yaml_to_json(&encoded).expect("decode special yaml");
    assert_eq!(decoded["key: with # special"], "line1\r\nline2");
}
