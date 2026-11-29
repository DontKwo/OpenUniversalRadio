use our_contracts::{from_yaml_str, SimScenario};
use our_dsp::compute_psd_dbfs;
use our_sim::{OurSimEngine, SimFaults, VirtualTxEmission};
use std::fs;
use std::path::PathBuf;

fn load_scenario(name: &str) -> SimScenario {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
        .join("..")
        .join("..")
        .join("data")
        .join("scenarios")
        .join(name);
    let raw = fs::read_to_string(path).expect("scenario yaml must exist");
    from_yaml_str(&raw).expect("scenario yaml must parse")
}

#[test]
fn deterministic_seed_produces_bit_identical_iq() {
    let scenario = load_scenario("fm_city_broadcast.yaml");
    let mut sim_a = OurSimEngine::new(scenario.clone());
    let mut sim_b = OurSimEngine::new(scenario);

    let iq_a = sim_a.generate_iq(2048);
    let iq_b = sim_b.generate_iq(2048);
    assert_eq!(iq_a, iq_b);

    sim_a.reset_seed();
    let iq_a_reset = sim_a.generate_iq(2048);
    assert_eq!(iq_a, iq_a_reset);
}

#[test]
fn missing_lpf_injects_strong_2nd_and_3rd_harmonics_and_lpf_suppresses_them() {
    let scenario = load_scenario("hf_20m_digital_contest.yaml");
    let mut sim = OurSimEngine::new(scenario);
    sim.set_sample_rate(48_000_000.0);
    sim.tune(25_000_000.0); // Passband 1..49 MHz covers 14, 28, 42 MHz!

    // 1. Missing LPF at 14 MHz TX -> strong 28 MHz (2nd) and 42 MHz (3rd) harmonics
    sim.set_virtual_tx(Some(VirtualTxEmission {
        freq_hz: 14_000_000.0,
        power_w: 5.0,
        mode: "CW".into(),
        lpf_engaged: false,
        lpf_cutoff_hz: None,
        active: true,
    }));
    let iq_nolpf = sim.generate_iq(4096);
    let psd_nolpf = compute_psd_dbfs(&iq_nolpf, 4096).expect("psd");
    let bin_of = |f_hz: f64| -> usize {
        let rel = (f_hz - 25_000_000.0) / 48_000_000.0 + 0.5;
        (rel * 4096.0).round() as usize
    };
    let h2_nolpf = psd_nolpf[bin_of(28_000_000.0) - 2..=bin_of(28_000_000.0) + 2]
        .iter()
        .copied()
        .fold(f32::NEG_INFINITY, f32::max);
    let h3_nolpf = psd_nolpf[bin_of(42_000_000.0) - 2..=bin_of(42_000_000.0) + 2]
        .iter()
        .copied()
        .fold(f32::NEG_INFINITY, f32::max);

    // 2. Band-matched 16 MHz LPF engaged -> 2nd and 3rd harmonics drop by >40 dB
    sim.set_virtual_tx(Some(VirtualTxEmission {
        freq_hz: 14_000_000.0,
        power_w: 5.0,
        mode: "CW".into(),
        lpf_engaged: true,
        lpf_cutoff_hz: Some(16_000_000.0),
        active: true,
    }));
    let iq_lpf = sim.generate_iq(4096);
    let psd_lpf = compute_psd_dbfs(&iq_lpf, 4096).expect("psd");
    let h2_lpf = psd_lpf[bin_of(28_000_000.0) - 2..=bin_of(28_000_000.0) + 2]
        .iter()
        .copied()
        .fold(f32::NEG_INFINITY, f32::max);
    let h3_lpf = psd_lpf[bin_of(42_000_000.0) - 2..=bin_of(42_000_000.0) + 2]
        .iter()
        .copied()
        .fold(f32::NEG_INFINITY, f32::max);

    assert!(
        h2_nolpf - h2_lpf > 35.0,
        "2nd harmonic suppression insufficient: nolpf={} lpf={}",
        h2_nolpf,
        h2_lpf
    );
    assert!(
        h3_nolpf - h3_lpf > 35.0,
        "3rd harmonic suppression insufficient: nolpf={} lpf={}",
        h3_nolpf,
        h3_lpf
    );
}

#[test]
fn fault_injection_updates_telemetry_and_signal_levels() {
    let scenario = load_scenario("fm_city_broadcast.yaml");
    let mut sim = OurSimEngine::new(scenario);
    let iq_nom = sim.generate_iq(1024);
    let psd_nom = compute_psd_dbfs(&iq_nom, 1024).expect("psd");
    let non_dc_peak = |psd: &[f32]| -> f32 {
        psd.iter()
            .enumerate()
            .filter(|(i, _)| !(509..=515).contains(i))
            .map(|(_, &v)| v)
            .fold(f32::NEG_INFINITY, f32::max)
    };
    let peak_nom = non_dc_peak(&psd_nom);

    sim.set_faults(SimFaults {
        unplugged_antenna: true,
        low_battery: true,
        thermal_throttle: true,
        gps_loss: true,
        swr_spike: true,
        ..Default::default()
    });
    let tel = sim.telemetry();
    assert!(tel.battery_v < 11.0);
    assert!(tel.pa_temp_c > 75.0);
    assert!(!tel.gnss_locked);
    assert!(tel.measured_swr > 3.0);

    let iq_unplugged = sim.generate_iq(1024);
    let psd_unplugged = compute_psd_dbfs(&iq_unplugged, 1024).expect("psd");
    let peak_unplugged = non_dc_peak(&psd_unplugged);
    assert!(
        peak_nom - peak_unplugged > 30.0,
        "expected >30 dB drop on unplugged antenna: nom={} unplugged={}",
        peak_nom,
        peak_unplugged
    );
}
