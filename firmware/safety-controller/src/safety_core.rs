//! Hardware-independent `#![no_std]` safety state machine matching the `our-safety` contract.

/// Latched or active reason preventing RF keying.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FaultReason {
    HeartbeatTimeout,
    InterlockOpen,
    SwrAnalogTrip,
    SwrThresholdExceeded,
    ThermalOverlimit,
    SupplyVoltageOutOfRange,
    TimeoutTimerExpired,
    RelaySenseMismatch,
    CustomHookFault(u16),
}

/// Finite states of the hardware safety controller.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ControllerState {
    PowerUpOff,
    Disarmed,
    ArmedIdle,
    KeyedDummyLoad,
    KeyedAntenna,
    FaultLatched(FaultReason),
}

/// Sampled digital and analog inputs presented each control tick.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SafetyInputs {
    pub heartbeat_age_ms: u32,
    pub arm_switch_closed: bool,
    pub interlock_loop_closed: bool,
    pub analog_swr_latched: bool,
    pub swr_ratio_x100: u16,
    pub relay_dummy_load_sensed: bool,
    pub relay_antenna_sensed: bool,
    pub requested_route_dummy_load: bool,
    pub pa_temp_deci_c: i16,
    pub supply_mv: u32,
    pub tx_requested: bool,
    pub elapsed_keyed_ms: u32,
}

/// Threshold configuration for the safety controller.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SafetyLimits {
    pub max_heartbeat_age_ms: u32,
    pub max_swr_x100: u16,
    pub max_temp_deci_c: i16,
    pub min_supply_mv: u32,
    pub max_supply_mv: u32,
    pub tot_limit_ms: u32,
}

impl Default for SafetyLimits {
    fn default() -> Self {
        let canonical = our_safety::SafetyThresholds::default();
        Self {
            max_heartbeat_age_ms: canonical.max_heartbeat_age_ms,
            max_swr_x100: (canonical.max_swr * 100.0) as u16,
            max_temp_deci_c: (canonical.max_temp_c * 10.0) as i16,
            min_supply_mv: canonical.min_supply_mv,
            max_supply_mv: canonical.max_supply_mv,
            tot_limit_ms: canonical.tot_limit_ms,
        }
    }
}

/// Hardware pin drive decisions emitted every tick.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KeyingOutputs {
    pub pa_key_asserted: bool,
    pub tr_relay_tx: bool,
    pub dummy_load_relay: bool,
    pub status_led_fault: bool,
    pub status_led_tx: bool,
    pub watchdog_kick_allowed: bool,
}

impl KeyingOutputs {
    /// Returns safe de-energized outputs.
    pub const fn safe_off() -> Self {
        Self {
            pa_key_asserted: false,
            tr_relay_tx: false,
            dummy_load_relay: true,
            status_led_fault: false,
            status_led_tx: false,
            watchdog_kick_allowed: true,
        }
    }
}

/// Deterministic safety state machine enforcing unconditional hardware fault latching.
#[derive(Debug, Clone)]
pub struct SafetyStateMachine {
    state: ControllerState,
    limits: SafetyLimits,
    boot_settling_complete: bool,
}

impl SafetyStateMachine {
    /// Creates a new controller initialized safely to PowerUpOff.
    pub const fn new(limits: SafetyLimits) -> Self {
        Self {
            state: ControllerState::PowerUpOff,
            limits,
            boot_settling_complete: false,
        }
    }

    /// Returns the current controller state.
    pub const fn state(&self) -> ControllerState {
        self.state
    }

    /// Returns whether initial boot settling tick has elapsed.
    pub const fn is_boot_settled(&self) -> bool {
        self.boot_settling_complete
    }

    /// Returns the active limits.
    pub const fn limits(&self) -> SafetyLimits {
        self.limits
    }

    /// Evaluates immediate non-latching and latching hardware faults from inputs.
    pub fn detect_fault(&self, inputs: &SafetyInputs) -> Option<FaultReason> {
        if inputs.analog_swr_latched {
            return Some(FaultReason::SwrAnalogTrip);
        }
        if !inputs.interlock_loop_closed {
            return Some(FaultReason::InterlockOpen);
        }
        if inputs.heartbeat_age_ms > self.limits.max_heartbeat_age_ms {
            return Some(FaultReason::HeartbeatTimeout);
        }
        if inputs.swr_ratio_x100 > self.limits.max_swr_x100 {
            return Some(FaultReason::SwrThresholdExceeded);
        }
        if inputs.pa_temp_deci_c > self.limits.max_temp_deci_c {
            return Some(FaultReason::ThermalOverlimit);
        }
        if inputs.supply_mv < self.limits.min_supply_mv || inputs.supply_mv > self.limits.max_supply_mv {
            return Some(FaultReason::SupplyVoltageOutOfRange);
        }
        if inputs.tx_requested && inputs.elapsed_keyed_ms >= self.limits.tot_limit_ms {
            return Some(FaultReason::TimeoutTimerExpired);
        }
        let both_relays = inputs.relay_dummy_load_sensed && inputs.relay_antenna_sensed;
        let neither_relay = !inputs.relay_dummy_load_sensed && !inputs.relay_antenna_sensed;
        if both_relays || neither_relay {
            return Some(FaultReason::RelaySenseMismatch);
        }
        if inputs.tx_requested {
            let route_matches = if inputs.requested_route_dummy_load {
                inputs.relay_dummy_load_sensed
            } else {
                inputs.relay_antenna_sensed
            };
            if !route_matches {
                return Some(FaultReason::RelaySenseMismatch);
            }
        }
        None
    }

    /// Transitions directly into a latched fault state.
    pub fn latch_fault(&mut self, reason: FaultReason) -> KeyingOutputs {
        self.state = ControllerState::FaultLatched(reason);
        KeyingOutputs {
            pa_key_asserted: false,
            tr_relay_tx: false,
            dummy_load_relay: true,
            status_led_fault: true,
            status_led_tx: false,
            watchdog_kick_allowed: true,
        }
    }

    /// Advances the state machine by one control interval and returns pin drive commands.
    pub fn step(&mut self, inputs: &SafetyInputs) -> KeyingOutputs {
        if let ControllerState::FaultLatched(_) = self.state {
            return KeyingOutputs {
                status_led_fault: true,
                ..KeyingOutputs::safe_off()
            };
        }

        if let Some(reason) = self.detect_fault(inputs) {
            return self.latch_fault(reason);
        }

        if !self.boot_settling_complete {
            self.boot_settling_complete = true;
            if inputs.tx_requested {
                self.state = ControllerState::Disarmed;
                return KeyingOutputs::safe_off();
            }
        }

        if !inputs.arm_switch_closed {
            self.state = ControllerState::Disarmed;
            return KeyingOutputs::safe_off();
        }

        if !inputs.tx_requested {
            self.state = ControllerState::ArmedIdle;
            return KeyingOutputs {
                dummy_load_relay: inputs.requested_route_dummy_load,
                ..KeyingOutputs::safe_off()
            };
        }

        if inputs.requested_route_dummy_load {
            self.state = ControllerState::KeyedDummyLoad;
            KeyingOutputs {
                pa_key_asserted: true,
                tr_relay_tx: true,
                dummy_load_relay: true,
                status_led_fault: false,
                status_led_tx: true,
                watchdog_kick_allowed: true,
            }
        } else {
            self.state = ControllerState::KeyedAntenna;
            KeyingOutputs {
                pa_key_asserted: true,
                tr_relay_tx: true,
                dummy_load_relay: false,
                status_led_fault: false,
                status_led_tx: true,
                watchdog_kick_allowed: true,
            }
        }
    }

    /// Clears a latched fault only when all hardware sensors are healthy and TX is unrequested.
    pub fn manual_reset(&mut self, inputs: &SafetyInputs) -> Result<ControllerState, FaultReason> {
        if inputs.tx_requested {
            return Err(match self.state {
                ControllerState::FaultLatched(reason) => reason,
                _ => FaultReason::InterlockOpen,
            });
        }
        if let Some(active_fault) = self.detect_fault(inputs) {
            self.state = ControllerState::FaultLatched(active_fault);
            return Err(active_fault);
        }
        self.state = if inputs.arm_switch_closed {
            ControllerState::ArmedIdle
        } else {
            ControllerState::Disarmed
        };
        Ok(self.state)
    }
}
