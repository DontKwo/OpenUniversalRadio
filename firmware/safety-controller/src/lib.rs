//! Open Universal Radio Hardware Safety Controller firmware crate (`#![no_std]`).
#![cfg_attr(not(test), no_std)]

pub mod pins;
pub mod safety_core;

pub use our_safety as canonical_safety;
pub use pins::Rp2040SafetyPins;
pub use safety_core::{
    ControllerState, FaultReason, KeyingOutputs, SafetyInputs, SafetyLimits, SafetyStateMachine,
};

/// Customization trait allowing builders to add auxiliary sensor or sequencer checks.
pub trait SafetyHook {
    /// Invoked once when the controller boots.
    fn on_boot(&mut self) {
        let _ = self;
    }

    /// Evaluates custom preconditions before keying is permitted.
    fn pre_key_check(&mut self, _inputs: &SafetyInputs, _state: ControllerState) -> Result<(), u16> {
        Ok(())
    }

    /// Invoked immediately whenever a fault is latched.
    fn on_fault(&mut self, reason: FaultReason) {
        let _ = reason;
    }

    /// Invoked at the end of every tick with final hardware outputs.
    fn on_tick(&mut self, state: ControllerState, outputs: &KeyingOutputs) {
        let _ = (state, outputs);
    }
}

/// Default no-op safety hook for standard P1-P4 hardware installations.
#[derive(Debug, Default, Clone, Copy)]
pub struct DefaultSafetyHook;

impl SafetyHook for DefaultSafetyHook {}

/// Physical series-interlock and analog SWR latch gate independent of frozen MCU firmware.
pub const fn hardware_interlock_gate(
    firmware_key_cmd: bool,
    interlock_loop_closed: bool,
    analog_swr_latched: bool,
) -> bool {
    firmware_key_cmd && interlock_loop_closed && !analog_swr_latched
}

/// Safety controller pairing the core state machine with a user `SafetyHook` and RP2040 pin map.
#[derive(Debug, Clone)]
pub struct SafetyController<H: SafetyHook> {
    core: SafetyStateMachine,
    hook: H,
    pins: Rp2040SafetyPins,
    booted: bool,
}

impl<H: SafetyHook> SafetyController<H> {
    /// Creates a new safety controller instance in PowerUpOff state.
    pub fn new(limits: SafetyLimits, hook: H, pins: Rp2040SafetyPins) -> Self {
        Self {
            core: SafetyStateMachine::new(limits),
            hook,
            pins,
            booted: false,
        }
    }

    /// Returns current state machine state.
    pub const fn state(&self) -> ControllerState {
        self.core.state()
    }

    /// Returns assigned RP2040 hardware pins.
    pub const fn pins(&self) -> Rp2040SafetyPins {
        self.pins
    }

    /// Returns immutable reference to the active customization hook.
    pub const fn hook(&self) -> &H {
        &self.hook
    }

    /// Executes one control tick, enforcing faults and custom hook checks before keying PA.
    pub fn tick(&mut self, inputs: &SafetyInputs) -> KeyingOutputs {
        if !self.booted {
            self.hook.on_boot();
            self.booted = true;
        }

        let prev_state = self.core.state();
        if !matches!(prev_state, ControllerState::FaultLatched(_))
            && self.core.is_boot_settled()
            && self.core.detect_fault(inputs).is_none()
            && inputs.tx_requested
            && inputs.arm_switch_closed
        {
            if let Err(code) = self.hook.pre_key_check(inputs, prev_state) {
                let reason = FaultReason::CustomHookFault(code);
                let outputs = self.core.latch_fault(reason);
                self.hook.on_fault(reason);
                self.hook.on_tick(self.core.state(), &outputs);
                return outputs;
            }
        }

        let outputs = self.core.step(inputs);
        if let ControllerState::FaultLatched(reason) = self.core.state() {
            if prev_state != ControllerState::FaultLatched(reason) {
                self.hook.on_fault(reason);
            }
        }

        self.hook.on_tick(self.core.state(), &outputs);
        outputs
    }

    /// Attempts manual reset of a latched fault once sensors stabilize.
    pub fn reset(&mut self, inputs: &SafetyInputs) -> Result<ControllerState, FaultReason> {
        self.core.manual_reset(inputs)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn healthy_idle_inputs() -> SafetyInputs {
        SafetyInputs {
            heartbeat_age_ms: 25,
            arm_switch_closed: true,
            interlock_loop_closed: true,
            analog_swr_latched: false,
            swr_ratio_x100: 120,
            relay_dummy_load_sensed: true,
            relay_antenna_sensed: false,
            requested_route_dummy_load: true,
            pa_temp_deci_c: 320,
            supply_mv: 13_800,
            tx_requested: false,
            elapsed_keyed_ms: 0,
        }
    }

    struct FanCoolerHook {
        fan_rpm: u16,
        boot_calls: u32,
        last_fault: Option<FaultReason>,
    }

    impl SafetyHook for FanCoolerHook {
        fn on_boot(&mut self) {
            self.boot_calls += 1;
        }

        fn pre_key_check(&mut self, _inputs: &SafetyInputs, _state: ControllerState) -> Result<(), u16> {
            if self.fan_rpm < 800 {
                return Err(42);
            }
            Ok(())
        }

        fn on_fault(&mut self, reason: FaultReason) {
            self.last_fault = Some(reason);
        }
    }

    #[test]
    fn starts_off_and_transitions_cleanly_to_dummy_and_antenna() {
        let mut controller = SafetyController::new(
            SafetyLimits::default(),
            DefaultSafetyHook,
            Rp2040SafetyPins::canonical(),
        );
        assert_eq!(controller.state(), ControllerState::PowerUpOff);

        let idle = healthy_idle_inputs();
        let out_idle = controller.tick(&idle);
        assert_eq!(controller.state(), ControllerState::ArmedIdle);
        assert!(!out_idle.pa_key_asserted);

        let mut tx_dummy = idle;
        tx_dummy.tx_requested = true;
        let out_dummy = controller.tick(&tx_dummy);
        assert_eq!(controller.state(), ControllerState::KeyedDummyLoad);
        assert!(out_dummy.pa_key_asserted);
        assert!(out_dummy.dummy_load_relay);

        let mut tx_ant = tx_dummy;
        tx_ant.requested_route_dummy_load = false;
        tx_ant.relay_dummy_load_sensed = false;
        tx_ant.relay_antenna_sensed = true;
        let out_ant = controller.tick(&tx_ant);
        assert_eq!(controller.state(), ControllerState::KeyedAntenna);
        assert!(out_ant.pa_key_asserted);
        assert!(!out_ant.dummy_load_relay);
    }

    #[test]
    fn latches_on_all_safety_faults_and_requires_manual_reset() {
        let fault_cases = [
            ("analog_swr", FaultReason::SwrAnalogTrip),
            ("interlock", FaultReason::InterlockOpen),
            ("heartbeat", FaultReason::HeartbeatTimeout),
            ("swr_ratio", FaultReason::SwrThresholdExceeded),
            ("thermal", FaultReason::ThermalOverlimit),
            ("supply_low", FaultReason::SupplyVoltageOutOfRange),
            ("tot", FaultReason::TimeoutTimerExpired),
            ("relay_mismatch", FaultReason::RelaySenseMismatch),
        ];

        for (label, expected_fault) in fault_cases {
            let mut controller = SafetyController::new(
                SafetyLimits::default(),
                DefaultSafetyHook,
                Rp2040SafetyPins::canonical(),
            );
            let base = healthy_idle_inputs();
            controller.tick(&base);

            let mut faulty = base;
            faulty.tx_requested = true;
            match label {
                "analog_swr" => faulty.analog_swr_latched = true,
                "interlock" => faulty.interlock_loop_closed = false,
                "heartbeat" => faulty.heartbeat_age_ms = 600,
                "swr_ratio" => faulty.swr_ratio_x100 = 310,
                "thermal" => faulty.pa_temp_deci_c = 820,
                "supply_low" => faulty.supply_mv = 10_200,
                "tot" => faulty.elapsed_keyed_ms = 180_000,
                "relay_mismatch" => faulty.relay_antenna_sensed = true,
                _ => unreachable!(),
            }

            let out = controller.tick(&faulty);
            assert!(!out.pa_key_asserted, "fault {label} must unkey PA");
            assert!(out.status_led_fault, "fault {label} must light fault LED");
            assert_eq!(controller.state(), ControllerState::FaultLatched(expected_fault));

            // Clearing sensors does not auto-clear latch.
            let out_after = controller.tick(&base);
            assert!(!out_after.pa_key_asserted);
            assert_eq!(controller.state(), ControllerState::FaultLatched(expected_fault));

            // Reset fails if TX is still requested.
            let mut reset_with_tx = base;
            reset_with_tx.tx_requested = true;
            assert!(controller.reset(&reset_with_tx).is_err());

            // Reset succeeds once healthy and TX unrequested.
            assert_eq!(controller.reset(&base), Ok(ControllerState::ArmedIdle));
        }
    }

    #[test]
    fn custom_safety_hook_can_veto_tx_and_observe_faults() {
        let hook = FanCoolerHook {
            fan_rpm: 200,
            boot_calls: 0,
            last_fault: None,
        };
        let mut controller = SafetyController::new(
            SafetyLimits::default(),
            hook,
            Rp2040SafetyPins::canonical(),
        );

        let mut tx = healthy_idle_inputs();
        tx.tx_requested = true;
        let out_first = controller.tick(&tx);
        // Boot settling denies TX on tick 0; hook still saw on_boot.
        assert!(!out_first.pa_key_asserted);
        assert_eq!(controller.hook().boot_calls, 1);

        let out_second = controller.tick(&tx);
        assert!(!out_second.pa_key_asserted);
        assert_eq!(
            controller.state(),
            ControllerState::FaultLatched(FaultReason::CustomHookFault(42))
        );
        assert_eq!(
            controller.hook().last_fault,
            Some(FaultReason::CustomHookFault(42))
        );
    }

    #[test]
    fn canonical_rp2040_pins_are_unique_and_valid() {
        let pins = Rp2040SafetyPins::canonical().all_pins();
        for idx in 0..pins.len() {
            assert!(pins[idx] <= 29, "RP2040 GPIO must be <= 29");
            for other in (idx + 1)..pins.len() {
                assert_ne!(pins[idx], pins[other], "duplicate RP2040 GPIO assignment");
            }
        }
    }

    #[test]
    fn halted_firmware_interlock_gate_drops_keying() {
        assert!(hardware_interlock_gate(true, true, false));
        assert!(!hardware_interlock_gate(true, false, false));
        assert!(!hardware_interlock_gate(true, true, true));
    }
}
