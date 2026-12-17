use our_contracts::HardwareProfile;
use our_dsp::read_sigmf;
use our_sim::OurSimEngine;
use serde::{Deserialize, Serialize};
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpStream, ToSocketAddrs};
use std::path::PathBuf;
use std::time::Duration;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum HalError {
    #[error("Frequency {0} Hz is out of hardware range [{1}, {2}]")]
    FrequencyOutOfRange(f64, f64, f64),
    #[error("Sample rate {0} Hz exceeds hardware maximum {1} Hz")]
    SampleRateExceeded(f64, f64),
    #[error("Hardware backend does not support transmit")]
    TransmitUnsupported,
    #[error("Backend connection or I/O error: {0}")]
    Io(String),
    #[error("Protocol error: {0}")]
    Protocol(String),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HalDeviceInfo {
    pub id: String,
    pub backend: String,
    pub label: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HalCapabilities {
    pub min_hz: f64,
    pub max_hz: f64,
    pub max_sample_rate_hz: f64,
    pub can_tx: bool,
    pub full_duplex: bool,
    pub clock_ppm: f64,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct HalTelemetry {
    pub center_hz: f64,
    pub sample_rate_hz: f64,
    pub gain_db: f64,
    pub bias_tee: bool,
    pub antenna_port: String,
    pub clock_ppm: f64,
    pub tx_active: bool,
    pub temperature_c: f32,
    pub overload: bool,
    pub current_draw_a: f32,
    pub forward_power_w: f32,
    pub reflected_power_w: f32,
}

fn reject_tx_for_rx_only(active: bool) -> Result<(), HalError> {
    if active {
        return Err(HalError::TransmitUnsupported);
    }
    Ok(())
}

fn hal_info(id: String, backend: &str, label: String) -> HalDeviceInfo {
    HalDeviceInfo {
        id,
        backend: backend.to_string(),
        label,
    }
}

fn hal_capabilities(
    min_hz: f64,
    max_hz: f64,
    max_sample_rate_hz: f64,
    can_tx: bool,
    full_duplex: bool,
    clock_ppm: f64,
) -> HalCapabilities {
    HalCapabilities {
        min_hz,
        max_hz,
        max_sample_rate_hz,
        can_tx,
        full_duplex,
        clock_ppm,
    }
}

fn profile_hal_info(profile: &HardwareProfile, backend: &str) -> HalDeviceInfo {
    hal_info(profile.id.clone(), backend, profile.name.clone())
}

fn profile_hal_capabilities(
    profile: &HardwareProfile,
    default_sample_rate_hz: f64,
    default_can_tx: bool,
    clock_ppm: f64,
) -> HalCapabilities {
    hal_capabilities(
        profile.min_hz,
        profile.max_hz,
        profile.max_sample_rate_hz.unwrap_or(default_sample_rate_hz),
        profile.can_tx.unwrap_or(default_can_tx),
        profile.full_duplex.unwrap_or(false),
        clock_ppm,
    )
}

pub trait RadioHal: Send {
    fn info(&self) -> HalDeviceInfo;
    fn capabilities(&self) -> HalCapabilities;
    fn tune(&mut self, center_hz: f64) -> Result<(), HalError>;
    fn set_sample_rate(&mut self, _rate_hz: f64) -> Result<(), HalError> {
        Ok(())
    }
    fn set_gain(&mut self, _gain_db: f64) -> Result<(), HalError> {
        Ok(())
    }
    fn set_bias_tee(&mut self, _enabled: bool) -> Result<(), HalError> {
        Ok(())
    }
    fn set_antenna_port(&mut self, _port: &str) -> Result<(), HalError> {
        Ok(())
    }
    fn set_clock_ppm(&mut self, _ppm: f64) -> Result<(), HalError> {
        Ok(())
    }
    fn read_iq(&mut self, count: usize) -> Result<Vec<[f32; 2]>, HalError> {
        Ok(vec![[0.0, 0.0]; count])
    }
    fn write_tx_iq(&mut self, samples: &[[f32; 2]]) -> Result<usize, HalError> {
        if !self.capabilities().can_tx {
            return Err(HalError::TransmitUnsupported);
        }
        Ok(samples.len())
    }
    fn set_tx_active(&mut self, active: bool) -> Result<(), HalError> {
        if !self.capabilities().can_tx {
            reject_tx_for_rx_only(active)?;
        }
        Ok(())
    }
    fn telemetry(&self) -> HalTelemetry;
}

#[derive(Debug, Clone)]
struct CommonRadioState {
    center_hz: f64,
    sample_rate_hz: f64,
    gain_db: f64,
    bias_tee: bool,
    antenna_port: String,
    clock_ppm: f64,
    tx_active: bool,
}

impl CommonRadioState {
    fn new(center_hz: f64, sample_rate_hz: f64, antenna_port: &str, clock_ppm: f64) -> Self {
        Self {
            center_hz,
            sample_rate_hz,
            gain_db: 20.0,
            bias_tee: false,
            antenna_port: antenna_port.to_string(),
            clock_ppm,
            tx_active: false,
        }
    }

    fn base_telemetry(&self, temperature_c: f32, current_draw_a: f32) -> HalTelemetry {
        HalTelemetry {
            center_hz: self.center_hz,
            sample_rate_hz: self.sample_rate_hz,
            gain_db: self.gain_db,
            bias_tee: self.bias_tee,
            antenna_port: self.antenna_port.clone(),
            clock_ppm: self.clock_ppm,
            tx_active: self.tx_active,
            temperature_c,
            current_draw_a,
            ..Default::default()
        }
    }

    fn set_bias_tee_flag(&mut self, enabled: bool) -> Result<(), HalError> {
        self.bias_tee = enabled;
        Ok(())
    }

    fn set_antenna_label(&mut self, port: &str) -> Result<(), HalError> {
        self.antenna_port = port.to_string();
        Ok(())
    }

    fn set_clock_offset(&mut self, ppm: f64) -> Result<(), HalError> {
        self.clock_ppm = ppm;
        Ok(())
    }
}

fn tx_telemetry_snapshot(
    center_hz: f64,
    sample_rate_hz: f64,
    gain_db: f64,
    antenna_port: &str,
    clock_ppm: f64,
    tx_active: bool,
    temperature_c: f32,
    current_draw_a: f32,
    forward_power_w: f32,
    reflected_power_w: f32,
) -> HalTelemetry {
    let mut tel = CommonRadioState::new(center_hz, sample_rate_hz, antenna_port, clock_ppm)
        .base_telemetry(temperature_c, current_draw_a);
    tel.gain_db = gain_db;
    tel.tx_active = tx_active;
    tel.forward_power_w = forward_power_w;
    tel.reflected_power_w = reflected_power_w;
    tel
}

macro_rules! delegate_common_radio_controls {
    () => {
        fn set_bias_tee(&mut self, enabled: bool) -> Result<(), HalError> {
            self.state.set_bias_tee_flag(enabled)
        }

        fn set_antenna_port(&mut self, port: &str) -> Result<(), HalError> {
            self.state.set_antenna_label(port)
        }

        fn set_clock_ppm(&mut self, ppm: f64) -> Result<(), HalError> {
            self.state.set_clock_offset(ppm)
        }
    };
}

pub struct SimHal {
    id: String,
    engine: OurSimEngine,
    state: CommonRadioState,
}

impl SimHal {
    pub fn new(id: String, engine: OurSimEngine) -> Self {
        let center_hz = engine.center_hz();
        let sample_rate_hz = engine.sample_rate_hz();
        Self {
            id,
            engine,
            state: CommonRadioState::new(center_hz, sample_rate_hz, "RX/TX", 0.0),
        }
    }

    pub fn engine(&self) -> &OurSimEngine {
        &self.engine
    }

    pub fn engine_mut(&mut self) -> &mut OurSimEngine {
        &mut self.engine
    }
}

impl RadioHal for SimHal {
    fn info(&self) -> HalDeviceInfo {
        hal_info(self.id.clone(), "our_sim", format!("OUR-Sim ({})", self.engine.scenario().title))
    }

    fn capabilities(&self) -> HalCapabilities {
        hal_capabilities(500.0, 10_000_000_000.0, 20_000_000.0, true, true, self.state.clock_ppm)
    }

    fn tune(&mut self, center_hz: f64) -> Result<(), HalError> {
        if center_hz < 500.0 {
            return Err(HalError::FrequencyOutOfRange(center_hz, 500.0, 10e9));
        }
        self.engine.tune(center_hz);
        Ok(())
    }

    fn set_sample_rate(&mut self, rate_hz: f64) -> Result<(), HalError> {
        if rate_hz > 20_000_000.0 {
            return Err(HalError::SampleRateExceeded(rate_hz, 20_000_000.0));
        }
        self.engine.set_sample_rate(rate_hz);
        Ok(())
    }

    fn set_gain(&mut self, gain_db: f64) -> Result<(), HalError> {
        self.state.gain_db = gain_db;
        Ok(())
    }

    delegate_common_radio_controls!();

    fn read_iq(&mut self, count: usize) -> Result<Vec<[f32; 2]>, HalError> {
        Ok(self.engine.generate_iq(count))
    }

    fn set_tx_active(&mut self, active: bool) -> Result<(), HalError> {
        self.state.tx_active = active;
        Ok(())
    }

    fn telemetry(&self) -> HalTelemetry {
        let sim_t = self.engine.telemetry();
        let mut tel = self.state.base_telemetry(
            sim_t.pa_temp_c,
            if self.state.tx_active { 1.4 } else { 0.35 },
        );
        tel.center_hz = self.engine.center_hz();
        tel.sample_rate_hz = self.engine.sample_rate_hz();
        tel.overload = self.engine.faults().overload_clipping;
        tel.forward_power_w = sim_t.forward_power_w;
        tel.reflected_power_w = sim_t.reflected_power_w;
        tel
    }
}

pub struct FileHal {
    path: PathBuf,
    samples: Vec<[f32; 2]>,
    cursor: usize,
    center_hz: f64,
    sample_rate_hz: f64,
    loop_playback: bool,
}

impl FileHal {
    pub fn from_sigmf(meta_path: PathBuf, loop_playback: bool) -> Result<Self, HalError> {
        let (meta, samples) = read_sigmf(&meta_path).map_err(|e| HalError::Io(e.to_string()))?;
        let center_hz = meta
            .captures
            .first()
            .map(|c| c.frequency)
            .unwrap_or(100_000_000.0);
        Ok(Self {
            path: meta_path,
            samples,
            cursor: 0,
            center_hz,
            sample_rate_hz: meta.global.sample_rate,
            loop_playback,
        })
    }
}

impl RadioHal for FileHal {
    fn info(&self) -> HalDeviceInfo {
        hal_info("file_replay".to_string(), "file", format!("SigMF File ({})", self.path.display()))
    }

    fn capabilities(&self) -> HalCapabilities {
        hal_capabilities(self.center_hz, self.center_hz, self.sample_rate_hz, false, false, 0.0)
    }

    fn tune(&mut self, center_hz: f64) -> Result<(), HalError> {
        self.center_hz = center_hz;
        Ok(())
    }

    fn set_sample_rate(&mut self, rate_hz: f64) -> Result<(), HalError> {
        self.sample_rate_hz = rate_hz;
        Ok(())
    }

    fn read_iq(&mut self, count: usize) -> Result<Vec<[f32; 2]>, HalError> {
        if self.samples.is_empty() {
            return Ok(vec![[0.0, 0.0]; count]);
        }
        let mut out = Vec::with_capacity(count);
        for _ in 0..count {
            if self.cursor >= self.samples.len() {
                if self.loop_playback {
                    self.cursor = 0;
                } else {
                    out.push([0.0, 0.0]);
                    continue;
                }
            }
            out.push(self.samples[self.cursor]);
            self.cursor += 1;
        }
        Ok(out)
    }

    fn telemetry(&self) -> HalTelemetry {
        HalTelemetry {
            center_hz: self.center_hz,
            sample_rate_hz: self.sample_rate_hz,
            antenna_port: "FILE".to_string(),
            temperature_c: 25.0,
            ..Default::default()
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NetworkProtocol {
    RtlTcp,
    KiwiSdr,
    SpyServer,
    OpenWebRx,
}

pub struct NetworkHal {
    endpoint: String,
    protocol: NetworkProtocol,
    stream: Option<TcpStream>,
    state: CommonRadioState,
}

fn connect_tcp_endpoint(
    endpoint: &str,
    context_label: &str,
    read_timeout_ms: u64,
) -> Result<TcpStream, HalError> {
    let addrs: Vec<_> = endpoint
        .to_socket_addrs()
        .map_err(|e| HalError::Io(format!("invalid {} '{}': {}", context_label, endpoint, e)))?
        .collect();
    if addrs.is_empty() {
        return Err(HalError::Io(format!("could not resolve '{}'", endpoint)));
    }
    let mut last_err = String::new();
    let mut connected = None;
    for addr in addrs {
        match TcpStream::connect_timeout(&addr, Duration::from_millis(500)) {
            Ok(s) => {
                connected = Some(s);
                break;
            }
            Err(e) => last_err = e.to_string(),
        }
    }
    let tcp = connected.ok_or(HalError::Io(last_err))?;
    tcp.set_read_timeout(Some(Duration::from_millis(read_timeout_ms))).ok();
    Ok(tcp)
}

fn validate_profile_freq(profile: &HardwareProfile, center_hz: f64) -> Result<(), HalError> {
    if center_hz < profile.min_hz || center_hz > profile.max_hz {
        return Err(HalError::FrequencyOutOfRange(
            center_hz,
            profile.min_hz,
            profile.max_hz,
        ));
    }
    Ok(())
}

impl NetworkHal {
    pub fn new(endpoint: String, protocol: NetworkProtocol) -> Self {
        Self {
            endpoint,
            protocol,
            stream: None,
            state: CommonRadioState::new(100_100_000.0, 2_048_000.0, "NET", 0.0),
        }
    }

    pub fn connect(&mut self) -> Result<(), HalError> {
        let mut tcp = connect_tcp_endpoint(&self.endpoint, "endpoint", 500)?;
        if self.protocol == NetworkProtocol::RtlTcp {
            let mut hdr = [0u8; 12];
            tcp.read_exact(&mut hdr)
                .map_err(|e| HalError::Protocol(format!("rtl_tcp handshake failed: {}", e)))?;
            if &hdr[..4] != b"RTL0" {
                return Err(HalError::Protocol("missing RTL0 magic header".to_string()));
            }
        }
        self.stream = Some(tcp);
        Ok(())
    }

    pub fn encode_rtl_tcp_command(cmd: u8, param: u32) -> [u8; 5] {
        let mut buf = [0u8; 5];
        buf[0] = cmd;
        buf[1..5].copy_from_slice(&param.to_be_bytes());
        buf
    }

    fn send_rtl_cmd(&mut self, cmd: u8, param: u32) -> Result<(), HalError> {
        if let Some(ref mut s) = self.stream {
            if self.protocol == NetworkProtocol::RtlTcp {
                let pkt = Self::encode_rtl_tcp_command(cmd, param);
                s.write_all(&pkt).map_err(|e| HalError::Io(e.to_string()))?;
            }
        }
        Ok(())
    }
}

impl RadioHal for NetworkHal {
    fn info(&self) -> HalDeviceInfo {
        hal_info(
            format!("net_{}", self.endpoint),
            &format!("{:?}", self.protocol).to_ascii_lowercase(),
            format!("Network Receiver ({})", self.endpoint),
        )
    }

    fn capabilities(&self) -> HalCapabilities {
        hal_capabilities(10_000.0, 1_766_000_000.0, 3_200_000.0, false, false, 0.0)
    }

    fn tune(&mut self, center_hz: f64) -> Result<(), HalError> {
        if !center_hz.is_finite() || center_hz < 10_000.0 || center_hz > (u32::MAX as f64) {
            return Err(HalError::FrequencyOutOfRange(
                center_hz,
                10_000.0,
                u32::MAX as f64,
            ));
        }
        self.state.center_hz = center_hz;
        // Enable RTL-SDR V3/V4 direct Q-branch below 24 MHz when connected
        let direct_mode = if center_hz < 24_000_000.0 { 2 } else { 0 };
        self.send_rtl_cmd(0x09, direct_mode)?;
        self.send_rtl_cmd(0x01, center_hz.round() as u32)
    }

    fn set_sample_rate(&mut self, rate_hz: f64) -> Result<(), HalError> {
        if !rate_hz.is_finite() || rate_hz < 225_000.0 || rate_hz > 3_200_000.0 {
            return Err(HalError::SampleRateExceeded(rate_hz, 3_200_000.0));
        }
        self.state.sample_rate_hz = rate_hz;
        self.send_rtl_cmd(0x02, rate_hz.round() as u32)
    }

    fn set_gain(&mut self, gain_db: f64) -> Result<(), HalError> {
        let clamped = if gain_db.is_finite() {
            gain_db.clamp(0.0, 49.6)
        } else {
            20.0
        };
        self.state.gain_db = clamped;
        self.send_rtl_cmd(0x03, 1)?;
        self.send_rtl_cmd(0x04, (clamped * 10.0).round() as u32)
    }

    fn set_bias_tee(&mut self, enabled: bool) -> Result<(), HalError> {
        self.state.bias_tee = enabled;
        self.send_rtl_cmd(0x0E, u32::from(enabled))
    }

    fn set_clock_ppm(&mut self, ppm: f64) -> Result<(), HalError> {
        let clean = if ppm.is_finite() {
            ppm.clamp(-200.0, 200.0)
        } else {
            0.0
        };
        self.state.clock_ppm = clean;
        self.send_rtl_cmd(0x05, (clean.round() as i32) as u32)
    }

    fn read_iq(&mut self, count: usize) -> Result<Vec<[f32; 2]>, HalError> {
        let tcp = self
            .stream
            .as_mut()
            .ok_or_else(|| HalError::Io("network stream not connected".to_string()))?;
        let mut raw = vec![0u8; count * 2];
        tcp.read_exact(&mut raw)
            .map_err(|e| HalError::Io(e.to_string()))?;
        let mut out = Vec::with_capacity(count);
        for pair in raw.chunks_exact(2) {
            let i = ((pair[0] as f32) - 127.5) / 127.5;
            let q = ((pair[1] as f32) - 127.5) / 127.5;
            out.push([i, q]);
        }
        Ok(out)
    }

    fn telemetry(&self) -> HalTelemetry {
        self.state.base_telemetry(30.0, 0.0)
    }
}

pub struct RigHamlibHal {
    endpoint: String,
    center_hz: f64,
    mode: String,
    tx_active: bool,
    stream: Option<TcpStream>,
}

impl RigHamlibHal {
    pub fn new(endpoint: String) -> Self {
        Self {
            endpoint,
            center_hz: 14_074_000.0,
            mode: "USB".to_string(),
            tx_active: false,
            stream: None,
        }
    }

    pub fn format_rigctl_freq(hz: f64) -> String {
        format!("F {:.0}\n", hz)
    }

    pub fn format_rigctl_ptt(tx: bool) -> String {
        format!("T {}\n", if tx { 1 } else { 0 })
    }

    pub fn connect(&mut self) -> Result<(), HalError> {
        let tcp = connect_tcp_endpoint(&self.endpoint, "rigctld address", 100)?;
        self.stream = Some(tcp);
        Ok(())
    }

    fn write_rigctl_cmd(&mut self, cmd: &str) -> Result<(), HalError> {
        if let Some(ref mut s) = self.stream {
            s.write_all(cmd.as_bytes())
                .map_err(|e| HalError::Io(e.to_string()))?;
            let mut reader = BufReader::new(s);
            let mut line = String::new();
            let _ = reader.read_line(&mut line);
        }
        Ok(())
    }
}

impl RadioHal for RigHamlibHal {
    fn info(&self) -> HalDeviceInfo {
        hal_info(
            format!("hamlib_{}", self.endpoint),
            "rig_hamlib",
            format!("Hamlib rigctld ({}, {})", self.endpoint, self.mode),
        )
    }

    fn capabilities(&self) -> HalCapabilities {
        hal_capabilities(100_000.0, 450_000_000.0, 48_000.0, true, false, 0.5)
    }

    fn tune(&mut self, center_hz: f64) -> Result<(), HalError> {
        self.center_hz = center_hz;
        self.write_rigctl_cmd(&Self::format_rigctl_freq(center_hz))
    }

    fn set_tx_active(&mut self, active: bool) -> Result<(), HalError> {
        self.tx_active = active;
        self.write_rigctl_cmd(&Self::format_rigctl_ptt(active))
    }

    fn telemetry(&self) -> HalTelemetry {
        let (amps, fwd, rev) = if self.tx_active { (16.0, 50.0, 0.5) } else { (1.2, 0.0, 0.0) };
        tx_telemetry_snapshot(self.center_hz, 48_000.0, 0.0, "SO-239", 0.5, self.tx_active, 34.0, amps, fwd, rev)
    }
}

pub struct SerialLoRaHal {
    profile: HardwareProfile,
    center_hz: f64,
    tx_active: bool,
    tx_queue: Vec<Vec<u8>>,
}

impl SerialLoRaHal {
    pub fn new(profile: HardwareProfile) -> Self {
        Self {
            profile,
            center_hz: 906_875_000.0,
            tx_active: false,
            tx_queue: Vec::new(),
        }
    }

    pub fn queue_packet(&mut self, payload: &[u8]) {
        self.tx_queue.push(payload.to_vec());
    }

    pub fn queued_packets(&self) -> usize {
        self.tx_queue.len()
    }
}

impl RadioHal for SerialLoRaHal {
    fn info(&self) -> HalDeviceInfo {
        profile_hal_info(&self.profile, "serial_lora")
    }

    fn capabilities(&self) -> HalCapabilities {
        profile_hal_capabilities(&self.profile, 500_000.0, true, self.profile.clock_ppm.unwrap_or(10.0))
    }

    fn tune(&mut self, center_hz: f64) -> Result<(), HalError> {
        validate_profile_freq(&self.profile, center_hz)?;
        self.center_hz = center_hz;
        Ok(())
    }

    fn set_tx_active(&mut self, active: bool) -> Result<(), HalError> {
        self.tx_active = active;
        Ok(())
    }

    fn telemetry(&self) -> HalTelemetry {
        let (amps, fwd) = if self.tx_active { (0.12, 0.16) } else { (0.015, 0.0) };
        let ppm = self.profile.clock_ppm.unwrap_or(10.0);
        tx_telemetry_snapshot(self.center_hz, 250_000.0, 22.0, &self.profile.connector, ppm, self.tx_active, 31.0, amps, fwd, 0.0)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct AmpTelemetryFrame {
    pub forward_w: f32,
    pub reflected_w: f32,
    pub temp_c: f32,
    pub supply_v: f32,
    pub current_a: f32,
    pub interlock_closed: bool,
    pub dummy_load_route: bool,
    pub band_bcd: u8,
}

pub struct AmplifierLinkHal {
    profile: HardwareProfile,
    last_frame: AmpTelemetryFrame,
}

impl AmplifierLinkHal {
    pub fn new(profile: HardwareProfile) -> Self {
        Self {
            profile,
            last_frame: AmpTelemetryFrame {
                forward_w: 0.0,
                reflected_w: 0.0,
                temp_c: 28.0,
                supply_v: 13.8,
                current_a: 0.4,
                interlock_closed: true,
                dummy_load_route: true,
                band_bcd: 0x03,
            },
        }
    }

    pub fn parse_telemetry_line(line: &str) -> Result<AmpTelemetryFrame, HalError> {
        let parts: Vec<&str> = line.trim().split(',').collect();
        if parts.len() != 8 {
            return Err(HalError::Protocol(format!(
                "expected 8 CSV fields in amp telemetry frame, got {}",
                parts.len()
            )));
        }
        let parse_f = |s: &str| {
            s.parse::<f32>()
                .map_err(|e| HalError::Protocol(e.to_string()))
        };
        Ok(AmpTelemetryFrame {
            forward_w: parse_f(parts[0])?,
            reflected_w: parse_f(parts[1])?,
            temp_c: parse_f(parts[2])?,
            supply_v: parse_f(parts[3])?,
            current_a: parse_f(parts[4])?,
            interlock_closed: parts[5] == "1",
            dummy_load_route: parts[6] == "1",
            band_bcd: parts[7]
                .parse::<u8>()
                .map_err(|e| HalError::Protocol(e.to_string()))?,
        })
    }

    pub fn update_frame(&mut self, frame: AmpTelemetryFrame) {
        self.last_frame = frame;
    }

    pub fn last_frame(&self) -> &AmpTelemetryFrame {
        &self.last_frame
    }

    pub fn profile(&self) -> &HardwareProfile {
        &self.profile
    }
}

#[cfg(feature = "soapysdr")]
pub struct SoapyBridgeHal {
    profile: HardwareProfile,
    state: CommonRadioState,
}

#[cfg(feature = "soapysdr")]
impl SoapyBridgeHal {
    pub fn from_profile(profile: HardwareProfile) -> Self {
        let center_hz = (profile.min_hz + profile.max_hz).min(100_100_000.0).max(profile.min_hz);
        let sample_rate_hz = profile.max_sample_rate_hz.unwrap_or(2_048_000.0).min(2_400_000.0);
        let clock_ppm = profile.clock_ppm.unwrap_or(0.0);
        Self {
            profile,
            state: CommonRadioState::new(center_hz, sample_rate_hz, "RX", clock_ppm),
        }
    }
}

#[cfg(feature = "soapysdr")]
impl RadioHal for SoapyBridgeHal {
    fn info(&self) -> HalDeviceInfo {
        profile_hal_info(&self.profile, "soapy_bridge")
    }

    fn capabilities(&self) -> HalCapabilities {
        profile_hal_capabilities(&self.profile, 2_400_000.0, false, self.state.clock_ppm)
    }

    fn tune(&mut self, center_hz: f64) -> Result<(), HalError> {
        validate_profile_freq(&self.profile, center_hz)?;
        self.state.center_hz = center_hz;
        Ok(())
    }

    fn set_sample_rate(&mut self, rate_hz: f64) -> Result<(), HalError> {
        let max_sr = self.profile.max_sample_rate_hz.unwrap_or(2_400_000.0);
        if rate_hz > max_sr {
            return Err(HalError::SampleRateExceeded(rate_hz, max_sr));
        }
        self.state.sample_rate_hz = rate_hz;
        Ok(())
    }

    fn set_gain(&mut self, gain_db: f64) -> Result<(), HalError> {
        let max_g = self.profile.gain_db.unwrap_or(50.0);
        self.state.gain_db = gain_db.clamp(0.0, max_g);
        Ok(())
    }

    delegate_common_radio_controls!();

    fn read_iq(&mut self, _count: usize) -> Result<Vec<[f32; 2]>, HalError> {
        Err(HalError::Io(
            "SoapySDR runtime not linked; connect via SoapySDR driver session before reading IQ.".to_string(),
        ))
    }

    fn set_tx_active(&mut self, active: bool) -> Result<(), HalError> {
        if !self.capabilities().can_tx {
            reject_tx_for_rx_only(active)?;
        }
        self.state.tx_active = active;
        Ok(())
    }

    fn telemetry(&self) -> HalTelemetry {
        self.state.base_telemetry(32.0, 0.45)
    }
}
