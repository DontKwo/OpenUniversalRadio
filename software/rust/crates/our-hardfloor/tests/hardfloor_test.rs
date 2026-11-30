use our_contracts::{from_yaml_str, HardFloorData};
use our_hardfloor::{evaluate_hardfloor, ExemptReason, HardFloorQuery, HitReason};
use std::fs;
use std::path::PathBuf;

fn load_repo_hardfloor() -> HardFloorData {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
        .join("..")
        .join("..")
        .join("data")
        .join("hardfloor.yaml");
    let raw = fs::read_to_string(path).expect("hardfloor.yaml must exist");
    let data: HardFloorData = from_yaml_str(&raw).expect("hardfloor.yaml must parse");
    data.validate().expect("hardfloor.yaml must validate");
    data
}

fn base_query(center_hz: f64, bw_hz: f64) -> HardFloorQuery {
    HardFloorQuery {
        center_hz,
        occupied_bw_hz: bw_hz,
        lo_freq_hz: None,
        image_freq_hz: None,
        dummy_load_verified: false,
        in_simulator: false,
        enforce_in_simulator: false,
    }
}

#[test]
fn blocks_every_single_itu_rr_2024_entry_by_center_and_bw_overlap() {
    let data = load_repo_hardfloor();
    assert_eq!(data.entries.len(), 55);

    for entry in &data.entries {
        let center = (entry.min_hz + entry.max_hz) * 0.5;
        let v_center = evaluate_hardfloor(&data, &base_query(center, 1_000.0));
        assert!(
            !v_center.allowed && v_center.would_block,
            "entry {} center {} Hz must block",
            entry.id,
            center
        );
        assert!(v_center
            .hits
            .iter()
            .any(|h| h.entry_id == entry.id && h.reason == HitReason::EmissionBandOverlap));

        // Edge bandwidth overlap from just below min_hz
        let edge_center = (entry.min_hz - 2_000.0).max(500.0);
        let span = if entry.min_hz >= 2_000.0 {
            10_000.0
        } else {
            entry.max_hz
        };
        let v_overlap = evaluate_hardfloor(&data, &base_query(edge_center, span));
        assert!(
            !v_overlap.allowed && v_overlap.would_block,
            "entry {} lower edge overlap must block",
            entry.id
        );
    }
}

#[test]
fn verifies_specific_critical_bands_from_design_doc() {
    let data = load_repo_hardfloor();
    let critical_freqs_hz = [
        121_500_000.0,   // Aero emergency 121.5 MHz
        243_000_000.0,   // Survival 243 MHz
        406_050_000.0,   // Cospas-Sarsat 406.05 MHz
        156_800_000.0,   // Marine Ch16
        156_525_000.0,   // Marine Ch70 DSC
        2_182_000.0,     // HF tel
        3_023_000.0,
        4_125_000.0,
        5_680_000.0,
        6_215_000.0,
        8_291_000.0,
        8_364_000.0,
        12_290_000.0,
        16_420_000.0,
        2_187_500.0,     // HF DSC
        4_207_500.0,
        6_312_000.0,
        8_414_500.0,
        12_577_000.0,
        16_804_500.0,
        2_174_500.0,     // HF NBDP
        4_177_500.0,
        6_268_000.0,
        8_376_500.0,
        12_520_000.0,
        16_695_000.0,
        1_544_500_000.0, // Distress sat 1544-1545
        1_646_000_000.0, // Distress sat 1645.5-1646.5
        1_420_405_751.0, // RR 5.340 Hydrogen line
        2_695_000_000.0, // RR 5.340
        10_690_000_000.0,// RR 5.340
        15_375_000_000.0,// RR 5.340
        23_800_000_000.0,// RR 5.340
        75_000_000.0,    // Aero marker
        110_000_000.0,   // ILS localizer / VOR
        332_000_000.0,   // ILS glide path
        1_090_000_000.0, // ADS-B inside DME/SSR 960-1240
        1_575_420_000.0, // GPS L1 inside GNSS 1559-1610
        4_300_000_000.0, // Radio altimeter 4200-4400
    ];

    for f in critical_freqs_hz {
        let v = evaluate_hardfloor(&data, &base_query(f, 2_500.0));
        assert!(!v.allowed && v.would_block, "frequency {} Hz must block", f);
    }
}

#[test]
fn detects_lo_leakage_and_image_frequency_hits_even_when_center_is_clear() {
    let data = load_repo_hardfloor();
    // Center at 144.390 MHz (open 2m amateur), but LO leaks on 121.5 MHz and image hits 156.8 MHz
    let q = HardFloorQuery {
        center_hz: 144_390_000.0,
        occupied_bw_hz: 12_500.0,
        lo_freq_hz: Some(121_500_000.0),
        image_freq_hz: Some(156_800_000.0),
        dummy_load_verified: false,
        in_simulator: false,
        enforce_in_simulator: false,
    };
    let v = evaluate_hardfloor(&data, &q);
    assert!(!v.allowed && v.would_block);
    assert!(v
        .hits
        .iter()
        .any(|h| h.reason == HitReason::LoLeakageHit && h.entry_id == "aero_emergency_121_5"));
    assert!(v
        .hits
        .iter()
        .any(|h| h.reason == HitReason::ImageFrequencyHit && h.entry_id == "maritime_ch16_voice"));
}

#[test]
fn dummy_load_and_simulator_exemptions_preserve_would_block_diagnostic() {
    let data = load_repo_hardfloor();
    let dummy_q = HardFloorQuery {
        dummy_load_verified: true,
        ..base_query(406_050_000.0, 10_000.0)
    };
    let v_dummy = evaluate_hardfloor(&data, &dummy_q);
    assert!(v_dummy.allowed);
    assert!(v_dummy.would_block);
    assert_eq!(v_dummy.exempt_reason, Some(ExemptReason::DummyLoadVerified));

    let sim_q = HardFloorQuery {
        in_simulator: true,
        enforce_in_simulator: false,
        ..base_query(1_575_420_000.0, 2_000_000.0)
    };
    let v_sim = evaluate_hardfloor(&data, &sim_q);
    assert!(v_sim.allowed);
    assert!(v_sim.would_block);
    assert_eq!(v_sim.exempt_reason, Some(ExemptReason::SimulatorMode));

    let sim_enforced = HardFloorQuery {
        enforce_in_simulator: true,
        ..sim_q
    };
    let v_enf = evaluate_hardfloor(&data, &sim_enforced);
    assert!(!v_enf.allowed && v_enf.would_block);
}

#[test]
fn open_exclusions_1240_1300_and_4990_5000_stay_open() {
    let data = load_repo_hardfloor();
    for (freq, bw) in [
        (1_270_000_000.0, 200_000.0), // 23 cm amateur band
        (1_240_500_000.0, 10_000.0),
        (1_299_500_000.0, 10_000.0),
        (4_995_000_000.0, 100_000.0), // RR 5.149 advisory only
        (144_390_000.0, 16_000.0),    // 2m APRS
        (14_074_000.0, 3_000.0),      // 20m FT8
    ] {
        let v = evaluate_hardfloor(&data, &base_query(freq, bw));
        assert!(v.allowed && !v.would_block, "freq {} Hz must stay open", freq);
        assert!(v.hits.is_empty());
    }
}

#[test]
fn boundary_edges_and_non_finite_queries_fail_closed() {
    let data = load_repo_hardfloor();
    // Exact lower/upper edge with 0 BW touches inclusive endpoint and blocks
    let edge_hit = evaluate_hardfloor(&data, &base_query(121_487_500.0, 0.0));
    assert!(!edge_hit.allowed && edge_hit.would_block);

    // Adjacent signal strictly touching exclusive boundary with nonzero BW does not overlap
    let edge_clear = evaluate_hardfloor(&data, &base_query(121_480_000.0, 15_000.0));
    assert!(edge_clear.allowed && !edge_clear.would_block);

    for bad in [
        base_query(f64::NAN, 12_500.0),
        base_query(144_390_000.0, f64::NAN),
        base_query(100.0, 1_000.0),
        base_query(144_390_000.0, -50.0),
        HardFloorQuery {
            lo_freq_hz: Some(f64::INFINITY),
            ..base_query(144_390_000.0, 12_500.0)
        },
    ] {
        let v = evaluate_hardfloor(&data, &bad);
        assert!(!v.allowed && v.would_block, "bad query must fail closed");
    }
}
