use crate::state::DaemonState;
use our_contracts::utc_now_iso;
use our_sim::DecodedEvent;
use serde::Deserialize;
use std::net::SocketAddr;
use tokio::net::UdpSocket;

const MAX_DECODER_PAYLOAD_BYTES: usize = 1_048_576;
const MAX_DECODER_ITEMS: usize = 4_096;

#[derive(Deserialize)]
struct ReadsbFrame {
    aircraft: Vec<ReadsbAircraft>,
}

#[derive(Deserialize)]
struct ReadsbAircraft {
    hex: Option<String>,
    flight: Option<String>,
    lat: Option<f64>,
    lon: Option<f64>,
    alt_baro: Option<f64>,
    gs: Option<f64>,
}

#[derive(Deserialize)]
#[serde(untagged)]
enum MmsiValue {
    Text(String),
    Number(u64),
}

#[derive(Deserialize)]
struct AisItem {
    mmsi: MmsiValue,
    shipname: Option<String>,
    lat: Option<f64>,
    lon: Option<f64>,
    speed: Option<f64>,
    course: Option<f64>,
}

#[derive(Deserialize)]
struct DirewolfPacket {
    source: String,
    comment: Option<String>,
    latitude: Option<f64>,
    lat: Option<f64>,
    longitude: Option<f64>,
    lon: Option<f64>,
}

pub fn parse_external_decoder_payload(raw: &str) -> Vec<DecodedEvent> {
    let trimmed = raw.trim();
    if trimmed.is_empty() || trimmed.len() > MAX_DECODER_PAYLOAD_BYTES {
        return Vec::new();
    }
    let ts = utc_now_iso();
    let single = parse_json_decoder_str(trimmed, &ts);
    if !single.is_empty() || trimmed.starts_with('{') || trimmed.starts_with('[') {
        return single;
    }

    let mut out = Vec::new();
    for line in trimmed.lines().take(MAX_DECODER_ITEMS) {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let line_events = parse_json_decoder_str(line, &ts);
        if !line_events.is_empty() {
            out.extend(line_events);
        } else if let Some(ev) = parse_aprs_tnc2_line(line, &ts) {
            out.push(ev);
        }
    }
    out
}

fn parse_json_decoder_str(raw: &str, ts: &str) -> Vec<DecodedEvent> {
    if raw.len() > MAX_DECODER_PAYLOAD_BYTES {
        return Vec::new();
    }
    if let Ok(frame) = serde_json::from_str::<ReadsbFrame>(raw) {
        return build_readsb_events(frame.aircraft, ts);
    }
    if let Ok(items) = serde_json::from_str::<Vec<AisItem>>(raw) {
        return build_ais_events(items, ts);
    }
    if let Ok(item) = serde_json::from_str::<AisItem>(raw) {
        return build_ais_events(vec![item], ts);
    }
    if let Ok(pkt) = serde_json::from_str::<DirewolfPacket>(raw) {
        return build_direwolf_events(pkt, ts);
    }
    Vec::new()
}

fn build_readsb_events(aircraft: Vec<ReadsbAircraft>, ts: &str) -> Vec<DecodedEvent> {
    let mut out = Vec::new();
    for (idx, ac) in aircraft.into_iter().take(MAX_DECODER_ITEMS).enumerate() {
        let hex_owned = ac.hex.as_deref().unwrap_or("UNKNOWN").trim().to_string();
        let hex = hex_owned.as_str();
        let call = ac
            .flight
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .unwrap_or(hex)
            .to_string();
        let alt_m = ac.alt_baro.map(|ft| ft * 0.3048);
        let summary = match (alt_m, ac.gs) {
            (Some(a), Some(s)) => format!("readsb ADS-B ICAO {} alt {:.0} m gs {:.0} kt", hex, a, s),
            (Some(a), None) => format!("readsb ADS-B ICAO {} alt {:.0} m", hex, a),
            _ => format!("readsb ADS-B ICAO {}", hex),
        };
        out.push(DecodedEvent {
            id: format!("ext_readsb_{}_{}", hex, idx),
            timestamp: ts.to_string(),
            protocol: "ADSB".to_string(),
            freq_hz: 1_090_000_000.0,
            summary,
            callsign_or_id: call,
            lat: ac.lat,
            lon: ac.lon,
            altitude_m: alt_m,
            snr_db: 15.0,
            source: "external_decoder".to_string(),
        });
    }
    out
}

fn build_ais_events(ais_items: Vec<AisItem>, ts: &str) -> Vec<DecodedEvent> {
    let mut out = Vec::new();
    for (idx, item) in ais_items.into_iter().take(MAX_DECODER_ITEMS).enumerate() {
        let mmsi = match item.mmsi {
            MmsiValue::Text(s) => s,
            MmsiValue::Number(n) => n.to_string(),
        };
        let ship = item
            .shipname
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_string)
            .unwrap_or_else(|| format!("MMSI-{}", mmsi));
        let spd = item.speed.unwrap_or(0.0);
        let cog = item.course.unwrap_or(0.0);
        out.push(DecodedEvent {
            id: format!("ext_ais_{}_{}", mmsi, idx),
            timestamp: ts.to_string(),
            protocol: "AIS".to_string(),
            freq_hz: 161_975_000.0,
            summary: format!("AIS-catcher MMSI {} SOG {:.1} kt COG {:.0} deg", mmsi, spd, cog),
            callsign_or_id: ship,
            lat: item.lat,
            lon: item.lon,
            altitude_m: Some(0.0),
            snr_db: 12.0,
            source: "external_decoder".to_string(),
        });
    }
    out
}

fn build_direwolf_events(pkt: DirewolfPacket, ts: &str) -> Vec<DecodedEvent> {
    let src = pkt.source.trim().to_string();
    let comment = pkt.comment.as_deref().unwrap_or("APRS packet");
    let lat = pkt.latitude.or(pkt.lat);
    let lon = pkt.longitude.or(pkt.lon);
    vec![DecodedEvent {
        id: format!("ext_direwolf_{}", src),
        timestamp: ts.to_string(),
        protocol: "APRS".to_string(),
        freq_hz: 144_390_000.0,
        summary: format!("direwolf APRS: {}", comment),
        callsign_or_id: src,
        lat,
        lon,
        altitude_m: None,
        snr_db: 14.0,
        source: "external_decoder".to_string(),
    }]
}

fn parse_aprs_tnc2_line(line: &str, ts: &str) -> Option<DecodedEvent> {
    let (header, info) = line.split_once(':')?;
    let (src_call, _) = header.split_once('>')?;
    let src_trim = src_call.trim();
    if src_trim.is_empty() {
        return None;
    }
    Some(DecodedEvent {
        id: format!("ext_direwolf_{}", src_trim),
        timestamp: ts.to_string(),
        protocol: "APRS".to_string(),
        freq_hz: 144_390_000.0,
        summary: format!("direwolf APRS: {}", info.trim()),
        callsign_or_id: src_trim.to_string(),
        lat: None,
        lon: None,
        altitude_m: None,
        snr_db: 14.0,
        source: "external_decoder".to_string(),
    })
}

pub async fn spawn_udp_decoder_listener(state: DaemonState, bind_spec: &str) -> anyhow::Result<SocketAddr> {
    let socket = UdpSocket::bind(bind_spec).await?;
    let local_addr = socket.local_addr()?;
    tracing::info!("External decoder UDP ingest listening on {}", local_addr);
    tokio::spawn(async move {
        let mut buf = [0u8; 65_536];
        loop {
            match socket.recv_from(&mut buf).await {
                Ok((len, _peer)) => {
                    if let Ok(text) = std::str::from_utf8(&buf[..len]) {
                        let events = parse_external_decoder_payload(text);
                        if !events.is_empty() {
                            let mut guard = state.inner.write().await;
                            guard.push_external_events(events);
                        }
                    }
                }
                Err(err) => {
                    tracing::warn!("Decoder UDP listener stopped: {}", err);
                    break;
                }
            }
        }
    });
    Ok(local_addr)
}
