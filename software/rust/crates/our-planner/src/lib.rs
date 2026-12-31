use our_contracts::{HardwareKind, HardwareProfile, TaskDirection, TaskRecipe};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AntennaSuitability {
    Good,
    Weak,
    WontWork,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AntennaScore {
    pub score: AntennaSuitability,
    pub reason: String,
    pub expected_swr: Option<f64>,
    pub recommended_port: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DriveLadderPlan {
    pub feasible: bool,
    pub sdr_output_dbm: f64,
    pub required_attenuator_db: f64,
    pub amp_input_dbm: f64,
    pub expected_output_w: f64,
    pub lpf_required: bool,
    pub lpf_ok: bool,
    #[serde(default)]
    pub outside_amplifier_range: bool,
    pub warnings: Vec<String>,
    pub refusal_reason: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SignalChainPlan {
    pub feasible: bool,
    pub status_chip: String,
    pub true_freq_hz: f64,
    pub sample_rate_hz: f64,
    pub clock_ppm: f64,
    pub antenna_score: AntennaScore,
    pub drive_ladder: Option<DriveLadderPlan>,
    pub stage_order: Vec<String>,
    pub warnings: Vec<String>,
    pub suggested_addons: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScoredTask {
    pub task: TaskRecipe,
    pub antenna_score: AntennaScore,
    pub sdr_in_range: bool,
    pub status_chip: String,
}

pub struct SignalChainRequest<'a> {
    pub freq_hz: f64,
    pub mode: &'a str,
    pub direction: TaskDirection,
    pub desired_tx_power_w: f64,
    pub dummy_load_engaged: bool,
    pub sdr: &'a HardwareProfile,
    pub antenna: &'a HardwareProfile,
    pub amplifier: Option<&'a HardwareProfile>,
    pub filter: Option<&'a HardwareProfile>,
    pub lna: Option<&'a HardwareProfile>,
}

pub fn score_antenna(antenna: &HardwareProfile, freq_hz: f64, is_tx: bool) -> AntennaScore {
    let port = antenna.connector.clone();
    if is_tx && !antenna.can_tx.unwrap_or(false) {
        return AntennaScore {
            score: AntennaSuitability::WontWork,
            reason: format!("{} is receive-only and cannot handle transmit RF.", antenna.name),
            expected_swr: antenna.expected_swr,
            recommended_port: port,
        };
    }

    if freq_hz >= antenna.min_hz && freq_hz <= antenna.max_hz {
        return AntennaScore {
            score: AntennaSuitability::Good,
            reason: format!(
                "{} covers {:.3} MHz cleanly (rated {:.3}-{:.3} MHz).",
                antenna.name,
                freq_hz / 1e6,
                antenna.min_hz / 1e6,
                antenna.max_hz / 1e6
            ),
            expected_swr: antenna.expected_swr,
            recommended_port: port,
        };
    }

    if freq_hz >= antenna.min_hz * 0.5 && freq_hz <= antenna.max_hz * 1.5 {
        return AntennaScore {
            score: AntennaSuitability::Weak,
            reason: format!(
                "{} is outside its design band ({:.3}-{:.3} MHz); reduced gain and higher SWR expected.",
                antenna.name,
                antenna.min_hz / 1e6,
                antenna.max_hz / 1e6
            ),
            expected_swr: antenna.expected_swr.map(|s| s * 1.8),
            recommended_port: port,
        };
    }

    AntennaScore {
        score: AntennaSuitability::WontWork,
        reason: format!(
            "{} is far outside its {:.3}-{:.3} MHz range at {:.3} MHz.",
            antenna.name,
            antenna.min_hz / 1e6,
            antenna.max_hz / 1e6,
            freq_hz / 1e6
        ),
        expected_swr: antenna.expected_swr.map(|s| s * 3.0),
        recommended_port: port,
    }
}

pub fn compute_drive_ladder(
    freq_hz: f64,
    desired_power_w: f64,
    sdr: &HardwareProfile,
    amplifier: Option<&HardwareProfile>,
    filter: Option<&HardwareProfile>,
) -> DriveLadderPlan {
    let mut warnings = Vec::new();
    if !freq_hz.is_finite() || !desired_power_w.is_finite() || freq_hz < 500.0 || desired_power_w < 0.0 {
        return DriveLadderPlan {
            feasible: false,
            sdr_output_dbm: -100.0,
            required_attenuator_db: 0.0,
            amp_input_dbm: -100.0,
            expected_output_w: 0.0,
            lpf_required: false,
            lpf_ok: false,
            outside_amplifier_range: false,
            warnings,
            refusal_reason: Some("Invalid non-finite or negative frequency/power parameters.".to_string()),
        };
    }
    if !sdr.can_tx.unwrap_or(false) {
        return DriveLadderPlan {
            feasible: false,
            sdr_output_dbm: -100.0,
            required_attenuator_db: 0.0,
            amp_input_dbm: -100.0,
            expected_output_w: 0.0,
            lpf_required: false,
            lpf_ok: false,
            outside_amplifier_range: false,
            warnings,
            refusal_reason: Some(format!("{} is a receive-only SDR.", sdr.name)),
        };
    }
    if freq_hz < sdr.min_hz || freq_hz > sdr.max_hz {
        return DriveLadderPlan {
            feasible: false,
            sdr_output_dbm: -100.0,
            required_attenuator_db: 0.0,
            amp_input_dbm: -100.0,
            expected_output_w: 0.0,
            lpf_required: false,
            lpf_ok: false,
            outside_amplifier_range: false,
            warnings,
            refusal_reason: Some(format!(
                "Frequency {:.3} MHz outside {} tuning range ({:.3}-{:.3} MHz).",
                freq_hz / 1e6,
                sdr.name,
                sdr.min_hz / 1e6,
                sdr.max_hz / 1e6
            )),
        };
    }

    let sdr_max_w = sdr.tx_power_max_w.unwrap_or(0.01).max(1e-6);
    let sdr_max_dbm = watts_to_dbm(sdr_max_w);
    if let Some(f) = filter {
        if f.can_tx == Some(false) {
            return DriveLadderPlan {
                feasible: false,
                sdr_output_dbm: sdr_max_dbm,
                required_attenuator_db: 0.0,
                amp_input_dbm: -100.0,
                expected_output_w: 0.0,
                lpf_required: true,
                lpf_ok: false,
                outside_amplifier_range: false,
                warnings,
                refusal_reason: Some(format!("{} is a receive-only filter and cannot be placed in TX path.", f.name)),
            };
        }
        if let Some(rating_w) = f.power_rating_w {
            if desired_power_w > rating_w + 1e-6 {
                return DriveLadderPlan {
                    feasible: false,
                    sdr_output_dbm: sdr_max_dbm,
                    required_attenuator_db: 0.0,
                    amp_input_dbm: -100.0,
                    expected_output_w: 0.0,
                    lpf_required: true,
                    lpf_ok: false,
                    outside_amplifier_range: false,
                    warnings,
                    refusal_reason: Some(format!(
                        "Requested {:.2} W exceeds {} power rating {:.2} W.",
                        desired_power_w, f.name, rating_w
                    )),
                };
            }
        }
    }
    let lpf_ok = filter
        .map(|f| {
            f.kind == HardwareKind::Filter
                && f.can_tx.unwrap_or(false)
                && freq_hz >= f.min_hz
                && freq_hz <= f.max_hz
                && f.power_rating_w.unwrap_or(0.0) >= desired_power_w
        })
        .unwrap_or(false);

    let Some(amp) = amplifier else {
        let clamped_w = desired_power_w.min(sdr_max_w);
        if desired_power_w > sdr_max_w + 1e-6 {
            return DriveLadderPlan {
                feasible: false,
                sdr_output_dbm: sdr_max_dbm,
                required_attenuator_db: 0.0,
                amp_input_dbm: sdr_max_dbm,
                expected_output_w: sdr_max_w,
                lpf_required: true,
                lpf_ok,
                outside_amplifier_range: false,
                warnings,
                refusal_reason: Some(format!(
                    "Requested {:.2} W exceeds {} bare SDR max {:.3} W; add an amplifier.",
                    desired_power_w, sdr.name, sdr_max_w
                )),
            };
        }
        if !lpf_ok {
            warnings.push(
                "No transmit-rated harmonic LPF selected; raw SDR output contains harmonics."
                    .to_string(),
            );
        }
        return DriveLadderPlan {
            feasible: true,
            sdr_output_dbm: watts_to_dbm(clamped_w),
            required_attenuator_db: 0.0,
            amp_input_dbm: watts_to_dbm(clamped_w),
            expected_output_w: clamped_w,
            lpf_required: true,
            lpf_ok,
            outside_amplifier_range: false,
            warnings,
            refusal_reason: None,
        };
    };

    if freq_hz < amp.min_hz || freq_hz > amp.max_hz {
        return DriveLadderPlan {
            feasible: false,
            sdr_output_dbm: sdr_max_dbm,
            required_attenuator_db: 0.0,
            amp_input_dbm: -100.0,
            expected_output_w: 0.0,
            lpf_required: true,
            lpf_ok,
            outside_amplifier_range: true,
            warnings,
            refusal_reason: Some(format!(
                "Frequency {:.3} MHz outside {} range ({:.3}-{:.3} MHz).",
                freq_hz / 1e6,
                amp.name,
                amp.min_hz / 1e6,
                amp.max_hz / 1e6
            )),
        };
    }

    let amp_max_w = amp.tx_power_max_w.unwrap_or(0.0);
    let eff_ceiling = match (amp.dc_input_w, amp.efficiency) {
        (Some(dc), Some(eff)) => dc * eff,
        _ => amp_max_w,
    };
    let safe_max_w = amp_max_w.min(eff_ceiling);

    if desired_power_w > safe_max_w + 1e-6 {
        return DriveLadderPlan {
            feasible: false,
            sdr_output_dbm: sdr_max_dbm,
            required_attenuator_db: 0.0,
            amp_input_dbm: -100.0,
            expected_output_w: safe_max_w,
            lpf_required: true,
            lpf_ok,
            outside_amplifier_range: false,
            warnings,
            refusal_reason: Some(format!(
                "Requested {:.1} W exceeds {} rated/efficiency limit {:.1} W.",
                desired_power_w, amp.name, safe_max_w
            )),
        };
    }

    let gain_db = amp.gain_db.unwrap_or(10.0);
    let target_dbm = watts_to_dbm(desired_power_w.max(1e-4));
    let mut needed_drive_dbm = target_dbm - gain_db;
    if let Some(req_drive) = amp.required_drive_dbm {
        if needed_drive_dbm > req_drive + 3.0 {
            warnings.push(format!(
                "{} nominal full-rated drive is {:.1} dBm.",
                amp.name, req_drive
            ));
        }
        needed_drive_dbm = needed_drive_dbm.min(req_drive);
    }
    let max_in_dbm = amp.max_input_drive_dbm.unwrap_or(40.0);
    if needed_drive_dbm > max_in_dbm {
        return DriveLadderPlan {
            feasible: false,
            sdr_output_dbm: sdr_max_dbm,
            required_attenuator_db: 0.0,
            amp_input_dbm: needed_drive_dbm,
            expected_output_w: safe_max_w,
            lpf_required: true,
            lpf_ok,
            outside_amplifier_range: false,
            warnings,
            refusal_reason: Some(format!(
                "Needed drive {:.1} dBm exceeds {} max input {:.1} dBm.",
                needed_drive_dbm, amp.name, max_in_dbm
            )),
        };
    }

    if needed_drive_dbm > sdr_max_dbm + 0.5 {
        return DriveLadderPlan {
            feasible: false,
            sdr_output_dbm: sdr_max_dbm,
            required_attenuator_db: 0.0,
            amp_input_dbm: sdr_max_dbm,
            expected_output_w: dbm_to_watts(sdr_max_dbm + gain_db),
            lpf_required: true,
            lpf_ok,
            outside_amplifier_range: false,
            warnings,
            refusal_reason: Some(format!(
                "{} needs {:.1} dBm drive, but {} max output is {:.1} dBm (insert driver stage).",
                amp.name, needed_drive_dbm, sdr.name, sdr_max_dbm
            )),
        };
    }

    let atten_db = (sdr_max_dbm - needed_drive_dbm).max(0.0);
    if !lpf_ok {
        warnings.push(
            "No band-matched transmit LPF engaged; harmonic suppression check required.".to_string(),
        );
    }

    DriveLadderPlan {
        feasible: true,
        sdr_output_dbm: sdr_max_dbm,
        required_attenuator_db: atten_db,
        amp_input_dbm: needed_drive_dbm,
        expected_output_w: desired_power_w,
        lpf_required: true,
        lpf_ok,
        outside_amplifier_range: false,
        warnings,
        refusal_reason: None,
    }
}

pub fn plan_signal_chain(req: &SignalChainRequest<'_>) -> SignalChainPlan {
    let mut warnings = Vec::new();
    let mut suggested_addons = Vec::new();
    let is_tx = matches!(req.direction, TaskDirection::Tx | TaskDirection::Trx);

    let sdr_ok = req.freq_hz >= req.sdr.min_hz && req.freq_hz <= req.sdr.max_hz;
    if !sdr_ok {
        if req.freq_hz < req.sdr.min_hz {
            suggested_addons.push(
                "Add HF/LF upconverter or Airspy HF+ Discovery / SDRplay RSPdx-R2 for coverage below SDR minimum."
                    .to_string(),
            );
        } else {
            suggested_addons.push(
                "Add LNB downconverter or wideband transceiver (HackRF Pro / ADALM-Pluto)."
                    .to_string(),
            );
        }
        warnings.push(format!(
            "Target {:.3} MHz is outside {} tuning range ({:.3}-{:.3} MHz).",
            req.freq_hz / 1e6,
            req.sdr.name,
            req.sdr.min_hz / 1e6,
            req.sdr.max_hz / 1e6
        ));
    }

    let ant_score = if req.dummy_load_engaged && is_tx {
        AntennaScore {
            score: AntennaSuitability::Good,
            reason: "Dummy load engaged for safe bench transmit verification.".to_string(),
            expected_swr: Some(1.05),
            recommended_port: "N-type (Dummy Load)".to_string(),
        }
    } else {
        score_antenna(req.antenna, req.freq_hz, is_tx)
    };

    if ant_score.score == AntennaSuitability::WontWork {
        warnings.push(ant_score.reason.clone());
    }

    if let Some(flt) = req.filter {
        if flt.id == "flt_fm_notch" && (88_000_000.0..=108_000_000.0).contains(&req.freq_hz) {
            warnings.push(
                "FM notch filter attenuates 88-108 MHz; bypass it when listening to FM broadcast."
                    .to_string(),
            );
        }
    }

    let sdr_bias_v = req.sdr.bias_tee_v.unwrap_or(0.0);
    if let Some(ant_bias) = req.antenna.bias_tee_v {
        if ant_bias > sdr_bias_v + 0.1 {
            warnings.push(format!(
                "{} needs {:.1} V bias tee, but {} supplies {:.1} V; use external injector.",
                req.antenna.name, ant_bias, req.sdr.name, sdr_bias_v
            ));
        }
    }
    if let Some(lna) = req.lna {
        if let Some(lna_bias) = lna.bias_tee_v {
            if lna_bias > sdr_bias_v + 0.1 {
                warnings.push(format!(
                    "{} needs {:.1} V bias tee; external bias injector required.",
                    lna.name, lna_bias
                ));
            }
        }
    }

    let drive_ladder = if is_tx {
        let dl = compute_drive_ladder(
            req.freq_hz,
            req.desired_tx_power_w,
            req.sdr,
            req.amplifier,
            req.filter,
        );
        warnings.extend(dl.warnings.clone());
        if let Some(ref r) = dl.refusal_reason {
            warnings.push(r.clone());
        }
        Some(dl)
    } else {
        None
    };

    // Build ordered stage list: choose filter-before-LNA when notch filter suppresses strong local FM
    let mut stage_order = vec![req.antenna.name.clone()];
    if is_tx {
        stage_order.push("Directional Coupler / SWR Sense".to_string());
        stage_order.push("Safety Controller T/R Relay".to_string());
        if let Some(f) = req.filter {
            stage_order.push(f.name.clone());
        }
        if let Some(a) = req.amplifier {
            stage_order.push(a.name.clone());
        }
        if let Some(ref dl) = drive_ladder {
            if dl.required_attenuator_db > 0.5 {
                stage_order.push(format!("{:.1} dB Attenuator", dl.required_attenuator_db));
            }
        }
        stage_order.push(req.sdr.name.clone());
    } else {
        match (req.filter, req.lna) {
            (Some(f), Some(l)) if f.id == "flt_fm_notch" => {
                stage_order.push(format!("{} (pre-LNA overload guard)", f.name));
                stage_order.push(l.name.clone());
            }
            (Some(f), Some(l)) => {
                stage_order.push(format!("{} (low-NF first stage)", l.name));
                stage_order.push(f.name.clone());
            }
            (Some(f), None) => stage_order.push(f.name.clone()),
            (None, Some(l)) => stage_order.push(l.name.clone()),
            (None, None) => {}
        }
        stage_order.push(req.sdr.name.clone());
    }

    let tx_ok = drive_ladder.as_ref().map(|d| d.feasible).unwrap_or(true);
    let feasible = sdr_ok && ant_score.score != AntennaSuitability::WontWork && tx_ok;

    let status_chip = if !sdr_ok {
        format!("Out of {} range - add converter/SDR", req.sdr.name)
    } else if !tx_ok {
        drive_ladder
            .as_ref()
            .and_then(|d| d.refusal_reason.clone())
            .unwrap_or_else(|| "Transmit chain blocked".to_string())
    } else if ant_score.score == AntennaSuitability::WontWork {
        format!("Wrong antenna ({})", req.antenna.name)
    } else if ant_score.score == AntennaSuitability::Weak {
        format!("Weak antenna match, path feasible")
    } else if !warnings.is_empty() {
        warnings[0].clone()
    } else {
        format!("Good antenna, strong {} path", req.mode)
    };

    SignalChainPlan {
        feasible,
        status_chip,
        true_freq_hz: req.freq_hz,
        sample_rate_hz: req.sdr.max_sample_rate_hz.unwrap_or(2_400_000.0).min(2_400_000.0),
        clock_ppm: req.sdr.clock_ppm.unwrap_or(1.0),
        antenna_score: ant_score,
        drive_ladder,
        stage_order,
        warnings,
        suggested_addons,
    }
}

pub fn score_tasks(
    tasks: &[TaskRecipe],
    sdr: &HardwareProfile,
    antenna: &HardwareProfile,
    filter: Option<&HardwareProfile>,
    dummy_load_engaged: bool,
) -> Vec<ScoredTask> {
    tasks
        .iter()
        .map(|task| {
            let is_tx = matches!(task.direction, TaskDirection::Tx | TaskDirection::Trx);
            let plan = plan_signal_chain(&SignalChainRequest {
                freq_hz: task.center_hz,
                mode: &task.mode,
                direction: task.direction,
                desired_tx_power_w: if is_tx { 0.01 } else { 0.0 },
                dummy_load_engaged,
                sdr,
                antenna,
                amplifier: None,
                filter,
                lna: None,
            });
            ScoredTask {
                task: task.clone(),
                antenna_score: plan.antenna_score,
                sdr_in_range: task.center_hz >= sdr.min_hz && task.center_hz <= sdr.max_hz,
                status_chip: plan.status_chip,
            }
        })
        .collect()
}

pub fn watts_to_dbm(watts: f64) -> f64 {
    10.0 * (watts.max(1e-12) * 1000.0).log10()
}

pub fn dbm_to_watts(dbm: f64) -> f64 {
    10.0_f64.powf(dbm / 10.0) / 1000.0
}
