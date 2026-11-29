use our_safety::{
    hardware_interlock_gate, DefaultSafetyHook, FaultReason, SafetyController, SafetyHook,
    SafetyInputs, SafetyState, SafetyThresholds,
};

struct RejectOverPowerHook {
    reject: bool,
}

impl SafetyHook for RejectOverPowerHook {
    fn pre_key_check(&self, _inputs: &SafetyInputs) -> Result<(), &'static str> {
        if self.reject {
            Err("hook veto")
        } else {
            Ok(())
        }
    }
}

#[test]
fn starts_off_at_power_up_even_if_arm_and_tx_are_active() {
    let mut ctrl = SafetyController::new(SafetyThresholds::default(), DefaultSafetyHook);
    assert_eq!(ctrl.state(), SafetyState::PowerUpOff);

    let boot_with_arm = SafetyInputs {
        arm_switch_on: true,
        tx_request: true,
        ..Default::default()
    };
    let out = ctrl.evaluate(&boot_with_arm);
    assert!(!out.pa_key_active);
    assert_eq!(ctrl.state(), SafetyState::PowerUpOff);

    let safe_disarm = SafetyInputs::default();
    let out2 = ctrl.evaluate(&safe_disarm);
    assert!(!out2.pa_key_active);
    assert_eq!(ctrl.state(), SafetyState::Disarmed);
}

#[test]
fn full_arm_key_unkey_and_tot_latch_transitions() {
    let thresholds = SafetyThresholds {
        tot_limit_ms: 1_000,
        ..Default::default()
    };
    let mut ctrl = SafetyController::new(thresholds, DefaultSafetyHook);
    assert_eq!(ctrl.evaluate(&SafetyInputs::default()).pa_key_active, false);
    assert_eq!(ctrl.state(), SafetyState::Disarmed);

    let armed = SafetyInputs {
        arm_switch_on: true,
        ..Default::default()
    };
    assert!(!ctrl.evaluate(&armed).pa_key_active);
    assert_eq!(ctrl.state(), SafetyState::ArmedIdle);

    let key = SafetyInputs {
        arm_switch_on: true,
        tx_request: true,
        dt_ms: 600,
        ..Default::default()
    };
    assert!(ctrl.evaluate(&key).pa_key_active);
    assert_eq!(ctrl.state(), SafetyState::Transmitting);

    let key_expire = SafetyInputs {
        dt_ms: 500,
        ..key
    };
    let out = ctrl.evaluate(&key_expire);
    assert!(!out.pa_key_active);
    assert_eq!(ctrl.state(), SafetyState::LatchedFault(FaultReason::TotExpired));
}

#[test]
fn analog_swr_comparator_trips_under_1ms_and_latches_until_manual_reset() {
    let thresholds = SafetyThresholds::default();
    assert!(thresholds.analog_trip_latency_us < 1_000);

    let mut ctrl = SafetyController::new(thresholds, DefaultSafetyHook);
    ctrl.evaluate(&SafetyInputs::default());
    let key = SafetyInputs {
        arm_switch_on: true,
        tx_request: true,
        ..Default::default()
    };
    assert!(ctrl.evaluate(&key).pa_key_active);

    let swr_spike = SafetyInputs {
        measured_swr: 3.4,
        ..key
    };
    let out = ctrl.evaluate(&swr_spike);
    assert!(!out.pa_key_active);
    assert!(out.analog_latch_tripped);
    assert!(out.fault_led);
    assert_eq!(
        ctrl.state(),
        SafetyState::LatchedFault(FaultReason::AnalogSwrTrip)
    );

    // Clearing SWR without manual reset keeps controller latched off
    let nominal_again = SafetyInputs {
        arm_switch_on: false,
        tx_request: false,
        measured_swr: 1.05,
        ..Default::default()
    };
    assert!(!ctrl.evaluate(&nominal_again).pa_key_active);
    assert_eq!(
        ctrl.state(),
        SafetyState::LatchedFault(FaultReason::AnalogSwrTrip)
    );

    // Manual reset while arm is still ON must NOT clear latch
    let reset_while_armed = SafetyInputs {
        arm_switch_on: true,
        manual_reset_pressed: true,
        ..Default::default()
    };
    ctrl.evaluate(&reset_while_armed);
    assert_eq!(
        ctrl.state(),
        SafetyState::LatchedFault(FaultReason::AnalogSwrTrip)
    );

    // Manual reset with arm OFF and healthy inputs clears latch to Disarmed
    let valid_reset = SafetyInputs {
        manual_reset_pressed: true,
        ..Default::default()
    };
    let reset_out = ctrl.evaluate(&valid_reset);
    assert!(!reset_out.analog_latch_tripped);
    assert!(!reset_out.fault_led);
    assert_eq!(ctrl.state(), SafetyState::Disarmed);
}

#[test]
fn halted_firmware_interlock_open_drops_keying_alone() {
    let mut ctrl = SafetyController::new(SafetyThresholds::default(), DefaultSafetyHook);
    ctrl.evaluate(&SafetyInputs::default());
    let key = SafetyInputs {
        arm_switch_on: true,
        tx_request: true,
        ..Default::default()
    };
    assert!(ctrl.evaluate(&key).pa_key_active);

    // Simulate MCU firmware frozen while interlock physically opens
    let open_interlock = SafetyInputs {
        interlock_closed: false,
        ..key
    };
    let halted_out = ctrl.evaluate_with_halted_firmware(&open_interlock);
    assert!(!halted_out.pa_key_active);
    assert!(!halted_out.tr_relay_tx);
    assert!(!halted_out.physical_interlock_ok);
    assert!(halted_out.fault_led);

    // Also verify raw hardware gate directly
    assert!(!hardware_interlock_gate(true, false, false));
    assert!(!hardware_interlock_gate(true, true, true));
    assert!(hardware_interlock_gate(true, true, false));
}

#[test]
fn fault_matrix_heartbeat_thermal_supply_relay_and_hook() {
    let cases = [
        (
            SafetyInputs {
                arm_switch_on: true,
                host_heartbeat_age_ms: 800,
                ..Default::default()
            },
            FaultReason::HeartbeatTimeout,
        ),
        (
            SafetyInputs {
                arm_switch_on: true,
                relay_sense_confirmed: false,
                ..Default::default()
            },
            FaultReason::RelaySenseMismatch,
        ),
        (
            SafetyInputs {
                arm_switch_on: true,
                measured_swr: 2.7,
                ..Default::default()
            },
            FaultReason::DigitalSwrOverLimit,
        ),
        (
            SafetyInputs {
                arm_switch_on: true,
                pa_temp_c: 82.0,
                ..Default::default()
            },
            FaultReason::ThermalOverLimit,
        ),
        (
            SafetyInputs {
                arm_switch_on: true,
                supply_mv: 9_500,
                ..Default::default()
            },
            FaultReason::SupplyOutOfRange,
        ),
        (
            SafetyInputs {
                arm_switch_on: true,
                supply_mv: 62_000,
                ..Default::default()
            },
            FaultReason::SupplyOutOfRange,
        ),
    ];

    for (inputs, expected) in cases {
        let mut ctrl = SafetyController::new(SafetyThresholds::default(), DefaultSafetyHook);
        ctrl.evaluate(&SafetyInputs::default());
        let out = ctrl.evaluate(&inputs);
        assert!(!out.pa_key_active);
        assert_eq!(ctrl.state(), SafetyState::LatchedFault(expected));
    }

    let mut hook_ctrl =
        SafetyController::new(SafetyThresholds::default(), RejectOverPowerHook { reject: true });
    hook_ctrl.evaluate(&SafetyInputs::default());
    hook_ctrl.evaluate(&SafetyInputs {
        arm_switch_on: true,
        ..Default::default()
    });
    assert_eq!(
        hook_ctrl.state(),
        SafetyState::LatchedFault(FaultReason::ExternalHookFault)
    );
}
