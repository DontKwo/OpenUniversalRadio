//! Real Mode S / ADS-B 1090 MHz Extended Squitter (DF17/DF18) IQ demodulator and CRC-24 decoder.

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::f64::consts::PI;

const MODES_CRC_POLY: u32 = 0x00FF_F409;
const ICAO_CALLSIGN_TABLE: &[u8; 64] =
    b"#ABCDEFGHIJKLMNOPQRSTUVWXYZ##### ###############0123456789######";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AdsbDecodedMessage {
    pub icao_hex: String,
    pub downlink_format: u8,
    pub type_code: u8,
    pub callsign: Option<String>,
    pub altitude_ft: Option<i32>,
    pub lat: Option<f64>,
    pub lon: Option<f64>,
    pub ground_speed_kt: Option<f64>,
    pub heading_deg: Option<f64>,
    pub snr_db: f32,
    pub raw_hex: String,
    pub sample_offset: usize,
}

#[derive(Debug, Clone, Copy)]
struct CprHalfFrame {
    odd: bool,
    lat_cpr: u32,
    lon_cpr: u32,
    sample_offset: usize,
}

pub fn modes_crc24_remainder(frame: &[u8]) -> u32 {
    let mut crc: u32 = 0;
    for &byte in frame {
        for bit_idx in (0..8).rev() {
            let bit = ((byte >> bit_idx) & 1) as u32;
            let msb = ((crc >> 23) & 1) ^ bit;
            crc = (crc << 1) & 0x00FF_FFFF;
            if msb != 0 {
                crc ^= MODES_CRC_POLY;
            }
        }
    }
    crc
}

pub fn finalize_df17_crc(payload_11: [u8; 11]) -> [u8; 14] {
    let mut frame = [0u8; 14];
    frame[..11].copy_from_slice(&payload_11);
    let rem = modes_crc24_remainder(&payload_11);
    frame[11] = ((rem >> 16) & 0xFF) as u8;
    frame[12] = ((rem >> 8) & 0xFF) as u8;
    frame[13] = (rem & 0xFF) as u8;
    frame
}

fn cpr_nl(lat: f64) -> i32 {
    if lat.abs() >= 87.0 {
        return 1;
    }
    let a = 1.0 - (PI / 30.0).cos();
    let b = (PI / 180.0 * lat.abs()).cos().powi(2);
    let ratio = 1.0 - a / b;
    if ratio <= -1.0 {
        return 1;
    }
    ((2.0 * PI) / ratio.acos()).floor() as i32
}

fn cpr_decode_pair(even: CprHalfFrame, odd: CprHalfFrame) -> Option<(f64, f64)> {
    let lat_e = even.lat_cpr as f64 / 131_072.0;
    let lon_e = even.lon_cpr as f64 / 131_072.0;
    let lat_o = odd.lat_cpr as f64 / 131_072.0;
    let lon_o = odd.lon_cpr as f64 / 131_072.0;

    let d_lat_even = 360.0 / 60.0;
    let d_lat_odd = 360.0 / 59.0;
    let j = (59.0 * lat_e - 60.0 * lat_o + 0.5).floor();

    let mut r_lat_e = d_lat_even * ((j.rem_euclid(60.0)) + lat_e);
    let mut r_lat_o = d_lat_odd * ((j.rem_euclid(59.0)) + lat_o);
    if r_lat_e >= 270.0 {
        r_lat_e -= 360.0;
    }
    if r_lat_o >= 270.0 {
        r_lat_o -= 360.0;
    }

    if cpr_nl(r_lat_e) != cpr_nl(r_lat_o) {
        return None;
    }

    let use_odd = odd.sample_offset >= even.sample_offset;
    let r_lat = if use_odd { r_lat_o } else { r_lat_e };
    let nl = cpr_nl(r_lat).max(1);
    let m = (lon_e * (nl as f64 - 1.0) - lon_o * (nl as f64) + 0.5).floor();
    let n = (nl - if use_odd { 1 } else { 0 }).max(1) as f64;
    let d_lon = 360.0 / n;
    let mut r_lon = d_lon * (m.rem_euclid(n) + if use_odd { lon_o } else { lon_e });
    if r_lon > 180.0 {
        r_lon -= 360.0;
    }
    Some((r_lat, r_lon))
}

fn cpr_decode_local(frame: CprHalfFrame, ref_lat: f64, ref_lon: f64) -> (f64, f64) {
    let nz = if frame.odd { 59.0 } else { 60.0 };
    let d_lat = 360.0 / nz;
    let lat_cpr = frame.lat_cpr as f64 / 131_072.0;
    let lon_cpr = frame.lon_cpr as f64 / 131_072.0;
    let j = (ref_lat / d_lat).floor() + (0.5 + (ref_lat.rem_euclid(d_lat)) / d_lat - lat_cpr).floor();
    let mut r_lat = d_lat * (j + lat_cpr);
    if r_lat >= 270.0 {
        r_lat -= 360.0;
    }
    let ni = (cpr_nl(r_lat) - if frame.odd { 1 } else { 0 }).max(1) as f64;
    let d_lon = 360.0 / ni;
    let m = (ref_lon / d_lon).floor() + (0.5 + (ref_lon.rem_euclid(d_lon)) / d_lon - lon_cpr).floor();
    let mut r_lon = d_lon * (m + lon_cpr);
    if r_lon > 180.0 {
        r_lon -= 360.0;
    }
    (r_lat, r_lon)
}

fn decode_callsign(me: &[u8]) -> String {
    let bits = [
        me[1] >> 2,
        ((me[1] & 0x03) << 4) | (me[2] >> 4),
        ((me[2] & 0x0F) << 2) | (me[3] >> 6),
        me[3] & 0x3F,
        me[4] >> 2,
        ((me[4] & 0x03) << 4) | (me[5] >> 4),
        ((me[5] & 0x0F) << 2) | (me[6] >> 6),
        me[6] & 0x3F,
    ];
    bits.iter()
        .map(|&idx| ICAO_CALLSIGN_TABLE[(idx & 0x3F) as usize] as char)
        .collect::<String>()
        .trim_end()
        .to_string()
}

fn decode_baro_altitude_ft(me: &[u8]) -> Option<i32> {
    let alt_raw = (((me[1] as u16) << 4) | ((me[2] as u16) >> 4)) & 0x0FFF;
    if alt_raw == 0 {
        return None;
    }
    let q_bit = (alt_raw >> 4) & 1;
    if q_bit == 1 {
        let n = ((alt_raw & 0x0FE0) >> 1) | (alt_raw & 0x000F);
        Some((n as i32) * 25 - 1000)
    } else {
        None
    }
}

pub fn decode_adsb_frame_bytes(
    frame: &[u8; 14],
    sample_offset: usize,
    snr_db: f32,
) -> Option<AdsbDecodedMessage> {
    let df = frame[0] >> 3;
    if df != 17 && df != 18 {
        return None;
    }
    if modes_crc24_remainder(frame) != 0 {
        return None;
    }
    let icao_hex = format!("{:02X}{:02X}{:02X}", frame[1], frame[2], frame[3]);
    let me = &frame[4..11];
    let tc = me[0] >> 3;
    let raw_hex = frame.iter().map(|b| format!("{:02X}", b)).collect::<String>();

    let mut msg = AdsbDecodedMessage {
        icao_hex,
        downlink_format: df,
        type_code: tc,
        callsign: None,
        altitude_ft: None,
        lat: None,
        lon: None,
        ground_speed_kt: None,
        heading_deg: None,
        snr_db,
        raw_hex,
        sample_offset,
    };

    if (1..=4).contains(&tc) {
        msg.callsign = Some(decode_callsign(me));
    } else if (9..=18).contains(&tc) {
        msg.altitude_ft = decode_baro_altitude_ft(me);
    } else if tc == 19 {
        let sub = me[0] & 0x07;
        if sub == 1 || sub == 2 {
            let ew_sign = if (me[1] & 0x04) != 0 { -1.0 } else { 1.0 };
            let ew_vel = ((((me[1] & 0x03) as i32) << 8) | (me[2] as i32)) - 1;
            let ns_sign = if (me[3] & 0x80) != 0 { -1.0 } else { 1.0 };
            let ns_vel = ((((me[3] & 0x7F) as i32) << 3) | ((me[4] >> 5) as i32)) - 1;
            if ew_vel >= 0 && ns_vel >= 0 {
                let vx = ew_sign * (ew_vel as f64);
                let vy = ns_sign * (ns_vel as f64);
                let spd = vx.hypot(vy);
                let mut hdg = vx.atan2(vy).to_degrees();
                if hdg < 0.0 {
                    hdg += 360.0;
                }
                msg.ground_speed_kt = Some(spd);
                msg.heading_deg = Some(hdg);
            }
        }
    }

    Some(msg)
}

pub fn decode_adsb_iq(
    samples: &[[f32; 2]],
    sample_rate_hz: f64,
    ref_lat: Option<f64>,
    ref_lon: Option<f64>,
) -> Vec<AdsbDecodedMessage> {
    if sample_rate_hz < 1_900_000.0 || samples.len() < 240 {
        return Vec::new();
    }
    let samples_per_us = sample_rate_hz / 1_000_000.0;
    let frame_samples = (120.0 * samples_per_us).ceil() as usize;
    if samples.len() < frame_samples {
        return Vec::new();
    }

    let mag: Vec<f32> = samples
        .iter()
        .map(|s| (s[0] * s[0] + s[1] * s[1]).sqrt())
        .collect();
    let mut sum_mag = 0.0_f32;
    for &m in &mag {
        sum_mag += m;
    }
    let avg_noise = (sum_mag / mag.len() as f32).max(1e-5);

    let mut out = Vec::new();
    let mut cpr_cache: HashMap<String, (Option<CprHalfFrame>, Option<CprHalfFrame>)> = HashMap::new();
    let mut idx = 0usize;

    let sample_at = |base: usize, us_offset: f64| -> f32 {
        let pos = base + (us_offset * samples_per_us).round() as usize;
        mag.get(pos).copied().unwrap_or(0.0)
    };

    while idx + frame_samples <= mag.len() {
        let p0 = sample_at(idx, 0.25);
        let p1 = sample_at(idx, 1.25);
        let p35 = sample_at(idx, 3.75);
        let p45 = sample_at(idx, 4.75);
        let high = p0.min(p1).min(p35).min(p45);
        let g1 = sample_at(idx, 0.75);
        let g2 = sample_at(idx, 2.0);
        let g3 = sample_at(idx, 2.75);
        let g4 = sample_at(idx, 4.25);
        let g5 = sample_at(idx, 5.5);
        let g6 = sample_at(idx, 6.5);
        let low = g1.max(g2).max(g3).max(g4).max(g5).max(g6);

        if high <= (avg_noise * 1.5).max(1e-4) || high <= low * 1.6 {
            idx += 1;
            continue;
        }

        let mut frame = [0u8; 14];
        for bit_idx in 0..112usize {
            let bit_start_us = 8.0 + (bit_idx as f64);
            let h0 = sample_at(idx, bit_start_us + 0.25);
            let h1 = sample_at(idx, bit_start_us + 0.75);
            if h0 > h1 {
                frame[bit_idx / 8] |= 1 << (7 - (bit_idx % 8));
            }
        }

        let snr_db = 20.0 * ((high / (low.max(avg_noise).max(1e-5))).max(1.0)).log10();
        if let Some(mut msg) = decode_adsb_frame_bytes(&frame, idx, snr_db) {
            if (9..=18).contains(&msg.type_code) {
                let me = &frame[4..11];
                let odd = ((me[2] >> 2) & 1) != 0;
                let lat_cpr = (((me[2] & 0x03) as u32) << 15)
                    | ((me[3] as u32) << 7)
                    | ((me[4] >> 1) as u32);
                let lon_cpr = (((me[4] & 0x01) as u32) << 16)
                    | ((me[5] as u32) << 8)
                    | (me[6] as u32);
                let half = CprHalfFrame {
                    odd,
                    lat_cpr,
                    lon_cpr,
                    sample_offset: idx,
                };
                let slot = cpr_cache.entry(msg.icao_hex.clone()).or_insert((None, None));
                if odd {
                    slot.1 = Some(half);
                } else {
                    slot.0 = Some(half);
                }
                if let (Some(e), Some(o)) = (slot.0, slot.1) {
                    if let Some((lat, lon)) = cpr_decode_pair(e, o) {
                        msg.lat = Some(lat);
                        msg.lon = Some(lon);
                    }
                } else if let (Some(rlat), Some(rlon)) = (ref_lat, ref_lon) {
                    let (lat, lon) = cpr_decode_local(half, rlat, rlon);
                    msg.lat = Some(lat);
                    msg.lon = Some(lon);
                }
            }
            out.push(msg);
            idx += frame_samples;
        } else {
            idx += 1;
        }
    }

    out
}

pub fn encode_adsb_frame_iq(frame: &[u8; 14], sample_rate_hz: f64, amplitude: f32) -> Vec<[f32; 2]> {
    let total_samples = ((120.0 * sample_rate_hz) / 1_000_000.0).ceil() as usize;
    let mut out = vec![[0.0_f32; 2]; total_samples];
    for (s_idx, slot) in out.iter_mut().enumerate() {
        let t_us = (s_idx as f64) * 1_000_000.0 / sample_rate_hz;
        let active = if t_us < 8.0 {
            (0.0..0.5).contains(&t_us)
                || (1.0..1.5).contains(&t_us)
                || (3.5..4.0).contains(&t_us)
                || (4.5..5.0).contains(&t_us)
        } else {
            let bit_idx = (t_us - 8.0).floor() as usize;
            if bit_idx < 112 {
                let bit = (frame[bit_idx / 8] >> (7 - (bit_idx % 8))) & 1;
                let within = (t_us - 8.0) - (bit_idx as f64);
                if bit == 1 {
                    within < 0.5
                } else {
                    within >= 0.5
                }
            } else {
                false
            }
        };
        if active {
            slot[0] = amplitude;
        }
    }
    out
}
