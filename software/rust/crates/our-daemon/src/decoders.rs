use crate::state::DaemonState;
use our_contracts::utc_now_iso;
use our_sim::DecodedEvent;
use std::net::SocketAddr;
use tokio::net::UdpSocket;

const MAX_DECODER_PAYLOAD_BYTES: usize = 1_048_576;
const MAX_DECODER_ITEMS: usize = 4_096;
const MAX_JSON_DEPTH: usize = 8;

#[derive(Clone, Debug)]
enum BoundedJson {
    Primitive,
    Number(f64),
    String(String),
    Array(Vec<BoundedJson>),
    Object(Vec<(String, BoundedJson)>),
}

impl BoundedJson {
    fn get(&self, key: &str) -> Option<&BoundedJson> {
        if let BoundedJson::Object(entries) = self {
            entries.iter().find(|(k, _)| k == key).map(|(_, v)| v)
        } else {
            None
        }
    }

    fn as_str(&self) -> Option<&str> {
        if let BoundedJson::String(s) = self {
            Some(s.as_str())
        } else {
            None
        }
    }

    fn as_f64(&self) -> Option<f64> {
        if let BoundedJson::Number(n) = self {
            Some(*n)
        } else {
            None
        }
    }

    fn as_array(&self) -> Option<&[BoundedJson]> {
        if let BoundedJson::Array(arr) = self {
            Some(arr.as_slice())
        } else {
            None
        }
    }
}

struct JsonScanner<'a> {
    src: &'a [u8],
    pos: usize,
    items: usize,
}

impl<'a> JsonScanner<'a> {
    fn skip_ws(&mut self) {
        while self.pos < self.src.len() && self.src[self.pos].is_ascii_whitespace() {
            self.pos += 1;
        }
    }

    fn parse_value(&mut self, depth: usize) -> Option<BoundedJson> {
        if depth > MAX_JSON_DEPTH || self.items >= MAX_DECODER_ITEMS {
            return None;
        }
        self.items += 1;
        self.skip_ws();
        let first_byte = *self.src.get(self.pos)?;
        if first_byte == b'{' {
            return self.parse_object(depth + 1);
        }
        if first_byte == b'[' {
            return self.parse_array(depth + 1);
        }
        if first_byte == b'"' {
            return self.parse_string().map(BoundedJson::String);
        }
        if self.src[self.pos..].starts_with(b"true") || self.src[self.pos..].starts_with(b"null") {
            self.pos += 4;
            return Some(BoundedJson::Primitive);
        }
        if self.src[self.pos..].starts_with(b"false") {
            self.pos += 5;
            return Some(BoundedJson::Primitive);
        }
        if first_byte == b'-' || first_byte.is_ascii_digit() {
            return self.parse_number().map(BoundedJson::Number);
        }
        None
    }

    fn parse_object(&mut self, depth: usize) -> Option<BoundedJson> {
        self.pos += 1;
        let mut entries = Vec::new();
        self.skip_ws();
        if self.src.get(self.pos) == Some(&b'}') {
            self.pos += 1;
            return Some(BoundedJson::Object(entries));
        }
        loop {
            self.skip_ws();
            let key = self.parse_string()?;
            self.skip_ws();
            if self.src.get(self.pos) != Some(&b':') {
                return None;
            }
            self.pos += 1;
            let parsed_value = self.parse_value(depth)?;
            entries.push((key, parsed_value));
            self.skip_ws();
            match self.src.get(self.pos)? {
                b',' => self.pos += 1,
                b'}' => {
                    self.pos += 1;
                    return Some(BoundedJson::Object(entries));
                }
                _ => return None,
            }
        }
    }

    fn parse_array(&mut self, depth: usize) -> Option<BoundedJson> {
        self.pos += 1;
        let mut arr = Vec::new();
        self.skip_ws();
        if self.src.get(self.pos) == Some(&b']') {
            self.pos += 1;
            return Some(BoundedJson::Array(arr));
        }
        loop {
            let parsed_item = self.parse_value(depth)?;
            arr.push(parsed_item);
            self.skip_ws();
            match self.src.get(self.pos)? {
                b',' => self.pos += 1,
                b']' => {
                    self.pos += 1;
                    return Some(BoundedJson::Array(arr));
                }
                _ => return None,
            }
        }
    }

    fn parse_string(&mut self) -> Option<String> {
        if self.src.get(self.pos) != Some(&b'"') {
            return None;
        }
        self.pos += 1;
        let mut out = String::new();
        while self.pos < self.src.len() {
            let b = self.src[self.pos];
            if b == b'"' {
                self.pos += 1;
                return Some(out);
            }
            if b == b'\\' {
                self.pos += 1;
                let esc = *self.src.get(self.pos)?;
                self.pos += 1;
                match esc {
                    b'"' | b'\\' | b'/' => out.push(esc as char),
                    b'n' => out.push('\n'),
                    b'r' => out.push('\r'),
                    b't' => out.push('\t'),
                    b'b' => out.push('\x08'),
                    b'f' => out.push('\x0c'),
                    b'u' => {
                        let hex_slice = self.src.get(self.pos..self.pos + 4)?;
                        let hex_str = std::str::from_utf8(hex_slice).ok()?;
                        let code = u32::from_str_radix(hex_str, 16).ok()?;
                        out.push(char::from_u32(code)?);
                        self.pos += 4;
                    }
                    _ => return None,
                }
            } else if b < 0x80 {
                out.push(b as char);
                self.pos += 1;
            } else {
                let s = std::str::from_utf8(&self.src[self.pos..]).ok()?;
                let ch = s.chars().next()?;
                out.push(ch);
                self.pos += ch.len_utf8();
            }
        }
        None
    }

    fn parse_number(&mut self) -> Option<f64> {
        let start = self.pos;
        while let Some(&b) = self.src.get(self.pos) {
            if matches!(b, b'-' | b'+' | b'.' | b'e' | b'E' | b'0'..=b'9') {
                self.pos += 1;
            } else {
                break;
            }
        }
        let slice = std::str::from_utf8(self.src.get(start..self.pos)?).ok()?;
        let parsed_num: f64 = slice.parse().ok()?;
        if parsed_num.is_finite() { Some(parsed_num) } else { None }
    }
}

fn parse_bounded_json(raw: &str) -> Option<BoundedJson> {
    if raw.len() > MAX_DECODER_PAYLOAD_BYTES {
        return None;
    }
    let mut scanner = JsonScanner { src: raw.as_bytes(), pos: 0, items: 0 };
    let parsed_root = scanner.parse_value(0)?;
    scanner.skip_ws();
    if scanner.pos == scanner.src.len() { Some(parsed_root) } else { None }
}

pub fn extract_ingest_payload(raw: &str) -> Option<String> {
    if raw.len() > MAX_DECODER_PAYLOAD_BYTES {
        return None;
    }
    if let Some(node) = parse_bounded_json(raw) {
        if let Some(inner) = node.get("payload").and_then(BoundedJson::as_str) {
            return Some(inner.to_string());
        }
    }
    Some(raw.to_string())
}

pub fn parse_external_decoder_payload(raw: &str) -> Vec<DecodedEvent> {
    let trimmed = raw.trim();
    if trimmed.is_empty() || trimmed.len() > MAX_DECODER_PAYLOAD_BYTES {
        return Vec::new();
    }
    let ts = utc_now_iso();
    if let Some(val) = parse_bounded_json(trimmed) {
        return parse_json_decoder_value(&val, &ts);
    }

    let mut out = Vec::new();
    for line in trimmed.lines().take(MAX_DECODER_ITEMS) {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        if let Some(val) = parse_bounded_json(line) {
            out.extend(parse_json_decoder_value(&val, &ts));
        } else if let Some(ev) = parse_aprs_tnc2_line(line, &ts) {
            out.push(ev);
        }
    }
    out
}

fn parse_json_decoder_value(val: &BoundedJson, ts: &str) -> Vec<DecodedEvent> {
    let mut out = Vec::new();
    if let Some(aircraft) = val.get("aircraft").and_then(BoundedJson::as_array) {
        for (idx, ac) in aircraft.iter().take(MAX_DECODER_ITEMS).enumerate() {
            let hex = ac.get("hex").and_then(BoundedJson::as_str).unwrap_or("UNKNOWN").trim();
            let call = ac
                .get("flight")
                .and_then(BoundedJson::as_str)
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .unwrap_or(hex)
                .to_string();
            let lat = ac.get("lat").and_then(BoundedJson::as_f64);
            let lon = ac.get("lon").and_then(BoundedJson::as_f64);
            let alt_m = ac.get("alt_baro").and_then(BoundedJson::as_f64).map(|ft| ft * 0.3048);
            let gs = ac.get("gs").and_then(BoundedJson::as_f64);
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

    let ais_items: Vec<&BoundedJson> = if let Some(arr) = val.as_array() {
        arr.iter().collect()
    } else if val.get("mmsi").is_some() {
        vec![val]
    } else {
        Vec::new()
    };
    if !ais_items.is_empty() {
        for (idx, item) in ais_items.iter().take(MAX_DECODER_ITEMS).enumerate() {
            let mmsi = match item.get("mmsi") {
                Some(BoundedJson::String(s)) => s.clone(),
                Some(BoundedJson::Number(n)) => format!("{:.0}", n),
                _ => continue,
            };
            let ship = item
                .get("shipname")
                .and_then(BoundedJson::as_str)
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(str::to_string)
                .unwrap_or_else(|| format!("MMSI-{}", mmsi));
            let lat = item.get("lat").and_then(BoundedJson::as_f64);
            let lon = item.get("lon").and_then(BoundedJson::as_f64);
            let spd = item.get("speed").and_then(BoundedJson::as_f64).unwrap_or(0.0);
            let cog = item.get("course").and_then(BoundedJson::as_f64).unwrap_or(0.0);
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

    if let Some(src_call) = val.get("source").and_then(BoundedJson::as_str) {
        let comment = val.get("comment").and_then(BoundedJson::as_str).unwrap_or("APRS packet");
        let lat = val.get("latitude").or_else(|| val.get("lat")).and_then(BoundedJson::as_f64);
        let lon = val.get("longitude").or_else(|| val.get("lon")).and_then(BoundedJson::as_f64);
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
