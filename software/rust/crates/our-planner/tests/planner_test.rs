use our_contracts::{load_workspace_bundle, DataBundle};
use our_planner::{
    compute_drive_ladder, plan_signal_chain, score_antenna, score_tasks, AntennaSuitability,
    SignalChainRequest,
};

fn bundle_fixture() -> DataBundle {
    load_workspace_bundle(env!("CARGO_MANIFEST_DIR")).expect("workspace data bundle loads")
}

#[test]
fn scores_antennas_honestly_across_good_weak_and_wont_work() {
    let bundle = bundle_fixture();
    let vdipole = bundle.profile_by_id("ant_vdipole_137").unwrap();
    let adsb = bundle.profile_by_id("ant_adsb_1090").unwrap();
    let dummy_load = bundle.profile_by_id("ant_dummy_load_100w").unwrap();

    let vdipole_score = score_antenna(vdipole, 137_100_000.0, false).score;
    assert!(vdipole_score == AntennaSuitability::Good);
    assert_eq!(vdipole_score, AntennaSuitability::Good);
    assert_eq!(
        score_antenna(vdipole, 162_550_000.0, false).score,
        AntennaSuitability::Weak
    );
    assert_eq!(
        score_antenna(vdipole, 14_074_000.0, false).score,
        AntennaSuitability::WontWork
    );
    assert_eq!(
        score_antenna(adsb, 1_090_000_000.0, true).score,
        AntennaSuitability::WontWork
    );
    assert_eq!(
        score_antenna(dummy_load, 14_060_000.0, true).score,
        AntennaSuitability::Good
    );
}

#[test]
fn drive_ladder_computes_attenuator_and_blocks_overdrive_or_insufficient_drive() {
    let bundle = bundle_fixture();
    let hackrf = bundle.profile_by_id("hackrf_pro").unwrap();
    let hl2 = bundle.profile_by_id("hermes_lite_2").unwrap();
    let p1 = bundle.profile_by_id("amp_p1_vhf_5w").unwrap();
    let p2 = bundle.profile_by_id("amp_p2_hf_100w").unwrap();
    let lpf = bundle.profile_by_id("flt_hf_vhf_lpf_bank").unwrap();

    // HackRF Pro (+15 dBm) -> P1 5W amp (needs +13 dBm) => 2 dB attenuator
    let p1_plan = compute_drive_ladder(144_390_000.0, 5.0, hackrf, Some(p1), Some(lpf));
    assert!(p1_plan.feasible);
    assert!(p1_plan.lpf_ok);
    assert!(p1_plan.required_attenuator_db >= 1.5);

    // HackRF Pro (+15 dBm) CANNOT drive 100W HF amp (needs +34 dBm) without intermediate driver!
    let missing_driver = compute_drive_ladder(14_060_000.0, 100.0, hackrf, Some(p2), Some(lpf));
    assert!(!missing_driver.feasible);
    assert!(missing_driver.refusal_reason.is_some());

    // Hermes Lite 2 (5W = +37 dBm) CAN drive 100W HF amp (needs +34 dBm) with 3 dB attenuator!
    let hl2_plan = compute_drive_ladder(14_060_000.0, 100.0, hl2, Some(p2), Some(lpf));
    assert!(hl2_plan.feasible);
    assert!((hl2_plan.required_attenuator_db - 3.0).abs() < 0.2);

    // Over-rating 150W on 100W amp is refused
    let over_power = compute_drive_ladder(14_060_000.0, 150.0, hl2, Some(p2), Some(lpf));
    assert!(!over_power.feasible);
}

fn run_fm_notch_plan<'a>(
    v4: &'a our_contracts::HardwareProfile,
    whip: &'a our_contracts::HardwareProfile,
    fm_notch: &'a our_contracts::HardwareProfile,
    lna: &'a our_contracts::HardwareProfile,
) -> our_planner::SignalChainPlan {
    let req = SignalChainRequest {
        freq_hz: 100_100_000.0,
        mode: "FM",
        direction: our_contracts::TaskDirection::Rx,
        desired_tx_power_w: 0.0,
        dummy_load_engaged: false,
        sdr: v4,
        antenna: whip,
        amplifier: None,
        filter: Some(fm_notch),
        lna: Some(lna),
    };
    plan_signal_chain(&req)
}

#[test]
fn planner_warns_on_fm_notch_during_fm_broadcast_and_scores_all_12_tasks() {
    let bundle = bundle_fixture();
    let v4 = bundle.profile_by_id("rtl_sdr_v4").unwrap();
    let whip = bundle.profile_by_id("ant_telescopic_whip").unwrap();
    let fm_notch = bundle.profile_by_id("flt_fm_notch").unwrap();
    let lna = bundle.profile_by_id("lna_wideband_spf5189z").unwrap();

    let fm_plan = run_fm_notch_plan(v4, whip, fm_notch, lna);
    assert!(fm_plan.warnings.iter().any(|w| w.contains("FM notch")));
    assert!(fm_plan.stage_order[1].contains("pre-LNA"));

    let scored = score_tasks(&bundle.tasks, v4, whip, None, true);
    assert_eq!(scored.len(), 12);

    // Out-of-range SDR frequency and RX-only filter must both be refused cleanly
    let hl2 = bundle.profile_by_id("hermes_lite_2").unwrap();
    let out_of_sdr_range = compute_drive_ladder(144_390_000.0, 1.0, hl2, None, None);
    assert!(!out_of_sdr_range.feasible);
    assert!(out_of_sdr_range.refusal_reason.is_some());

    let hackrf = bundle.profile_by_id("hackrf_pro").unwrap();
    let rx_only_filter = compute_drive_ladder(144_390_000.0, 0.01, hackrf, None, Some(fm_notch));
    assert!(!rx_only_filter.feasible);
    assert!(rx_only_filter.refusal_reason.is_some());
}
