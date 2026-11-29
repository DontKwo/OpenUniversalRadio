use crate::fft::compute_psd_dbfs;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SignalClass {
    FmBroadcast,
    NarrowFm,
    AmBroadcast,
    SingleSideband,
    CwTone,
    PulseBurst,
    NoiseFloor,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClassificationResult {
    pub label: SignalClass,
    pub confidence: f32,
    pub occupied_bw_hz: f64,
    pub peak_dbfs: f32,
    pub papr_db: f32,
    pub spectral_flatness: f32,
}

pub fn classify_iq(iq: &[[f32; 2]], sample_rate_hz: f64) -> ClassificationResult {
    let fft_size = 512.min(iq.len().next_power_of_two()).max(64);
    let psd = compute_psd_dbfs(iq, fft_size).unwrap_or_else(|_| vec![-100.0; fft_size]);

    let mut sum_lin = 0.0_f64;
    let mut sum_log = 0.0_f64;
    let mut peak_db = -140.0_f32;
    let mut lin_powers = Vec::with_capacity(psd.len());
    for &db in &psd {
        if db > peak_db {
            peak_db = db;
        }
        let lin = 10.0_f64.powf((db as f64) / 10.0).max(1e-14);
        lin_powers.push(lin);
        sum_lin += lin;
        sum_log += lin.ln();
    }
    let n = psd.len() as f64;
    let arith_mean = (sum_lin / n).max(1e-14);
    let geom_mean = (sum_log / n).exp();
    let spectral_flatness = (geom_mean / arith_mean).clamp(0.0, 1.0) as f32;

    let thresh_db = peak_db - 15.0;
    let active_bins = psd.iter().filter(|&&db| db >= thresh_db).count();
    let bin_hz = sample_rate_hz / (psd.len() as f64);
    let occupied_bw_hz = (active_bins as f64) * bin_hz;

    let mut inst_peak = 0.0_f32;
    let mut inst_sum = 0.0_f32;
    for &[re, im] in iq {
        let p = re * re + im * im;
        if p > inst_peak {
            inst_peak = p;
        }
        inst_sum += p;
    }
    let avg_p = (inst_sum / (iq.len().max(1) as f32)).max(1e-12);
    let papr_db = 10.0 * (inst_peak.max(1e-12) / avg_p).log10();

    let (label, confidence) = if spectral_flatness > 0.65 {
        (SignalClass::NoiseFloor, 0.90)
    } else if papr_db > 7.5 && occupied_bw_hz > 100_000.0 {
        (SignalClass::PulseBurst, 0.80)
    } else if occupied_bw_hz <= bin_hz * 4.5 && papr_db < 3.5 {
        (SignalClass::CwTone, 0.88)
    } else if occupied_bw_hz >= 80_000.0 {
        (SignalClass::FmBroadcast, 0.85)
    } else if papr_db < 2.5 && occupied_bw_hz >= 6_000.0 {
        (SignalClass::NarrowFm, 0.80)
    } else if occupied_bw_hz <= 4_500.0 {
        (SignalClass::SingleSideband, 0.78)
    } else {
        (SignalClass::AmBroadcast, 0.75)
    };

    ClassificationResult {
        label,
        confidence,
        occupied_bw_hz,
        peak_dbfs: peak_db,
        papr_db,
        spectral_flatness,
    }
}
