use our_contracts::{utc_now_iso, SimEmitter, SimScenario};
use rand::{RngExt, SeedableRng};
use rand_chacha::ChaCha8Rng;
use serde::{Deserialize, Serialize};
use std::f64::consts::PI;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SimFaults {
    pub overload_clipping: bool,
    pub dc_spike_dbfs: Option<f32>,
    pub image_rejection_db: f32,
    pub ppm_drift: f64,
    pub unplugged_antenna: bool,
    pub low_battery: bool,
    pub thermal_throttle: bool,
    pub gps_loss: bool,
    pub swr_spike: bool,
    pub interlock_open: bool,
    pub heartbeat_loss: bool,
}

impl Default for SimFaults {
    fn default() -> Self {
        Self {
            overload_clipping: false,
            dc_spike_dbfs: Some(-52.0),
            image_rejection_db: 50.0,
            ppm_drift: 0.0,
            unplugged_antenna: false,
            low_battery: false,
            thermal_throttle: false,
            gps_loss: false,
            swr_spike: false,
            interlock_open: false,
            heartbeat_loss: false,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DecodedEvent {
    pub id: String,
    pub timestamp: String,
    pub protocol: String,
    pub freq_hz: f64,
    pub summary: String,
    pub callsign_or_id: String,
    pub lat: Option<f64>,
    pub lon: Option<f64>,
    pub altitude_m: Option<f64>,
    pub snr_db: f32,
    #[serde(default = "default_event_source")]
    pub source: String,
}

fn default_event_source() -> String {
    "simulated".to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VirtualTxEmission {
    pub freq_hz: f64,
    pub power_w: f64,
    pub mode: String,
    pub lpf_engaged: bool,
    pub lpf_cutoff_hz: Option<f64>,
    pub active: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SimTelemetry {
    pub battery_v: f32,
    pub pa_temp_c: f32,
    pub gnss_locked: bool,
    pub lat: f64,
    pub lon: f64,
    pub measured_swr: f32,
    pub forward_power_w: f32,
    pub reflected_power_w: f32,
    pub dummy_load_engaged: bool,
    pub active_antenna_id: String,
}

pub struct OurSimEngine {
    scenario: SimScenario,
    center_hz: f64,
    sample_rate_hz: f64,
    sample_cursor: u64,
    faults: SimFaults,
    virtual_tx: Option<VirtualTxEmission>,
    dummy_load_engaged: bool,
    active_antenna_id: String,
    expected_antenna_swr: f32,
    rng: ChaCha8Rng,
}

impl OurSimEngine {
    pub fn new(scenario: SimScenario) -> Self {
        let seed = scenario.seed;
        let center_hz = scenario.center_hz;
        let sample_rate_hz = scenario.sample_rate_hz;
        Self {
            scenario,
            center_hz,
            sample_rate_hz,
            sample_cursor: 0,
            faults: SimFaults::default(),
            virtual_tx: None,
            dummy_load_engaged: true,
            active_antenna_id: "ant_telescopic_whip".to_string(),
            expected_antenna_swr: 1.4,
            rng: ChaCha8Rng::seed_from_u64(seed),
        }
    }

    pub fn scenario(&self) -> &SimScenario {
        &self.scenario
    }

    pub fn set_scenario(&mut self, scenario: SimScenario) {
        let seed = scenario.seed;
        self.center_hz = scenario.center_hz;
        self.sample_rate_hz = scenario.sample_rate_hz;
        self.scenario = scenario;
        self.sample_cursor = 0;
        self.rng = ChaCha8Rng::seed_from_u64(seed);
    }

    pub fn reset_seed(&mut self) {
        self.sample_cursor = 0;
        self.rng = ChaCha8Rng::seed_from_u64(self.scenario.seed);
    }

    pub fn tune(&mut self, center_hz: f64) {
        self.center_hz = center_hz.max(500.0);
    }

    pub fn set_sample_rate(&mut self, rate_hz: f64) {
        self.sample_rate_hz = rate_hz.max(8_000.0);
    }

    pub fn center_hz(&self) -> f64 {
        self.center_hz
    }

    pub fn sample_rate_hz(&self) -> f64 {
        self.sample_rate_hz
    }

    pub fn faults(&self) -> &SimFaults {
        &self.faults
    }

    pub fn set_faults(&mut self, faults: SimFaults) {
        self.faults = faults;
    }

    pub fn add_emitter(&mut self, emitter: SimEmitter) {
        self.scenario.emitters.retain(|e| e.id != emitter.id);
        self.scenario.emitters.push(emitter);
    }

    pub fn remove_emitter(&mut self, id: &str) -> bool {
        let before = self.scenario.emitters.len();
        self.scenario.emitters.retain(|e| e.id != id);
        self.scenario.emitters.len() < before
    }

    pub fn set_antenna(&mut self, antenna_id: String, expected_swr: f32, dummy_load: bool) {
        self.active_antenna_id = antenna_id;
        self.expected_antenna_swr = expected_swr.max(1.0);
        self.dummy_load_engaged = dummy_load;
    }

    pub fn set_virtual_tx(&mut self, tx: Option<VirtualTxEmission>) {
        self.virtual_tx = tx;
    }

    pub fn virtual_tx(&self) -> Option<&VirtualTxEmission> {
        self.virtual_tx.as_ref()
    }

    pub fn telemetry(&self) -> SimTelemetry {
        let swr = if self.faults.swr_spike {
            3.65
        } else if self.faults.unplugged_antenna && !self.dummy_load_engaged {
            9.5
        } else if self.dummy_load_engaged {
            1.05
        } else {
            self.expected_antenna_swr
        };
        let fwd_w = self
            .virtual_tx
            .as_ref()
            .filter(|t| t.active)
            .map(|t| t.power_w as f32)
            .unwrap_or(0.0);
        let gamma = ((swr - 1.0) / (swr + 1.0)).max(0.0);
        let ref_w = fwd_w * gamma * gamma;

        SimTelemetry {
            battery_v: if self.faults.low_battery { 10.6 } else { 13.8 },
            pa_temp_c: if self.faults.thermal_throttle {
                82.5
            } else if fwd_w > 1.0 {
                41.0
            } else {
                29.5
            },
            gnss_locked: !self.faults.gps_loss,
            lat: if self.faults.gps_loss { 0.0 } else { 38.8977 },
            lon: if self.faults.gps_loss { 0.0 } else { -77.0365 },
            measured_swr: swr,
            forward_power_w: fwd_w,
            reflected_power_w: ref_w,
            dummy_load_engaged: self.dummy_load_engaged,
            active_antenna_id: self.active_antenna_id.clone(),
        }
    }

    pub fn generate_iq(&mut self, num_samples: usize) -> Vec<[f32; 2]> {
        let mut out = vec![[0.0_f32; 2]; num_samples];
        let noise_amp = dbfs_to_amp(self.scenario.noise_floor_dbfs) * 0.707;
        for sample in &mut out {
            let n1: f32 = self.rng.random_range(-1.0..1.0);
            let n2: f32 = self.rng.random_range(-1.0..1.0);
            sample[0] = n1 * noise_amp;
            sample[1] = n2 * noise_amp;
        }

        let fs = self.sample_rate_hz;
        let half_bw = fs * 0.52;
        let ant_atten_db = if self.faults.unplugged_antenna {
            -55.0
        } else {
            0.0
        };
        let img_amp_ratio = dbfs_to_amp(-(self.faults.image_rejection_db.abs() as f64));

        // Synthesize scenario emitters in current passband
        let emitters = self.scenario.emitters.clone();
        for (em_idx, em) in emitters.iter().enumerate() {
            let apparent_freq = em.freq_hz * (1.0 + self.faults.ppm_drift * 1e-6);
            let df = apparent_freq - self.center_hz;
            if df.abs() > half_bw {
                continue;
            }
            let amp = dbfs_to_amp(em.power_dbfs + ant_atten_db);
            self.mix_emitter(&mut out, em, em_idx, df, amp, img_amp_ratio);
        }

        // Synthesize virtual TX ether including harmonics if LPF missing or too wide
        if let Some(tx) = self.virtual_tx.clone() {
            if tx.active && tx.power_w > 0.0 {
                let base_dbfs = (-12.0 + 10.0 * tx.power_w.max(1e-4).log10()).min(-2.0);
                let cutoff_ok = tx.lpf_cutoff_hz.map(|c| c <= tx.freq_hz * 1.5).unwrap_or(false);
                let lpf_ok = tx.lpf_engaged && cutoff_ok;
                let harm_atten_db = if lpf_ok { -58.0 } else { 0.0 };
                let components = [
                    (tx.freq_hz, base_dbfs, "tx_h1"),
                    (tx.freq_hz * 2.0, base_dbfs - 14.0 + harm_atten_db, "tx_h2"),
                    (tx.freq_hz * 3.0, base_dbfs - 10.0 + harm_atten_db, "tx_h3"),
                ];
                for (h_idx, (h_freq, h_db, h_id)) in components.into_iter().enumerate() {
                    let df = h_freq * (1.0 + self.faults.ppm_drift * 1e-6) - self.center_hz;
                    if df.abs() <= half_bw {
                        let synth_em = SimEmitter {
                            id: h_id.to_string(),
                            label: tx.mode.clone(),
                            freq_hz: h_freq,
                            modulation: tx.mode.clone(),
                            power_dbfs: h_db,
                            bandwidth_hz: 3_000.0,
                            payload: String::new(),
                        };
                        let amp = dbfs_to_amp(h_db);
                        self.mix_emitter(&mut out, &synth_em, 100 + h_idx, df, amp, 0.0);
                    }
                }
            }
        }

        // DC LO spike and overload clipping
        let dc_amp = self
            .faults
            .dc_spike_dbfs
            .map(|db| dbfs_to_amp(db as f64))
            .unwrap_or(0.0);
        for s in &mut out {
            s[0] += dc_amp;
            if self.faults.overload_clipping {
                s[0] = (s[0] * 3.5).clamp(-0.85, 0.85);
                s[1] = (s[1] * 3.5).clamp(-0.85, 0.85);
            }
        }

        self.sample_cursor = self.sample_cursor.wrapping_add(num_samples as u64);
        out
    }

    pub fn decoded_events(&self) -> Vec<DecodedEvent> {
        let ts = utc_now_iso();
        let tick = self.sample_cursor / 1024;
        let phase = (tick % 60) as f64;
        let mut events = Vec::new();
        for (idx, em) in self.scenario.emitters.iter().enumerate() {
            let mod_up = em.modulation.to_ascii_uppercase();
            let protocol = match mod_up.as_str() {
                "ADSB" => "ADSB",
                "FT8" => "FT8",
                "APRS" => "APRS",
                "AIS" => "AIS",
                "FM" => "RDS",
                "HI" => "HI-21CM",
                "LORA" => "LORA",
                _ => "SIG",
            };
            let (lat, lon, alt, call) = match mod_up.as_str() {
                "ADSB" => {
                    let sign = if idx % 2 == 0 { 1.0 } else { -1.0 };
                    let dlat = 0.04 * (idx as f64 + 1.0) * sign + phase * 0.0012;
                    let dlon = -0.05 * (idx as f64 + 1.0) * sign - phase * 0.0015;
                    (
                        Some(37.6213 + dlat),
                        Some(-122.3790 + dlon),
                        Some(3200.0 + (idx as f64) * 1450.0),
                        em.label.clone(),
                    )
                }
                "APRS" => (
                    Some(37.765 + (idx as f64) * 0.012 + phase * 0.0002),
                    Some(-122.419 - (idx as f64) * 0.015),
                    Some(85.0),
                    "W6OUR-9".to_string(),
                ),
                "AIS" => (
                    Some(37.812 + phase * 0.0003),
                    Some(-122.365 - phase * 0.0002),
                    Some(0.0),
                    "MMSI-36699812".to_string(),
                ),
                _ => (None, None, None, em.label.clone()),
            };
            let snr_db = (em.power_dbfs - self.scenario.noise_floor_dbfs).max(3.0) as f32;
            let summary = if em.payload.is_empty() {
                format!("{} ({}) SNR {:.1} dB", em.label, mod_up, snr_db)
            } else {
                em.payload.clone()
            };
            events.push(DecodedEvent {
                id: format!("ev_{}_{}", self.scenario.id, idx),
                timestamp: ts.clone(),
                protocol: protocol.to_string(),
                freq_hz: em.freq_hz,
                summary,
                callsign_or_id: call,
                lat,
                lon,
                altitude_m: alt,
                snr_db,
                source: "simulated".to_string(),
            });
        }
        events
    }

    fn mix_emitter(
        &mut self,
        buf: &mut [[f32; 2]],
        em: &SimEmitter,
        em_idx: usize,
        df: f64,
        amp: f32,
        img_ratio: f32,
    ) {
        let fs = self.sample_rate_hz;
        let mod_upper = em.modulation.to_ascii_uppercase();
        let seed_offset = (em_idx as f64) * 0.73;

        for (i, sample) in buf.iter_mut().enumerate() {
            let n = self.sample_cursor + (i as u64);
            let t = (n as f64) / fs;
            let (bb_i, bb_q) = match mod_upper.as_str() {
                "FM" => {
                    let pilot = 0.1 * (2.0 * PI * 19_000.0 * t).sin();
                    let mod_phase = -(2.0 * PI * 1_000.0 * t).cos() / (2.0 * PI * 1_000.0);
                    let inst_phase = 2.0 * PI * 75_000.0 * mod_phase + 0.5 * pilot;
                    (inst_phase.cos(), inst_phase.sin())
                }
                "NFM" | "APRS" | "AIS" => {
                    let msg_freq = if mod_upper == "APRS" { 1_200.0 } else { 1_050.0 };
                    let beta = 4_000.0 / msg_freq;
                    let inst_phase = beta * (2.0 * PI * msg_freq * t).sin();
                    (inst_phase.cos(), inst_phase.sin())
                }
                "AM" => {
                    let env = 0.65 * (1.0 + 0.65 * (2.0 * PI * 1_000.0 * t).sin());
                    (env, 0.0)
                }
                "USB" => {
                    let p = 2.0 * PI * 1_200.0 * t;
                    (p.cos(), p.sin())
                }
                "LSB" => {
                    let p = -2.0 * PI * 1_200.0 * t;
                    (p.cos(), p.sin())
                }
                "CW" => {
                    let slot = ((t * 10.0) as u64) % 8;
                    let key = if slot == 0 || slot == 1 || slot == 3 || slot == 5 || slot == 6 {
                        1.0
                    } else {
                        0.0
                    };
                    (key, 0.0)
                }
                "ADSB" => {
                    let burst = ((n % 4096) < 288) as u8 as f64;
                    let pulse = if ((n / 2) % 2) == 0 { 1.0 } else { 0.0 };
                    (burst * pulse, 0.0)
                }
                "FT8" => {
                    let sym = ((t / 0.16) as u64) % 8;
                    let tone_hz = (sym as f64) * 6.25;
                    let p = 2.0 * PI * tone_hz * t;
                    (p.cos(), p.sin())
                }
                "LORA" => {
                    let bw = em.bandwidth_hz.max(125_000.0);
                    let sym_dur = 0.008;
                    let t_sym = t % sym_dur;
                    let p = 2.0 * PI * (-0.5 * bw * t_sym + 0.5 * bw * t_sym * t_sym / sym_dur);
                    (p.cos(), p.sin())
                }
                "HI" => {
                    // Doppler-broadened hydrogen line cluster of 5 Gaussian-weighted components
                    let mut sum_r = 0.0;
                    let mut sum_i = 0.0;
                    for k in -2_i32..=2_i32 {
                        let fk = (k as f64) * (em.bandwidth_hz * 0.18);
                        let w = (-0.35 * ((k * k) as f64)).exp();
                        let p = 2.0 * PI * fk * t + (k as f64) * 1.1;
                        sum_r += w * p.cos();
                        sum_i += w * p.sin();
                    }
                    (sum_r * 0.25, sum_i * 0.25)
                }
                _ => {
                    let on = if ((n / 1024) % 4) == 0 { 1.0 } else { 0.0 };
                    (on, 0.0)
                }
            };

            let carrier_phase = 2.0 * PI * df * t + seed_offset;
            let c_re = carrier_phase.cos();
            let c_im = carrier_phase.sin();
            let sig_re = (bb_i * c_re - bb_q * c_im) as f32;
            let sig_im = (bb_i * c_im + bb_q * c_re) as f32;

            sample[0] += amp * sig_re;
            sample[1] += amp * sig_im;

            if img_ratio > 1e-4 {
                let img_phase = -2.0 * PI * df * t + seed_offset;
                sample[0] += amp * img_ratio * (img_phase.cos() as f32);
                sample[1] += amp * img_ratio * (img_phase.sin() as f32);
            }
        }
    }
}

fn dbfs_to_amp(dbfs: f64) -> f32 {
    10.0_f64.powf(dbfs / 20.0) as f32
}
