use our_contracts::{load_workspace_bundle, PolicyMode};
use our_safety::SafetyInputs;
use our_transmit::{
    link_budget, power_budget, rf_exposure_oet65, LinkBudgetInput, PowerBudgetInput,
    RfExposureInput, TransmitRequest, TransmitService,
};

fn base_tx_req(freq_hz: f64, power_w: f64) -> TransmitRequest {
    TransmitRequest {
        center_hz: freq_hz,
        occupied_bw_hz: 3_000.0,
        mode: "CW".into(),
        desired_power_w: power_w,
        lo_freq_hz: None,
        image_freq_hz: None,
        antenna_gain_dbi: 2.15,
        duty_cycle: 0.5,
        dummy_load_verified: false,
        in_simulator: false,
        enforce_hardfloor_in_simulator: false,
        policy_mode: PolicyMode::Open,
        station_identifier: "K1OUR".into(),
        operator_power_ceiling_w: None,
        typed_confirm_token: None,
        lpf_missing_confirmed: false,
        is_broadband_noise_or_sweep: false,
        silence_advisories: false,
    }
}

#[cfg(not(feature = "receive-only"))]
#[test]
fn hardfloor_strict_classroom_and_typed_confirm_gates_work() {
    let bundle = load_workspace_bundle(env!("CARGO_MANIFEST_DIR")).expect("workspace bundle loads");
    let mut svc = TransmitService::new(bundle.hardfloor.clone(), bundle.bandplan_us.clone());
    let hl2 = bundle.profile_by_id("hermes_lite_2").unwrap();
    let hackrf = bundle.profile_by_id("hackrf_pro").unwrap();
    let lpf = bundle.profile_by_id("flt_hf_vhf_lpf_bank").unwrap();
    let armed_safety = SafetyInputs {
        arm_switch_on: true,
        ..Default::default()
    };

    // 1. Hard Floor blocks 121.5 MHz on open antenna
    let hf_req = base_tx_req(121_500_000.0, 0.01);
    let v_hf = svc.evaluate_and_key(&hf_req, hackrf, None, None, &armed_safety);
    assert!(!v_hf.allowed);
    assert_eq!(v_hf.blocked_by.as_deref(), Some("hard_floor"));

    // 2. Classroom blocks outside simulator
    let class_req = TransmitRequest {
        policy_mode: PolicyMode::Classroom,
        ..base_tx_req(14_060_000.0, 1.0)
    };
    let v_cls = svc.evaluate_and_key(&class_req, hl2, None, Some(lpf), &armed_safety);
    assert!(!v_cls.allowed);
    assert_eq!(
        v_cls.blocked_by.as_deref(),
        Some("policy_classroom_sim_only")
    );

    // 3. Strict mode blocks FM broadcast (88-108 MHz), allows 20m amateur (14.060 MHz)
    let strict_fm = TransmitRequest {
        policy_mode: PolicyMode::Strict,
        lpf_missing_confirmed: true,
        ..base_tx_req(100_100_000.0, 0.01)
    };
    let v_strict_fm = svc.evaluate_and_key(&strict_fm, hackrf, None, None, &armed_safety);
    assert!(!v_strict_fm.allowed);
    assert_eq!(
        v_strict_fm.blocked_by.as_deref(),
        Some("policy_strict_bandplan")
    );

    let strict_20m = TransmitRequest {
        policy_mode: PolicyMode::Strict,
        ..base_tx_req(14_060_000.0, 2.0)
    };
    let v_strict_20m = svc.evaluate_and_key(&strict_20m, hl2, None, Some(lpf), &armed_safety);
    assert!(v_strict_20m.allowed && v_strict_20m.tx_active);

    // 4. Safety-of-life band (124.85 MHz airband) requires typed CONFIRM
    let air_req = TransmitRequest {
        lpf_missing_confirmed: true,
        ..base_tx_req(124_850_000.0, 0.01)
    };
    let v_air = svc.evaluate_and_key(&air_req, hackrf, None, None, &armed_safety);
    assert!(!v_air.allowed);
    assert_eq!(
        v_air.blocked_by.as_deref(),
        Some("typed_confirmation_required")
    );

    let air_confirmed = TransmitRequest {
        typed_confirm_token: Some("CONFIRM".into()),
        ..air_req
    };
    let v_air_ok = svc.evaluate_and_key(&air_confirmed, hackrf, None, None, &armed_safety);
    assert!(v_air_ok.allowed);
    assert!(svc.audit_log().len() >= 5);
}

#[cfg(not(feature = "receive-only"))]
#[test]
fn above_p0_requires_armed_safety_controller_and_interlock() {
    let bundle = load_workspace_bundle(env!("CARGO_MANIFEST_DIR")).expect("workspace bundle loads");
    let mut svc = TransmitService::new(bundle.hardfloor.clone(), bundle.bandplan_us.clone());
    let hl2 = bundle.profile_by_id("hermes_lite_2").unwrap();
    let lpf = bundle.profile_by_id("flt_hf_vhf_lpf_bank").unwrap();

    // Disarmed safety controller blocks 5 W TX (above P0 = 0.05 W)
    let disarmed = SafetyInputs::default();
    let req = base_tx_req(14_060_000.0, 5.0);
    let v_disarmed = svc.evaluate_and_key(&req, hl2, None, Some(lpf), &disarmed);
    assert!(!v_disarmed.allowed);
    assert_eq!(
        v_disarmed.blocked_by.as_deref(),
        Some("safety_controller_disarmed")
    );

    // Armed + healthy safety controller allows 5 W TX
    let armed = SafetyInputs {
        arm_switch_on: true,
        ..Default::default()
    };
    let v_armed = svc.evaluate_and_key(&req, hl2, None, Some(lpf), &armed);
    assert!(v_armed.allowed && v_armed.tx_active);

    // SWR spike latches fault and drops TX
    let swr_fault = SafetyInputs {
        arm_switch_on: true,
        measured_swr: 3.5,
        ..Default::default()
    };
    let out = svc.step_safety(&swr_fault);
    assert!(!out.pa_key_active);
    assert!(!svc.is_tx_active());
}

#[test]
fn rf_exposure_link_budget_and_power_budget_calculators_are_physically_accurate() {
    let exp = rf_exposure_oet65(&RfExposureInput {
        power_w: 100.0,
        antenna_gain_dbi: 2.15,
        freq_hz: 14_200_000.0,
        ground_reflection: true,
        duty_cycle: 0.4,
    });
    assert!(exp.uncontrolled_safe_distance_m > exp.controlled_safe_distance_m);
    assert!(exp.uncontrolled_safe_distance_m > 1.0);

    let lb = link_budget(&LinkBudgetInput {
        tx_power_dbm: 37.0, // 5 W
        tx_gain_dbi: 2.15,
        tx_loss_db: 1.0,
        rx_gain_dbi: 2.15,
        rx_loss_db: 1.0,
        freq_hz: 144_390_000.0,
        distance_m: 10_000.0,
        required_snr_db: 12.0,
        bandwidth_hz: 15_000.0,
        noise_figure_db: 4.0,
    });
    assert!(lb.free_space_path_loss_db > 90.0 && lb.free_space_path_loss_db < 105.0);
    assert!(lb.link_margin_db > 30.0 && lb.feasible);

    let pb = power_budget(&PowerBudgetInput {
        rf_power_w: 100.0,
        efficiency: 0.5,
        supply_v: 13.8,
        cable_awg: 10,
        cable_length_m: 2.0,
        battery_wh: 200.0,
        duty_cycle: 0.5,
        ambient_temp_c: 25.0,
        heatsink_c_per_w: 0.6,
    });
    assert!((pb.dc_input_w - 200.0).abs() < 0.01);
    assert!((pb.peak_current_a - (200.0 / 13.8)).abs() < 0.05);
    assert!((pb.battery_runtime_hours - 2.0).abs() < 0.05);
    assert!((pb.heatsink_temp_c - 55.0).abs() < 0.1);
}

#[cfg(feature = "receive-only")]
#[test]
fn receive_only_feature_disables_all_transmit_paths() {
    let bundle = load_workspace_bundle(env!("CARGO_MANIFEST_DIR")).expect("workspace bundle loads");
    let mut svc = TransmitService::new(bundle.hardfloor.clone(), bundle.bandplan_us.clone());
    let hl2 = bundle.profile_by_id("hermes_lite_2").unwrap();
    let lpf = bundle.profile_by_id("flt_hf_vhf_lpf_bank").unwrap();
    let armed = SafetyInputs {
        arm_switch_on: true,
        ..Default::default()
    };
    let req = base_tx_req(14_060_000.0, 2.0);
    let v = svc.evaluate_and_key(&req, hl2, None, Some(lpf), &armed);
    assert!(!v.allowed && !v.tx_active);
    assert_eq!(v.blocked_by.as_deref(), Some("receive_only_build"));
    assert_eq!(v.compile_variant, "receive-only");
}

#[cfg(not(feature = "receive-only"))]
#[test]
fn strict_bandplan_containment_frs_murs_power_nan_and_runtime_variant() {
    let bundle = load_workspace_bundle(env!("CARGO_MANIFEST_DIR")).expect("workspace bundle loads");
    let mut svc = TransmitService::new(bundle.hardfloor.clone(), bundle.bandplan_us.clone());
    let hl2 = bundle.profile_by_id("hermes_lite_2").unwrap();
    let hackrf = bundle.profile_by_id("hackrf_pro").unwrap();
    let lpf = bundle.profile_by_id("flt_hf_vhf_lpf_bank").unwrap();
    let fm_notch = bundle.profile_by_id("flt_fm_notch").unwrap();
    let armed = SafetyInputs {
        arm_switch_on: true,
        ..Default::default()
    };

    // 1. Partial edge overlap outside 2m (143.95 MHz +/- 100 kHz spans 143.85..144.05 MHz) blocked
    let edge_req = TransmitRequest {
        policy_mode: PolicyMode::Strict,
        occupied_bw_hz: 200_000.0,
        lpf_missing_confirmed: true,
        ..base_tx_req(143_950_000.0, 0.01)
    };
    let v_edge = svc.evaluate_and_key(&edge_req, hackrf, None, Some(lpf), &armed);
    assert!(!v_edge.allowed);
    assert_eq!(v_edge.blocked_by.as_deref(), Some("policy_strict_bandplan"));

    // 2. FRS/GMRS 462.5625 MHz is allowed in Strict mode cleanly now that UHF public safety is split
    let frs_req = TransmitRequest {
        policy_mode: PolicyMode::Strict,
        occupied_bw_hz: 12_500.0,
        lpf_missing_confirmed: true,
        ..base_tx_req(462_562_500.0, 0.01)
    };
    let v_frs = svc.evaluate_and_key(&frs_req, hackrf, None, None, &armed);
    assert!(v_frs.allowed && v_frs.tx_active);
    let _ = svc.unkey(&armed);

    // 3. Part 90 gap between MURS channels (152.500 MHz) must be blocked in Strict mode
    let murs_gap = TransmitRequest {
        policy_mode: PolicyMode::Strict,
        occupied_bw_hz: 12_500.0,
        lpf_missing_confirmed: true,
        ..base_tx_req(152_500_000.0, 0.01)
    };
    let v_gap = svc.evaluate_and_key(&murs_gap, hackrf, None, Some(lpf), &armed);
    assert!(!v_gap.allowed);
    assert_eq!(v_gap.blocked_by.as_deref(), Some("policy_strict_bandplan"));

    // 4. Out-of-range SDR frequency (Hermes Lite 2 @ 144.39 MHz) refused
    let oob = svc.evaluate_and_key(&base_tx_req(144_390_000.0, 1.0), hl2, None, Some(lpf), &armed);
    assert!(!oob.allowed);
    assert_eq!(oob.blocked_by.as_deref(), Some("drive_ladder"));

    // 5. RX-only filter in TX chain refused
    let rx_flt = svc.evaluate_and_key(
        &base_tx_req(144_390_000.0, 0.01),
        hackrf,
        None,
        Some(fm_notch),
        &armed,
    );
    assert!(!rx_flt.allowed);
    assert_eq!(rx_flt.blocked_by.as_deref(), Some("drive_ladder"));

    // 6. NaN / zero power / <500 Hz params fail closed
    for bad in [
        base_tx_req(f64::NAN, 1.0),
        base_tx_req(14_060_000.0, f64::NAN),
        base_tx_req(14_060_000.0, -1.0),
        base_tx_req(100.0, 0.5),
    ] {
        let v_bad = svc.evaluate_and_key(&bad, hl2, None, Some(lpf), &armed);
        assert!(!v_bad.allowed);
        assert_eq!(v_bad.blocked_by.as_deref(), Some("invalid_parameters"));
    }

    // 7. Runtime --variant receive-only enforces receive-only even on full build
    svc.set_runtime_variant("receive-only".to_string());
    let v_ro = svc.evaluate_and_key(&base_tx_req(14_060_000.0, 1.0), hl2, None, Some(lpf), &armed);
    assert!(!v_ro.allowed && !v_ro.tx_active);
    assert_eq!(v_ro.blocked_by.as_deref(), Some("policy_receive_only"));
}
