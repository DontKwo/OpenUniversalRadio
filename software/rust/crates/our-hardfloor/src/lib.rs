use our_contracts::{HardFloorCategory, HardFloorData, HardFloorEntry};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum HitReason {
    EmissionBandOverlap,
    LoLeakageHit,
    ImageFrequencyHit,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ExemptReason {
    DummyLoadVerified,
    SimulatorMode,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HardFloorHit {
    pub entry_id: String,
    pub entry_name: String,
    pub category: HardFloorCategory,
    pub citation: String,
    pub min_hz: f64,
    pub max_hz: f64,
    pub reason: HitReason,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HardFloorQuery {
    pub center_hz: f64,
    pub occupied_bw_hz: f64,
    pub lo_freq_hz: Option<f64>,
    pub image_freq_hz: Option<f64>,
    pub dummy_load_verified: bool,
    pub in_simulator: bool,
    pub enforce_in_simulator: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HardFloorVerdict {
    pub allowed: bool,
    pub would_block: bool,
    pub exempt_reason: Option<ExemptReason>,
    pub hits: Vec<HardFloorHit>,
}

pub fn evaluate_hardfloor(data: &HardFloorData, query: &HardFloorQuery) -> HardFloorVerdict {
    let invalid_center = !query.center_hz.is_finite() || query.center_hz < 500.0;
    let invalid_bw = !query.occupied_bw_hz.is_finite() || query.occupied_bw_hz < 0.0;
    let invalid_lo = query
        .lo_freq_hz
        .map_or(false, |v| !v.is_finite() || v < 0.0);
    let invalid_img = query
        .image_freq_hz
        .map_or(false, |v| !v.is_finite() || v < 0.0);

    if invalid_center || invalid_bw || invalid_lo || invalid_img {
        return HardFloorVerdict {
            allowed: false,
            would_block: true,
            exempt_reason: None,
            hits: vec![HardFloorHit {
                entry_id: "invalid_query_parameters".to_string(),
                entry_name: "Invalid or non-finite frequency/bandwidth query".to_string(),
                category: HardFloorCategory::DistressSafety,
                citation: "OUR Fail-Closed Safety Input Guard".to_string(),
                min_hz: 0.0,
                max_hz: 0.0,
                reason: HitReason::EmissionBandOverlap,
            }],
        };
    }

    let half_bw = query.occupied_bw_hz * 0.5;
    let tx_min = query.center_hz - half_bw;
    let tx_max = query.center_hz + half_bw;

    let mut hits = Vec::new();
    for entry in &data.entries {
        if spans_overlap(tx_min, tx_max, entry.min_hz, entry.max_hz) {
            hits.push(make_hit(entry, HitReason::EmissionBandOverlap));
        }
        if let Some(lo_hz) = query.lo_freq_hz {
            if spans_overlap(lo_hz, lo_hz, entry.min_hz, entry.max_hz) {
                hits.push(make_hit(entry, HitReason::LoLeakageHit));
            }
        }
        if let Some(img_hz) = query.image_freq_hz {
            let img_min = img_hz - half_bw;
            let img_max = img_hz + half_bw;
            if spans_overlap(img_min, img_max, entry.min_hz, entry.max_hz) {
                hits.push(make_hit(entry, HitReason::ImageFrequencyHit));
            }
        }
    }

    let would_block = !hits.is_empty();
    let exempt_reason = if query.dummy_load_verified {
        Some(ExemptReason::DummyLoadVerified)
    } else if query.in_simulator && !query.enforce_in_simulator {
        Some(ExemptReason::SimulatorMode)
    } else {
        None
    };

    let allowed = !would_block || exempt_reason.is_some();

    HardFloorVerdict {
        allowed,
        would_block,
        exempt_reason,
        hits,
    }
}

fn spans_overlap(a_min: f64, a_max: f64, b_min: f64, b_max: f64) -> bool {
    if (a_max - a_min).abs() < f64::EPSILON {
        a_min >= b_min && a_min <= b_max
    } else {
        a_min < b_max && a_max > b_min
    }
}

fn make_hit(entry: &HardFloorEntry, reason: HitReason) -> HardFloorHit {
    HardFloorHit {
        entry_id: entry.id.clone(),
        entry_name: entry.name.clone(),
        category: entry.category,
        citation: entry.citation.clone(),
        min_hz: entry.min_hz,
        max_hz: entry.max_hz,
        reason,
    }
}
