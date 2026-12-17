pub mod calculators;

use our_contracts::{
    utc_now_iso, BandPlanData, BandPlanEntry, HardFloorData, HardwareProfile, PolicyMode,
    WarningLevel,
};
use our_hardfloor::{evaluate_hardfloor, HardFloorQuery, HardFloorVerdict};
use our_planner::{compute_drive_ladder, DriveLadderPlan};
use our_safety::{
    DefaultSafetyHook, SafetyController, SafetyInputs, SafetyOutputs, SafetyState,
    SafetyThresholds,
};
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;

pub use calculators::{
    link_budget, power_budget, rf_exposure_oet65, LinkBudgetInput, LinkBudgetResult,
    PowerBudgetInput, PowerBudgetResult, RfExposureInput, RfExposureResult,
};

pub fn compile_time_variant() -> &'static str {
    #[cfg(feature = "receive-only")]
    {
        return "receive-only";
    }
    #[cfg(all(not(feature = "receive-only"), feature = "classroom"))]
    {
        return "classroom";
    }
    #[cfg(all(
        not(feature = "receive-only"),
        not(feature = "classroom"),
        feature = "strict"
    ))]
    {
        return "strict";
    }
    #[cfg(all(
        not(feature = "receive-only"),
        not(feature = "classroom"),
        not(feature = "strict"),
        feature = "ham"
    ))]
    {
        return "ham";
    }
    #[cfg(all(
        not(feature = "receive-only"),
        not(feature = "classroom"),
        not(feature = "strict"),
        not(feature = "ham"),
        feature = "kiosk"
    ))]
    {
        return "kiosk";
    }
    #[cfg(all(
        not(feature = "receive-only"),
        not(feature = "classroom"),
        not(feature = "strict"),
        not(feature = "ham"),
        not(feature = "kiosk"),
        feature = "tethered"
    ))]
    {
        return "tethered";
    }
    #[cfg(all(
        not(feature = "receive-only"),
        not(feature = "classroom"),
        not(feature = "strict"),
        not(feature = "ham"),
        not(feature = "kiosk"),
        not(feature = "tethered"),
        feature = "simulator"
    ))]
    {
        return "simulator";
    }
    #[cfg(all(
        not(feature = "receive-only"),
        not(feature = "classroom"),
        not(feature = "strict"),
        not(feature = "ham"),
        not(feature = "kiosk"),
        not(feature = "tethered"),
        not(feature = "simulator")
    ))]
    {
        "full"
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TransmitRequest {
    pub center_hz: f64,
    pub occupied_bw_hz: f64,
    pub mode: String,
    pub desired_power_w: f64,
    pub lo_freq_hz: Option<f64>,
    pub image_freq_hz: Option<f64>,
    pub antenna_gain_dbi: f64,
    pub duty_cycle: f64,
    pub dummy_load_verified: bool,
    pub in_simulator: bool,
    pub enforce_hardfloor_in_simulator: bool,
    pub policy_mode: PolicyMode,
    pub station_identifier: String,
    pub operator_power_ceiling_w: Option<f64>,
    pub typed_confirm_token: Option<String>,
    pub lpf_missing_confirmed: bool,
    pub is_broadband_noise_or_sweep: bool,
    pub silence_advisories: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TransmitVerdict {
    pub allowed: bool,
    pub tx_active: bool,
    pub compile_variant: String,
    pub blocked_by: Option<String>,
    pub hardfloor: Option<HardFloorVerdict>,
    pub drive_ladder: Option<DriveLadderPlan>,
    pub rf_exposure: RfExposureResult,
    pub band_matches: Vec<BandPlanEntry>,
    pub requires_typed_confirm: bool,
    pub warnings: Vec<String>,
    pub safety_state: SafetyState,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TxAuditEntry {
    pub id: u64,
    pub timestamp: String,
    pub center_hz: f64,
    pub power_w: f64,
    pub mode: String,
    pub station_identifier: String,
    pub dummy_load_verified: bool,
    pub in_simulator: bool,
    pub allowed: bool,
    pub blocked_by: Option<String>,
}

pub struct TransmitService {
    hardfloor: HardFloorData,
    bandplan: BandPlanData,
    safety: SafetyController<DefaultSafetyHook>,
    audit_log: VecDeque<TxAuditEntry>,
    next_audit_id: u64,
    tx_active: bool,
    active_power_w: f64,
    active_freq_hz: f64,
    runtime_variant: String,
    operator_licence_class: Option<String>,
}

fn variant_restrictiveness(name: &str) -> u8 {
    match name {
        "receive-only" => 7,
        "classroom" => 6,
        "kiosk" => 5,
        "strict" => 4,
        "ham" => 3,
        "tethered" => 2,
        "simulator" => 1,
        _ => 0,
    }
}

impl TransmitService {
    pub fn new(hardfloor: HardFloorData, bandplan: BandPlanData) -> Self {
        let mut safety = SafetyController::new(SafetyThresholds::default(), DefaultSafetyHook);
        safety.evaluate(&SafetyInputs::default());
        Self {
            hardfloor,
            bandplan,
            safety,
            audit_log: VecDeque::with_capacity(512),
            next_audit_id: 1,
            tx_active: false,
            active_power_w: 0.0,
            active_freq_hz: 0.0,
            runtime_variant: compile_time_variant().to_string(),
            operator_licence_class: None,
        }
    }

    pub fn set_bandplan(&mut self, bandplan: BandPlanData) {
        self.bandplan = bandplan;
    }

    pub fn bandplan(&self) -> &BandPlanData {
        &self.bandplan
    }

    pub fn set_operator_licence(&mut self, licence_class: Option<String>) {
        self.operator_licence_class = licence_class;
    }

    pub fn set_runtime_variant(&mut self, variant: String) {
        let compiled = compile_time_variant();
        if variant_restrictiveness(&variant) >= variant_restrictiveness(compiled) {
            self.runtime_variant = variant;
        } else {
            self.runtime_variant = compiled.to_string();
        }
    }

    pub fn effective_variant(&self) -> String {
        let compiled = compile_time_variant();
        if variant_restrictiveness(&self.runtime_variant) > variant_restrictiveness(compiled) {
            self.runtime_variant.clone()
        } else {
            compiled.to_string()
        }
    }

    pub fn safety_state(&self) -> SafetyState {
        self.safety.state()
    }

    pub fn safety_controller(&self) -> &SafetyController<DefaultSafetyHook> {
        &self.safety
    }

    pub fn safety_controller_mut(&mut self) -> &mut SafetyController<DefaultSafetyHook> {
        &mut self.safety
    }

    pub fn is_tx_active(&self) -> bool {
        self.tx_active
    }

    pub fn active_power_w(&self) -> f64 {
        self.active_power_w
    }

    pub fn active_freq_hz(&self) -> f64 {
        self.active_freq_hz
    }

    pub fn audit_log(&self) -> Vec<TxAuditEntry> {
        self.audit_log.iter().cloned().collect()
    }

    pub fn unkey(&mut self, inputs: &SafetyInputs) -> SafetyOutputs {
        self.tx_active = false;
        self.active_power_w = 0.0;
        let off_in = SafetyInputs {
            tx_request: false,
            ..*inputs
        };
        self.safety.evaluate(&off_in)
    }

    pub fn step_safety(&mut self, inputs: &SafetyInputs) -> SafetyOutputs {
        let out = self.safety.evaluate(inputs);
        if matches!(self.safety.state(), SafetyState::LatchedFault(_))
            || (!out.pa_key_active && self.active_power_w > 0.05)
        {
            self.tx_active = false;
            self.active_power_w = 0.0;
        }
        out
    }

    pub fn reset_safety_fault(&mut self, base_inputs: &SafetyInputs) -> SafetyOutputs {
        let reset_in = SafetyInputs {
            arm_switch_on: false,
            tx_request: false,
            manual_reset_pressed: true,
            ..*base_inputs
        };
        self.tx_active = false;
        self.active_power_w = 0.0;
        self.safety.evaluate(&reset_in)
    }

    pub fn preflight(
        &self,
        req: &TransmitRequest,
        sdr: &HardwareProfile,
        amplifier: Option<&HardwareProfile>,
        filter: Option<&HardwareProfile>,
    ) -> TransmitVerdict {
        self.evaluate_internal(req, sdr, amplifier, filter, false).0
    }

    pub fn evaluate_and_key(
        &mut self,
        req: &TransmitRequest,
        sdr: &HardwareProfile,
        amplifier: Option<&HardwareProfile>,
        filter: Option<&HardwareProfile>,
        safety_inputs: &SafetyInputs,
    ) -> TransmitVerdict {
        #[cfg(feature = "receive-only")]
        {
            let _ = (sdr, amplifier, filter, safety_inputs);
            let exposure = rf_exposure_oet65(&RfExposureInput {
                power_w: 0.0,
                antenna_gain_dbi: req.antenna_gain_dbi,
                freq_hz: req.center_hz,
                ground_reflection: true,
                duty_cycle: req.duty_cycle,
            });
            let verdict = TransmitVerdict {
                allowed: false,
                tx_active: false,
                compile_variant: compile_time_variant().to_string(),
                blocked_by: Some("receive_only_build".to_string()),
                hardfloor: None,
                drive_ladder: None,
                rf_exposure: exposure,
                band_matches: Vec::new(),
                requires_typed_confirm: false,
                warnings: vec!["Transmit disabled in receive-only build.".to_string()],
                safety_state: self.safety.state(),
            };
            self.push_audit(req, &verdict);
            return verdict;
        }

        #[cfg(not(feature = "receive-only"))]
        {
            let (mut verdict, _ok) = self.evaluate_internal(req, sdr, amplifier, filter, true);
            if !verdict.allowed {
                self.tx_active = false;
                self.active_power_w = 0.0;
                self.push_audit(req, &verdict);
                return verdict;
            }

            // Gate 5: Hardware Safety Controller (mandatory above P0 = 0.05 W, faults checked always)
            let above_p0 = req.desired_power_w > 0.05;
            let key_in = SafetyInputs {
                tx_request: true,
                route_is_dummy_load: req.dummy_load_verified,
                ..*safety_inputs
            };
            let safety_out = self.safety.evaluate(&key_in);
            verdict.safety_state = self.safety.state();

            if matches!(self.safety.state(), SafetyState::LatchedFault(_)) {
                verdict.allowed = false;
                verdict.tx_active = false;
                verdict.blocked_by = Some("safety_controller_fault".to_string());
                verdict.warnings.push(format!(
                    "Safety Controller latched fault: {:?}. Manual reset required.",
                    self.safety.state()
                ));
            } else if above_p0 && !safety_out.pa_key_active {
                verdict.allowed = false;
                verdict.tx_active = false;
                verdict.blocked_by = Some("safety_controller_disarmed".to_string());
                verdict.warnings.push(
                    "Above P0 (>50 mW) transmission requires Hardware Safety Controller Arm ON and closed interlock."
                        .to_string(),
                );
            } else {
                self.tx_active = true;
                self.active_power_w = req.desired_power_w;
                self.active_freq_hz = req.center_hz;
                verdict.tx_active = true;
            }

            self.push_audit(req, &verdict);
            verdict
        }
    }

    fn evaluate_internal(
        &self,
        req: &TransmitRequest,
        sdr: &HardwareProfile,
        amplifier: Option<&HardwareProfile>,
        filter: Option<&HardwareProfile>,
        _for_key: bool,
    ) -> (TransmitVerdict, bool) {
        let variant = self.effective_variant();
        let mut warnings = Vec::new();

        let params_valid = req.center_hz.is_finite()
            && req.center_hz >= 500.0
            && req.occupied_bw_hz.is_finite()
            && req.occupied_bw_hz >= 0.0
            && req.desired_power_w.is_finite()
            && req.desired_power_w > 0.0
            && req.antenna_gain_dbi.is_finite()
            && req.duty_cycle.is_finite();

        let exposure = rf_exposure_oet65(&RfExposureInput {
            power_w: if params_valid { req.desired_power_w } else { 0.0 },
            antenna_gain_dbi: if req.antenna_gain_dbi.is_finite() {
                req.antenna_gain_dbi
            } else {
                0.0
            },
            freq_hz: if params_valid { req.center_hz } else { 1_000_000.0 },
            ground_reflection: true,
            duty_cycle: if req.duty_cycle.is_finite() {
                req.duty_cycle
            } else {
                1.0
            },
        });

        if !params_valid {
            return (
                TransmitVerdict {
                    allowed: false,
                    tx_active: false,
                    compile_variant: variant,
                    blocked_by: Some("invalid_parameters".to_string()),
                    hardfloor: None,
                    drive_ladder: None,
                    rf_exposure: exposure,
                    band_matches: Vec::new(),
                    requires_typed_confirm: false,
                    warnings: vec!["Invalid non-finite or out-of-range frequency/power/bandwidth parameters.".to_string()],
                    safety_state: self.safety.state(),
                },
                false,
            );
        }

        let half_bw = req.occupied_bw_hz * 0.5;
        let tx_min = req.center_hz - half_bw;
        let tx_max = req.center_hz + half_bw;
        let band_matches: Vec<BandPlanEntry> = self
            .bandplan
            .entries
            .iter()
            .filter(|e| tx_min <= e.max_hz && tx_max >= e.min_hz)
            .cloned()
            .collect();

        // Gate 1: Variant & Policy
        if variant == "receive-only" || req.policy_mode == PolicyMode::ReceiveOnly {
            return (
                TransmitVerdict {
                    allowed: false,
                    tx_active: false,
                    compile_variant: variant,
                    blocked_by: Some("policy_receive_only".to_string()),
                    hardfloor: None,
                    drive_ladder: None,
                    rf_exposure: exposure,
                    band_matches,
                    requires_typed_confirm: false,
                    warnings: vec!["Policy or build variant is receive-only.".to_string()],
                    safety_state: self.safety.state(),
                },
                false,
            );
        }

        let is_classroom = variant == "classroom" || req.policy_mode == PolicyMode::Classroom;
        if is_classroom && !req.in_simulator {
            return (
                TransmitVerdict {
                    allowed: false,
                    tx_active: false,
                    compile_variant: variant,
                    blocked_by: Some("policy_classroom_sim_only".to_string()),
                    hardfloor: None,
                    drive_ladder: None,
                    rf_exposure: exposure,
                    band_matches,
                    requires_typed_confirm: false,
                    warnings: vec!["Classroom mode allows transmission only inside OUR-Sim.".to_string()],
                    safety_state: self.safety.state(),
                },
                false,
            );
        }

        // Gate 2: Hard Floor
        let hf_verdict = evaluate_hardfloor(
            &self.hardfloor,
            &HardFloorQuery {
                center_hz: req.center_hz,
                occupied_bw_hz: req.occupied_bw_hz,
                lo_freq_hz: req.lo_freq_hz,
                image_freq_hz: req.image_freq_hz,
                dummy_load_verified: req.dummy_load_verified,
                in_simulator: req.in_simulator,
                enforce_in_simulator: req.enforce_hardfloor_in_simulator,
            },
        );
        if !hf_verdict.allowed {
            let cites: Vec<String> = hf_verdict
                .hits
                .iter()
                .map(|h| format!("{} ({})", h.entry_name, h.citation))
                .collect();
            warnings.push(format!("HARD FLOOR BLOCK: {}", cites.join("; ")));
            return (
                TransmitVerdict {
                    allowed: false,
                    tx_active: false,
                    compile_variant: variant,
                    blocked_by: Some("hard_floor".to_string()),
                    hardfloor: Some(hf_verdict),
                    drive_ladder: None,
                    rf_exposure: exposure,
                    band_matches,
                    requires_typed_confirm: false,
                    warnings,
                    safety_state: self.safety.state(),
                },
                false,
            );
        } else if hf_verdict.would_block {
            let reason_label = match hf_verdict.exempt_reason {
                Some(our_hardfloor::ExemptReason::DummyLoadVerified) => {
                    "verified 50 Ohm dummy load route"
                }
                Some(our_hardfloor::ExemptReason::SimulatorMode) => "closed simulator mode",
                None => "test override",
            };
            warnings.push(format!(
                "Hard Floor WOULD BLOCK on open antenna (exempt in {}).",
                reason_label
            ));
        }

        // Gate 1b: Callsign & Licence Gate when configured outside simulator (#5)
        if !req.in_simulator {
            let sid = req.station_identifier.trim();
            if sid.is_empty() || sid.eq_ignore_ascii_case("OUR-SIM") || sid.eq_ignore_ascii_case("OUR-BENCH") {
                warnings.push("Valid operator callsign / station_identifier is required before real RF transmit.".to_string());
                return (
                    TransmitVerdict {
                        allowed: false,
                        tx_active: false,
                        compile_variant: variant,
                        blocked_by: Some("station_id_required".to_string()),
                        hardfloor: Some(hf_verdict),
                        drive_ladder: None,
                        rf_exposure: exposure,
                        band_matches,
                        requires_typed_confirm: false,
                        warnings,
                        safety_state: self.safety.state(),
                    },
                    false,
                );
            }
            if let Some(ref lic_raw) = self.operator_licence_class {
                let lic = lic_raw.trim().to_ascii_lowercase();
                let requires_amateur_lic = band_matches.iter().any(|b| b.service == "amateur");
                if requires_amateur_lic && (lic.is_empty() || lic == "unlicensed") {
                    warnings.push("Licensed operator class (e.g. technician/general/extra/full) is required for real amateur transmit.".to_string());
                    return (
                        TransmitVerdict {
                            allowed: false,
                            tx_active: false,
                            compile_variant: variant,
                            blocked_by: Some("licence_class_required".to_string()),
                            hardfloor: Some(hf_verdict),
                            drive_ladder: None,
                            rf_exposure: exposure,
                            band_matches,
                            requires_typed_confirm: false,
                            warnings,
                            safety_state: self.safety.state(),
                        },
                        false,
                    );
                }
            }
        }

        // Strict policy requires full containment in an allowed band within power cap
        let is_strict = (variant == "strict" || req.policy_mode == PolicyMode::Strict)
            && !req.in_simulator;
        if is_strict {
            let blocked_overlap = band_matches.iter().any(|b| !b.tx_allowed_in_strict);
            let containing_allowed: Vec<&BandPlanEntry> = band_matches
                .iter()
                .filter(|b| b.tx_allowed_in_strict && tx_min >= b.min_hz && tx_max <= b.max_hz)
                .collect();
            let strict_ok = !blocked_overlap && !containing_allowed.is_empty();
            if !strict_ok {
                warnings.push("Strict mode blocks transmit unless signal bandwidth lies strictly inside an allowed regional allocation.".to_string());
                return (
                    TransmitVerdict {
                        allowed: false,
                        tx_active: false,
                        compile_variant: variant,
                        blocked_by: Some("policy_strict_bandplan".to_string()),
                        hardfloor: Some(hf_verdict),
                        drive_ladder: None,
                        rf_exposure: exposure,
                        band_matches,
                        requires_typed_confirm: false,
                        warnings,
                        safety_state: self.safety.state(),
                    },
                    false,
                );
            }
            if let Some(band_cap_w) = containing_allowed
                .iter()
                .map(|b| b.typical_max_power_w)
                .filter(|&p| p > 0.0)
                .reduce(f64::min)
            {
                if req.desired_power_w > band_cap_w + 1e-6 {
                    warnings.push(format!(
                        "Requested {:.2} W exceeds regional allocation limit {:.2} W in Strict mode.",
                        req.desired_power_w, band_cap_w
                    ));
                    return (
                        TransmitVerdict {
                            allowed: false,
                            tx_active: false,
                            compile_variant: variant,
                            blocked_by: Some("policy_strict_power_limit".to_string()),
                            hardfloor: Some(hf_verdict),
                            drive_ladder: None,
                            rf_exposure: exposure,
                            band_matches,
                            requires_typed_confirm: false,
                            warnings,
                            safety_state: self.safety.state(),
                        },
                        false,
                    );
                }
            }
        }

        // Operator optional Expert ceiling
        if let Some(ceiling) = req.operator_power_ceiling_w {
            if req.desired_power_w > ceiling + 1e-6 {
                warnings.push(format!(
                    "Requested {:.2} W exceeds operator ceiling {:.2} W.",
                    req.desired_power_w, ceiling
                ));
                return (
                    TransmitVerdict {
                        allowed: false,
                        tx_active: false,
                        compile_variant: variant,
                        blocked_by: Some("operator_power_ceiling".to_string()),
                        hardfloor: Some(hf_verdict),
                        drive_ladder: None,
                        rf_exposure: exposure,
                        band_matches,
                        requires_typed_confirm: false,
                        warnings,
                        safety_state: self.safety.state(),
                    },
                    false,
                );
            }
        }

        // Gate 3: Drive Ladder & LPF
        let drive = compute_drive_ladder(
            req.center_hz,
            req.desired_power_w,
            sdr,
            amplifier,
            filter,
        );
        if !drive.feasible {
            if let Some(ref reason) = drive.refusal_reason {
                warnings.push(reason.clone());
            }
            return (
                TransmitVerdict {
                    allowed: false,
                    tx_active: false,
                    compile_variant: variant,
                    blocked_by: Some("drive_ladder".to_string()),
                    hardfloor: Some(hf_verdict),
                    drive_ladder: Some(drive),
                    rf_exposure: exposure,
                    band_matches,
                    requires_typed_confirm: false,
                    warnings,
                    safety_state: self.safety.state(),
                },
                false,
            );
        }
        if !drive.lpf_ok && !req.lpf_missing_confirmed && !req.in_simulator {
            warnings.push(
                "No band-matched LPF engaged; confirm harmonic risk before keying.".to_string(),
            );
            return (
                TransmitVerdict {
                    allowed: false,
                    tx_active: false,
                    compile_variant: variant,
                    blocked_by: Some("missing_lpf_confirm".to_string()),
                    hardfloor: Some(hf_verdict),
                    drive_ladder: Some(drive),
                    rf_exposure: exposure,
                    band_matches,
                    requires_typed_confirm: true,
                    warnings,
                    safety_state: self.safety.state(),
                },
                false,
            );
        }

        // Gate 4: Safety-of-life advisory & noise/sweep typed confirmation
        let safety_of_life_confirm = !req.in_simulator
            && !req.dummy_load_verified
            && band_matches.iter().any(|b| b.requires_typed_confirm);
        let noise_confirm =
            req.is_broadband_noise_or_sweep && !req.dummy_load_verified && !req.in_simulator;
        let requires_typed_confirm = safety_of_life_confirm || noise_confirm;

        if !req.silence_advisories {
            for b in &band_matches {
                if b.warning_level != WarningLevel::None {
                    warnings.push(format!("{}: {}", b.name, b.warning_text));
                }
            }
        }

        if requires_typed_confirm {
            let confirmed = req
                .typed_confirm_token
                .as_deref()
                .map(|t| t.trim().eq_ignore_ascii_case("CONFIRM"))
                .unwrap_or(false);
            if !confirmed {
                warnings.push(
                    "Typed confirmation ('CONFIRM') required for sensitive/safety-of-life band or broadband sweep."
                        .to_string(),
                );
                return (
                    TransmitVerdict {
                        allowed: false,
                        tx_active: false,
                        compile_variant: variant,
                        blocked_by: Some("typed_confirmation_required".to_string()),
                        hardfloor: Some(hf_verdict),
                        drive_ladder: Some(drive),
                        rf_exposure: exposure,
                        band_matches,
                        requires_typed_confirm: true,
                        warnings,
                        safety_state: self.safety.state(),
                    },
                    false,
                );
            }
        }

        (
            TransmitVerdict {
                allowed: true,
                tx_active: false,
                compile_variant: variant,
                blocked_by: None,
                hardfloor: Some(hf_verdict),
                drive_ladder: Some(drive),
                rf_exposure: exposure,
                band_matches,
                requires_typed_confirm,
                warnings,
                safety_state: self.safety.state(),
            },
            true,
        )
    }

    fn push_audit(&mut self, req: &TransmitRequest, verdict: &TransmitVerdict) {
        if self.audit_log.len() >= 512 {
            self.audit_log.pop_front();
        }
        let id = self.next_audit_id;
        self.next_audit_id += 1;
        self.audit_log.push_back(TxAuditEntry {
            id,
            timestamp: utc_now_iso(),
            center_hz: req.center_hz,
            power_w: req.desired_power_w,
            mode: req.mode.clone(),
            station_identifier: req.station_identifier.clone(),
            dummy_load_verified: req.dummy_load_verified,
            in_simulator: req.in_simulator,
            allowed: verdict.allowed,
            blocked_by: verdict.blocked_by.clone(),
        });
    }
}
