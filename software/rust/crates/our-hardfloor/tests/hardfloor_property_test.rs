use our_contracts::{from_yaml_str, HardFloorData};
use our_hardfloor::{evaluate_hardfloor, HardFloorQuery};
use our_testkit::XorShift64;
use std::fs;
use std::path::PathBuf;

fn load_repo_hardfloor() -> HardFloorData {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../../data/hardfloor.yaml");
    let raw = fs::read_to_string(path).expect("hardfloor.yaml must exist");
    let data: HardFloorData = from_yaml_str(&raw).expect("hardfloor.yaml must parse");
    data.validate().expect("hardfloor.yaml must validate");
    data
}

fn antenna_query(center_hz: f64, bw_hz: f64) -> HardFloorQuery {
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

// Independent oracle: an emission strictly inside a protected interval must block.
fn oracle_strictly_inside(data: &HardFloorData, center_hz: f64, bw_hz: f64) -> bool {
    let lo = center_hz - bw_hz * 0.5;
    let hi = center_hz + bw_hz * 0.5;
    data.entries.iter().any(|e| lo > e.min_hz && hi < e.max_hz)
}

// Independent oracle: an emission with a clear gap to every interval must pass.
fn oracle_clear_of_all(data: &HardFloorData, center_hz: f64, bw_hz: f64) -> bool {
    let lo = center_hz - bw_hz * 0.5;
    let hi = center_hz + bw_hz * 0.5;
    data.entries.iter().all(|e| hi < e.min_hz - 1.0 || lo > e.max_hz + 1.0)
}

#[test]
fn random_antenna_queries_agree_with_independent_oracle() {
    let data = load_repo_hardfloor();
    let mut rng = XorShift64::new(0x9E37_79B9_7F4A_7C15);
    let mut blocked = 0u32;
    let mut passed = 0u32;
    for _ in 0..200_000 {
        let center = 10f64.powf(rng.range(4.0, 10.0));
        let bw = 10f64.powf(rng.range(0.0, 7.0));
        let verdict = evaluate_hardfloor(&data, &antenna_query(center, bw));
        assert_eq!(verdict.allowed, !verdict.would_block, "antenna path has no exemption");
        assert_eq!(verdict.would_block, !verdict.hits.is_empty());
        if oracle_strictly_inside(&data, center, bw) {
            assert!(!verdict.allowed, "center {center} bw {bw} lies inside a protected interval");
        }
        if oracle_clear_of_all(&data, center, bw) {
            assert!(verdict.allowed, "center {center} bw {bw} is clear of every interval");
        }
        if verdict.allowed {
            passed += 1;
        } else {
            blocked += 1;
        }
    }
    assert!(blocked > 1_000 && passed > 1_000, "sample must exercise both outcomes: {blocked} blocked, {passed} passed");
}

#[test]
fn every_point_inside_every_interval_blocks_on_antenna() {
    let data = load_repo_hardfloor();
    let mut rng = XorShift64::new(42);
    for entry in &data.entries {
        for _ in 0..500 {
            let center = rng.range(entry.min_hz, entry.max_hz);
            for bw in [0.0, 1.0, 100.0, 12_500.0, 200_000.0, 20_000_000.0] {
                let verdict = evaluate_hardfloor(&data, &antenna_query(center, bw));
                assert!(!verdict.allowed, "entry {} center {center} bw {bw} must block", entry.id);
            }
        }
    }
}

#[test]
fn lo_leakage_and_image_inside_interval_block_even_when_carrier_is_clear() {
    let data = load_repo_hardfloor();
    for entry in &data.entries {
        let inside = (entry.min_hz + entry.max_hz) * 0.5;
        let mut lo_query = antenna_query(29_000_000.0, 3_000.0);
        lo_query.lo_freq_hz = Some(inside);
        assert!(!evaluate_hardfloor(&data, &lo_query).allowed, "LO in {} must block", entry.id);
        let mut img_query = antenna_query(29_000_000.0, 3_000.0);
        img_query.image_freq_hz = Some(inside);
        assert!(!evaluate_hardfloor(&data, &img_query).allowed, "image in {} must block", entry.id);
    }
}

#[test]
fn hostile_numeric_inputs_fail_closed() {
    let data = load_repo_hardfloor();
    let bad = [f64::NAN, f64::INFINITY, f64::NEG_INFINITY, -1.0, -1e300];
    for &value in &bad {
        assert!(!evaluate_hardfloor(&data, &antenna_query(value, 1_000.0)).allowed, "center {value}");
        assert!(!evaluate_hardfloor(&data, &antenna_query(146_520_000.0, value)).allowed, "bw {value}");
        let mut lo_query = antenna_query(146_520_000.0, 1_000.0);
        lo_query.lo_freq_hz = Some(value);
        assert!(!evaluate_hardfloor(&data, &lo_query).allowed, "lo {value}");
        let mut img_query = antenna_query(146_520_000.0, 1_000.0);
        img_query.image_freq_hz = Some(value);
        assert!(!evaluate_hardfloor(&data, &img_query).allowed, "image {value}");
    }
    for value in [0.0, 1.0, 499.999] {
        assert!(!evaluate_hardfloor(&data, &antenna_query(value, 1_000.0)).allowed, "center {value}");
    }
}

#[test]
fn intervals_are_well_formed_and_cited() {
    let data = load_repo_hardfloor();
    let mut ids = std::collections::BTreeSet::new();
    for entry in &data.entries {
        assert!(entry.min_hz.is_finite() && entry.max_hz.is_finite(), "{}", entry.id);
        assert!(entry.min_hz > 0.0 && entry.min_hz <= entry.max_hz, "{}", entry.id);
        assert!(!entry.citation.trim().is_empty(), "{} needs a citation", entry.id);
        assert!(ids.insert(entry.id.clone()), "duplicate id {}", entry.id);
    }
}
