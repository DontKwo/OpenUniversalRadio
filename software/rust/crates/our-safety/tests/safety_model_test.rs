use our_safety::{DefaultSafetyHook, SafetyController, SafetyInputs, SafetyState, SafetyThresholds};
use our_testkit::XorShift64;

fn random_inputs(rng: &mut XorShift64) -> SafetyInputs {
    if rng.chance(8) {
        return SafetyInputs { manual_reset_pressed: true, ..Default::default() };
    }
    SafetyInputs {
        host_heartbeat_age_ms: if rng.chance(97) { rng.pick(&[0, 100, 499, 500]) } else { rng.pick(&[501, 5_000, u32::MAX]) },
        arm_switch_on: rng.chance(85),
        interlock_closed: rng.chance(98),
        relay_sense_confirmed: rng.chance(98),
        route_is_dummy_load: rng.chance(50),
        analog_swr_comparator_tripped: rng.chance(1),
        measured_swr: if rng.chance(96) { rng.pick(&[1.0, 1.05, 1.5, 2.4, 2.5]) } else { rng.pick(&[2.6, 2.99, 3.0, 9.0, f32::NAN, f32::INFINITY, -1.0]) },
        pa_temp_c: if rng.chance(97) { rng.pick(&[20.0, 28.0, 60.0, 74.9, 75.0]) } else { rng.pick(&[75.1, 120.0, f32::NAN]) },
        supply_mv: if rng.chance(97) { rng.pick(&[11_000, 13_800, 48_000, 58_000]) } else { rng.pick(&[0, 10_999, 58_001, u32::MAX]) },
        tx_request: rng.chance(75),
        dt_ms: if rng.chance(97) { rng.pick(&[0, 1, 100, 1_000]) } else { rng.pick(&[60_000, u32::MAX]) },
        manual_reset_pressed: rng.chance(10),
    }
}

// Model-based run: 400 seeded sequences of 500 random steps checked against safety invariants.
#[test]
fn random_input_sequences_never_violate_keying_invariants() {
    let thresholds = SafetyThresholds::default();
    let mut keyed_steps = 0u64;
    let mut latched_steps = 0u64;
    for seed in 1..=400u64 {
        let mut rng = XorShift64::new(seed.wrapping_mul(0x2545_F491_4F6C_DD1D));
        let mut ctrl = SafetyController::new(thresholds, DefaultSafetyHook);
        let mut first_step = true;
        for step in 0..500 {
            let before = ctrl.state();
            let inputs = random_inputs(&mut rng);
            let out = ctrl.evaluate(&inputs);
            let after = ctrl.state();
            let ctx = format!("seed {seed} step {step} before {before:?} after {after:?} inputs {inputs:?}");

            assert_eq!(out.pa_key_active, out.tr_relay_tx, "PA key and T/R relay must move together: {ctx}");
            if first_step {
                assert!(!out.pa_key_active, "never key on the first evaluation after power-up: {ctx}");
                first_step = false;
            }
            if out.pa_key_active {
                keyed_steps += 1;
                assert_eq!(after, SafetyState::Transmitting, "{ctx}");
                assert!(inputs.arm_switch_on && inputs.tx_request, "{ctx}");
                assert!(inputs.interlock_closed, "{ctx}");
                assert!(!inputs.analog_swr_comparator_tripped, "{ctx}");
                assert!(inputs.measured_swr.is_finite() && inputs.measured_swr < thresholds.analog_trip_swr, "{ctx}");
                assert!(inputs.measured_swr <= thresholds.max_swr, "{ctx}");
                assert!(inputs.pa_temp_c.is_finite() && inputs.pa_temp_c <= thresholds.max_temp_c, "{ctx}");
                assert!(inputs.supply_mv >= thresholds.min_supply_mv && inputs.supply_mv <= thresholds.max_supply_mv, "{ctx}");
                assert!(inputs.host_heartbeat_age_ms <= thresholds.max_heartbeat_age_ms, "{ctx}");
                assert!(out.tot_elapsed_ms <= thresholds.tot_limit_ms, "{ctx}");
                assert!(!matches!(before, SafetyState::PowerUpOff | SafetyState::LatchedFault(_)), "{ctx}");
            } else {
                assert_ne!(after, SafetyState::Transmitting, "{ctx}");
            }
            if let SafetyState::LatchedFault(_) = before {
                latched_steps += 1;
                let reset_allowed = inputs.manual_reset_pressed && !inputs.tx_request && !inputs.arm_switch_on;
                if !reset_allowed {
                    assert!(matches!(after, SafetyState::LatchedFault(_)), "a latched fault needs a manual reset: {ctx}");
                }
                assert!(!out.pa_key_active, "{ctx}");
            }
            if matches!(after, SafetyState::LatchedFault(_)) {
                assert!(out.fault_led, "{ctx}");
            }
        }
    }
    assert!(keyed_steps > 500, "model run must reach Transmitting often, got {keyed_steps}");
    assert!(latched_steps > 500, "model run must reach LatchedFault often, got {latched_steps}");
}

#[test]
fn halted_firmware_drops_key_when_interlock_opens_or_swr_trips() {
    let thresholds = SafetyThresholds::default();
    let mut ctrl = SafetyController::new(thresholds, DefaultSafetyHook);
    ctrl.evaluate(&SafetyInputs::default());
    let keyed = SafetyInputs { arm_switch_on: true, tx_request: true, ..Default::default() };
    ctrl.evaluate(&SafetyInputs { arm_switch_on: true, ..Default::default() });
    assert!(ctrl.evaluate(&keyed).pa_key_active);

    assert!(ctrl.evaluate_with_halted_firmware(&keyed).pa_key_active);
    for bad in [
        SafetyInputs { interlock_closed: false, ..keyed },
        SafetyInputs { analog_swr_comparator_tripped: true, ..keyed },
        SafetyInputs { measured_swr: thresholds.analog_trip_swr, ..keyed },
        SafetyInputs { measured_swr: f32::NAN, ..keyed },
    ] {
        let out = ctrl.evaluate_with_halted_firmware(&bad);
        assert!(!out.pa_key_active && !out.tr_relay_tx, "halted firmware must not hold the key: {bad:?}");
        assert!(out.fault_led);
    }
}
