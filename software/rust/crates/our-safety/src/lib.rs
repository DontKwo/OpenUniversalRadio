#![cfg_attr(not(feature = "std"), no_std)]

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize), serde(rename_all = "snake_case"))]
pub enum FaultReason {
    HeartbeatTimeout,
    InterlockOpen,
    AnalogSwrTrip,
    DigitalSwrOverLimit,
    ThermalOverLimit,
    SupplyOutOfRange,
    RelaySenseMismatch,
    TotExpired,
    ExternalHookFault,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize), serde(tag = "state", content = "reason", rename_all = "snake_case"))]
pub enum SafetyState {
    PowerUpOff,
    Disarmed,
    ArmedIdle,
    Transmitting,
    LatchedFault(FaultReason),
}

#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct SafetyThresholds {
    pub max_heartbeat_age_ms: u32,
    pub max_swr: f32,
    pub analog_trip_swr: f32,
    pub analog_trip_latency_us: u32,
    pub max_temp_c: f32,
    pub min_supply_mv: u32,
    pub max_supply_mv: u32,
    pub tot_limit_ms: u32,
}

impl Default for SafetyThresholds {
    fn default() -> Self {
        Self {
            max_heartbeat_age_ms: 500,
            max_swr: 2.5,
            analog_trip_swr: 3.0,
            analog_trip_latency_us: 450,
            max_temp_c: 75.0,
            min_supply_mv: 11_000,
            max_supply_mv: 58_000,
            tot_limit_ms: 180_000,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct SafetyInputs {
    pub host_heartbeat_age_ms: u32,
    pub arm_switch_on: bool,
    pub interlock_closed: bool,
    pub relay_sense_confirmed: bool,
    pub route_is_dummy_load: bool,
    pub analog_swr_comparator_tripped: bool,
    pub measured_swr: f32,
    pub pa_temp_c: f32,
    pub supply_mv: u32,
    pub tx_request: bool,
    pub dt_ms: u32,
    pub manual_reset_pressed: bool,
}

impl Default for SafetyInputs {
    fn default() -> Self {
        Self {
            host_heartbeat_age_ms: 0,
            arm_switch_on: false,
            interlock_closed: true,
            relay_sense_confirmed: true,
            route_is_dummy_load: true,
            analog_swr_comparator_tripped: false,
            measured_swr: 1.05,
            pa_temp_c: 28.0,
            supply_mv: 13_800,
            tx_request: false,
            dt_ms: 100,
            manual_reset_pressed: false,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct SafetyOutputs {
    pub pa_key_active: bool,
    pub tr_relay_tx: bool,
    pub fault_led: bool,
    pub tot_elapsed_ms: u32,
    pub analog_latch_tripped: bool,
    pub physical_interlock_ok: bool,
}

pub trait SafetyHook {
    fn pre_key_check(&self, inputs: &SafetyInputs) -> Result<(), &'static str>;
}

#[derive(Debug, Clone, Copy, Default)]
pub struct DefaultSafetyHook;

impl SafetyHook for DefaultSafetyHook {
    fn pre_key_check(&self, _inputs: &SafetyInputs) -> Result<(), &'static str> {
        Ok(())
    }
}

pub fn hardware_interlock_gate(
    firmware_key_cmd: bool,
    interlock_closed: bool,
    analog_swr_latch_tripped: bool,
) -> bool {
    firmware_key_cmd && interlock_closed && !analog_swr_latch_tripped
}

#[derive(Debug, Clone)]
pub struct SafetyController<H: SafetyHook> {
    state: SafetyState,
    thresholds: SafetyThresholds,
    tot_elapsed_ms: u32,
    analog_latch_tripped: bool,
    last_firmware_key_cmd: bool,
    hook: H,
}

impl<H: SafetyHook> SafetyController<H> {
    pub fn new(thresholds: SafetyThresholds, hook: H) -> Self {
        Self {
            state: SafetyState::PowerUpOff,
            thresholds,
            tot_elapsed_ms: 0,
            analog_latch_tripped: false,
            last_firmware_key_cmd: false,
            hook,
        }
    }

    pub fn state(&self) -> SafetyState {
        self.state
    }

    pub fn thresholds(&self) -> SafetyThresholds {
        self.thresholds
    }

    pub fn set_tot_limit_ms(&mut self, tot_limit_ms: u32) {
        self.thresholds.tot_limit_ms = tot_limit_ms;
    }

    pub fn analog_latch_tripped(&self) -> bool {
        self.analog_latch_tripped
    }

    pub fn tot_elapsed_ms(&self) -> u32 {
        self.tot_elapsed_ms
    }

    pub fn evaluate(&mut self, inputs: &SafetyInputs) -> SafetyOutputs {
        let analog_swr_bad = !inputs.measured_swr.is_finite()
            || inputs.measured_swr >= self.thresholds.analog_trip_swr;
        if inputs.analog_swr_comparator_tripped || analog_swr_bad {
            self.analog_latch_tripped = true;
            self.state = SafetyState::LatchedFault(FaultReason::AnalogSwrTrip);
            self.tot_elapsed_ms = 0;
            self.last_firmware_key_cmd = false;
            return self.build_outputs(inputs);
        }

        if let SafetyState::LatchedFault(_) = self.state {
            if inputs.manual_reset_pressed
                && !inputs.tx_request
                && !inputs.arm_switch_on
                && self.detect_fault(inputs).is_none()
            {
                self.analog_latch_tripped = false;
                self.tot_elapsed_ms = 0;
                self.state = SafetyState::Disarmed;
            }
            self.last_firmware_key_cmd = false;
            return self.build_outputs(inputs);
        }

        if self.state == SafetyState::PowerUpOff {
            self.last_firmware_key_cmd = false;
            if !inputs.arm_switch_on && !inputs.tx_request {
                self.state = SafetyState::Disarmed;
            }
            return self.build_outputs(inputs);
        }

        if let Some(reason) = self.detect_fault(inputs) {
            let fault_matters = inputs.arm_switch_on
                || inputs.tx_request
                || matches!(
                    reason,
                    FaultReason::InterlockOpen
                        | FaultReason::ThermalOverLimit
                        | FaultReason::SupplyOutOfRange
                        | FaultReason::AnalogSwrTrip
                );
            if fault_matters {
                self.state = SafetyState::LatchedFault(reason);
                self.tot_elapsed_ms = 0;
                self.last_firmware_key_cmd = false;
                return self.build_outputs(inputs);
            }
        }

        if !inputs.arm_switch_on {
            self.state = SafetyState::Disarmed;
            self.tot_elapsed_ms = 0;
            self.last_firmware_key_cmd = false;
            return self.build_outputs(inputs);
        }

        if !inputs.tx_request {
            self.state = SafetyState::ArmedIdle;
            self.tot_elapsed_ms = 0;
            self.last_firmware_key_cmd = false;
            return self.build_outputs(inputs);
        }

        let next_tot = self.tot_elapsed_ms.saturating_add(inputs.dt_ms);
        if next_tot > self.thresholds.tot_limit_ms {
            self.state = SafetyState::LatchedFault(FaultReason::TotExpired);
            self.tot_elapsed_ms = self.thresholds.tot_limit_ms;
            self.last_firmware_key_cmd = false;
            return self.build_outputs(inputs);
        }

        self.tot_elapsed_ms = next_tot;
        self.state = SafetyState::Transmitting;
        self.last_firmware_key_cmd = true;
        self.build_outputs(inputs)
    }

    pub fn evaluate_with_halted_firmware(&self, inputs: &SafetyInputs) -> SafetyOutputs {
        // long-comment-ok: Simulates frozen MCU firmware holding its last key command while hardware series interlock and analog SWR latch enforce fail-safe drop.
        let analog_now = self.analog_latch_tripped
            || inputs.analog_swr_comparator_tripped
            || !inputs.measured_swr.is_finite()
            || inputs.measured_swr >= self.thresholds.analog_trip_swr;
        let physical_ok = inputs.interlock_closed && !analog_now;
        let key_out = hardware_interlock_gate(
            self.last_firmware_key_cmd,
            inputs.interlock_closed,
            analog_now,
        );
        let latched = matches!(self.state, SafetyState::LatchedFault(_));
        SafetyOutputs {
            pa_key_active: key_out,
            tr_relay_tx: key_out,
            fault_led: latched || analog_now || !inputs.interlock_closed,
            tot_elapsed_ms: self.tot_elapsed_ms,
            analog_latch_tripped: analog_now,
            physical_interlock_ok: physical_ok,
        }
    }

    fn detect_fault(&self, inputs: &SafetyInputs) -> Option<FaultReason> {
        if inputs.analog_swr_comparator_tripped
            || !inputs.measured_swr.is_finite()
            || inputs.measured_swr >= self.thresholds.analog_trip_swr
        {
            return Some(FaultReason::AnalogSwrTrip);
        }
        if !inputs.interlock_closed {
            return Some(FaultReason::InterlockOpen);
        }
        if inputs.host_heartbeat_age_ms > self.thresholds.max_heartbeat_age_ms {
            return Some(FaultReason::HeartbeatTimeout);
        }
        if !inputs.relay_sense_confirmed {
            return Some(FaultReason::RelaySenseMismatch);
        }
        if inputs.measured_swr > self.thresholds.max_swr {
            return Some(FaultReason::DigitalSwrOverLimit);
        }
        if !inputs.pa_temp_c.is_finite() || inputs.pa_temp_c > self.thresholds.max_temp_c {
            return Some(FaultReason::ThermalOverLimit);
        }
        if inputs.supply_mv < self.thresholds.min_supply_mv
            || inputs.supply_mv > self.thresholds.max_supply_mv
        {
            return Some(FaultReason::SupplyOutOfRange);
        }
        if self.hook.pre_key_check(inputs).is_err() {
            return Some(FaultReason::ExternalHookFault);
        }
        None
    }

    fn build_outputs(&self, inputs: &SafetyInputs) -> SafetyOutputs {
        let physical_ok = inputs.interlock_closed && !self.analog_latch_tripped;
        let key_active = self.state == SafetyState::Transmitting
            && hardware_interlock_gate(
                self.last_firmware_key_cmd,
                inputs.interlock_closed,
                self.analog_latch_tripped,
            );
        let fault_led = matches!(self.state, SafetyState::LatchedFault(_));
        SafetyOutputs {
            pa_key_active: key_active,
            tr_relay_tx: key_active,
            fault_led,
            tot_elapsed_ms: self.tot_elapsed_ms,
            analog_latch_tripped: self.analog_latch_tripped,
            physical_interlock_ok: physical_ok,
        }
    }
}
