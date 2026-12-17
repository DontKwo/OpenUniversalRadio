use crate::state::DaemonState;
use our_contracts::utc_now_iso;
use our_sim::DecodedEvent;
use serde_json::Value;
use std::net::SocketAddr;
use tokio::net::UdpSocket;

pub fn parse_external_decoder_payload(raw: &str) -> Vec<DecodedEvent> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Vec::new();
    }
    let ts = utc_now_iso();
    if let Ok(val) = serde_json::from_str::<Value>(trimmed) {
        return parse_json_decoder_value(&val, &ts);
    }

    let mut out = Vec::new();
    for line in trimmed.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        if let Ok(val) = serde_json::from_str::<Value>(line) {
            out.extend(parse_json_decoder_value(&val, &ts));
        } else if let Some(ev) = parse_aprs_tnc2_line(line, &ts) {
            out.push(ev);
        }
    }
    out
}

fn parse_json_decoder_value(val: &Value, ts: &str) -> Vec<DecodedEvent> {
    let mut out = Vec::new();
    if let Some(aircraft) = val.get("aircraft").and_then(|v| v.as_array()) {
        for (idx, ac) in aircraft.iter().enumerate() {
            let hex = ac.get("hex").and_then(|v| v.as_str()).unwrap_or("UNKNOWN").trim();
            let call = ac
                .get("flight")
                .and_then(|v| v.as_str())
                .map(|s| s.trim())
                .filter(|s| !s.is_empty())
                .unwrap_or(hex)
                .to_string();
            let lat = ac.get("lat").and_then(|v| v.as_f64());
            let lon = ac.get("lon").and_then(|v| v.as_f64());
            let alt_m = ac.get("alt_baro").and_then(|v| v.as_f64()).map(|ft| ft * 0.3048);
            let gs = ac.get("gs").and_then(|v| v.as_f64());
            let summary = match (alt_m, gs) {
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
                lat,
                lon,
                altitude_m: alt_m,
                snr_db: 15.0,
                source: "external_decoder".to_string(),
            });
        }
        return out;
    }

    let ais_items: Vec<&Value> = if let Some(arr) = val.as_array() {
        arr.iter().collect()
    } else if val.get("mmsi").is_some() {
        vec![val]
    } else {
        Vec::new()
    };
    if !ais_items.is_empty() {
        for (idx, item) in ais_items.iter().enumerate() {
            let mmsi = match item.get("mmsi") {
                Some(Value::String(s)) => s.clone(),
                Some(Value::Number(n)) => n.to_string(),
                _ => continue,
            };
            let ship = item
                .get("shipname")
                .and_then(|v| v.as_str())
                .map(|s| s.trim())
                .filter(|s| !s.is_empty())
                .map(|s| s.to_string())
                .unwrap_or_else(|| format!("MMSI-{}", mmsi));
            let lat = item.get("lat").and_then(|v| v.as_f64());
            let lon = item.get("lon").and_then(|v| v.as_f64());
            let spd = item.get("speed").and_then(|v| v.as_f64()).unwrap_or(0.0);
            let cog = item.get("course").and_then(|v| v.as_f64()).unwrap_or(0.0);
            out.push(DecodedEvent {
                id: format!("ext_ais_{}_{}", mmsi, idx),
                timestamp: ts.to_string(),
                protocol: "AIS".to_string(),
                freq_hz: 161_975_000.0,
                summary: format!("AIS-catcher MMSI {} SOG {:.1} kt COG {:.0} deg", mmsi, spd, cog),
                callsign_or_id: ship,
                lat,
                lon,
                altitude_m: Some(0.0),
                snr_db: 12.0,
                source: "external_decoder".to_string(),
            });
        }
        return out;
    }

    if let Some(src_call) = val.get("source").and_then(|v| v.as_str()) {
        let comment = val.get("comment").and_then(|v| v.as_str()).unwrap_or("APRS packet");
        let lat = val.get("latitude").or_else(|| val.get("lat")).and_then(|v| v.as_f64());
        let lon = val.get("longitude").or_else(|| val.get("lon")).and_then(|v| v.as_f64());
        out.push(DecodedEvent {
            id: format!("ext_direwolf_{}", src_call.trim()),
            timestamp: ts.to_string(),
            protocol: "APRS".to_string(),
            freq_hz: 144_390_000.0,
            summary: format!("direwolf APRS: {}", comment),
            callsign_or_id: src_call.trim().to_string(),
            lat,
            lon,
            altitude_m: None,
            snr_db: 14.0,
            source: "external_decoder".to_string(),
        });
    }
    out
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
