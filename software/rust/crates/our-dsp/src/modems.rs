use crate::fft::Complex32;
use our_contracts::RadioMode;
use std::f32::consts::PI;

pub struct FmModulator {
    sample_rate_hz: f32,
    max_dev_hz: f32,
    phase: f32,
}

impl FmModulator {
    pub fn new(sample_rate_hz: f32, max_dev_hz: f32) -> Self {
        Self {
            sample_rate_hz: sample_rate_hz.max(1.0),
            max_dev_hz,
            phase: 0.0,
        }
    }

    pub fn modulate(&mut self, audio: &[f32]) -> Vec<[f32; 2]> {
        let scale = 2.0 * PI * self.max_dev_hz / self.sample_rate_hz;
        let mut out = Vec::with_capacity(audio.len());
        for &m in audio {
            let clamped = m.clamp(-1.0, 1.0);
            self.phase = (self.phase + scale * clamped).rem_euclid(2.0 * PI);
            out.push([self.phase.cos(), self.phase.sin()]);
        }
        out
    }
}

pub struct FmDemodulator {
    gain: f32,
    prev: Complex32,
}

impl FmDemodulator {
    pub fn new(sample_rate_hz: f32, max_dev_hz: f32) -> Self {
        let denom = (2.0 * PI * max_dev_hz.max(1.0)).max(1e-6);
        Self {
            gain: sample_rate_hz / denom,
            prev: Complex32::new(1.0, 0.0),
        }
    }

    pub fn demodulate(&mut self, iq: &[[f32; 2]]) -> Vec<f32> {
        let mut out = Vec::with_capacity(iq.len());
        for &s in iq {
            let cur = Complex32::new(s[0], s[1]);
            let prod = cur.mul(self.prev.conj());
            let dphi = prod.im.atan2(prod.re);
            self.prev = cur;
            out.push((dphi * self.gain).clamp(-1.5, 1.5));
        }
        out
    }
}

pub struct AmModulator {
    mod_index: f32,
}

impl AmModulator {
    pub fn new(mod_index: f32) -> Self {
        Self {
            mod_index: mod_index.clamp(0.0, 1.0),
        }
    }

    pub fn modulate(&self, audio: &[f32]) -> Vec<[f32; 2]> {
        let norm = 1.0 / (1.0 + self.mod_index);
        audio
            .iter()
            .map(|&m| {
                let env = (1.0 + self.mod_index * m.clamp(-1.0, 1.0)) * norm;
                [env, 0.0]
            })
            .collect()
    }
}

pub struct AmDemodulator {
    dc_est: f32,
    alpha: f32,
}

impl AmDemodulator {
    pub fn new() -> Self {
        Self {
            dc_est: 0.0,
            alpha: 0.005,
        }
    }

    pub fn demodulate(&mut self, iq: &[[f32; 2]]) -> Vec<f32> {
        let mut out = Vec::with_capacity(iq.len());
        for &s in iq {
            let mag = (s[0] * s[0] + s[1] * s[1]).sqrt();
            self.dc_est += self.alpha * (mag - self.dc_est);
            out.push(mag - self.dc_est);
        }
        out
    }
}

impl Default for AmDemodulator {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SsbSideband {
    Usb,
    Lsb,
}

pub struct HilbertFilter {
    taps: Vec<f32>,
    ring: Vec<f32>,
    pos: usize,
}

impl HilbertFilter {
    pub fn new(half_taps: usize) -> Self {
        let len = half_taps * 2 + 1;
        let center = half_taps as isize;
        let mut taps = vec![0.0_f32; len];
        let denom = (len - 1) as f32;
        for i in 0..len {
            let k = (i as isize) - center;
            if k != 0 && (k % 2) != 0 {
                let x = 2.0 * PI * (i as f32) / denom;
                let win = 0.42 - 0.5 * x.cos() + 0.08 * (2.0 * x).cos();
                taps[i] = (2.0 / (PI * (k as f32))) * win;
            }
        }
        Self {
            taps,
            ring: vec![0.0; len],
            pos: 0,
        }
    }

    pub fn process(&mut self, sample: f32) -> (f32, f32) {
        let len = self.ring.len();
        self.ring[self.pos] = sample;
        let center_offset = len / 2;
        let delay_idx = (self.pos + len - center_offset) % len;
        let real_delayed = self.ring[delay_idx];

        let mut imag = 0.0_f32;
        for (tap_idx, &h) in self.taps.iter().enumerate() {
            if h != 0.0 {
                let sample_idx = (self.pos + len - tap_idx) % len;
                imag += h * self.ring[sample_idx];
            }
        }
        self.pos = (self.pos + 1) % len;
        (real_delayed, imag)
    }
}

pub struct SsbModulator {
    sideband: SsbSideband,
    hilbert: HilbertFilter,
}

impl SsbModulator {
    pub fn new(sideband: SsbSideband) -> Self {
        Self {
            sideband,
            hilbert: HilbertFilter::new(63),
        }
    }

    pub fn modulate(&mut self, audio: &[f32]) -> Vec<[f32; 2]> {
        let sign = match self.sideband {
            SsbSideband::Usb => 1.0_f32,
            SsbSideband::Lsb => -1.0_f32,
        };
        let mut out = Vec::with_capacity(audio.len());
        for &m in audio {
            let (i_val, q_val) = self.hilbert.process(m);
            out.push([i_val, sign * q_val]);
        }
        out
    }
}

pub struct SsbDemodulator {
    sideband: SsbSideband,
    hilbert_q: HilbertFilter,
    delay_i: Vec<f32>,
    pos: usize,
}

impl SsbDemodulator {
    pub fn new(sideband: SsbSideband) -> Self {
        let half = 63;
        let len = half * 2 + 1;
        Self {
            sideband,
            hilbert_q: HilbertFilter::new(half),
            delay_i: vec![0.0; len],
            pos: 0,
        }
    }

    pub fn demodulate(&mut self, iq: &[[f32; 2]]) -> Vec<f32> {
        let len = self.delay_i.len();
        let half = len / 2;
        let mut out = Vec::with_capacity(iq.len());
        for &s in iq {
            self.delay_i[self.pos] = s[0];
            let delayed_i = self.delay_i[(self.pos + len - half) % len];
            self.pos = (self.pos + 1) % len;

            let (_, h_q) = self.hilbert_q.process(s[1]);
            let audio = match self.sideband {
                SsbSideband::Usb => delayed_i - h_q,
                SsbSideband::Lsb => delayed_i + h_q,
            };
            out.push(audio * 0.5);
        }
        out
    }
}

pub struct CwModulator {
    sample_rate_hz: f32,
    tone_hz: f32,
    samples_per_dit: usize,
}

impl CwModulator {
    pub fn new(sample_rate_hz: f32, tone_hz: f32, wpm: f32) -> Self {
        let dit_sec = 1.2 / wpm.max(5.0);
        let samples_per_dit = ((sample_rate_hz * dit_sec) as usize).max(4);
        Self {
            sample_rate_hz: sample_rate_hz.max(1.0),
            tone_hz,
            samples_per_dit,
        }
    }

    pub fn modulate_text(&self, text: &str) -> Vec<[f32; 2]> {
        let mut envelope = Vec::new();
        for ch in text.chars() {
            if ch == ' ' {
                envelope.extend(std::iter::repeat(0.0_f32).take(self.samples_per_dit * 4));
                continue;
            }
            let pattern = morse_pattern(ch);
            for (idx, sym) in pattern.bytes().enumerate() {
                let units = if sym == b'-' { 3 } else { 1 };
                let total = self.samples_per_dit * units;
                let ramp = (self.samples_per_dit / 5).max(1);
                for n in 0..total {
                    let env = if n < ramp {
                        0.5 * (1.0 - (PI * (n as f32) / (ramp as f32)).cos())
                    } else if n >= total - ramp {
                        0.5 * (1.0 - (PI * ((total - 1 - n) as f32) / (ramp as f32)).cos())
                    } else {
                        1.0
                    };
                    envelope.push(env);
                }
                if idx + 1 < pattern.len() {
                    envelope.extend(std::iter::repeat(0.0_f32).take(self.samples_per_dit));
                }
            }
            envelope.extend(std::iter::repeat(0.0_f32).take(self.samples_per_dit * 3));
        }

        let mut out = Vec::with_capacity(envelope.len());
        let dphi = 2.0 * PI * self.tone_hz / self.sample_rate_hz;
        for (i, &env) in envelope.iter().enumerate() {
            let phase = dphi * (i as f32);
            out.push([env * phase.cos(), env * phase.sin()]);
        }
        out
    }
}

pub struct CwDemodulator {
    omega: f32,
}

impl CwDemodulator {
    pub fn new(sample_rate_hz: f32, target_tone_hz: f32, block_len: usize) -> Self {
        let k = ((block_len as f32) * target_tone_hz / sample_rate_hz.max(1.0)).round();
        let omega = 2.0 * PI * k / (block_len.max(1) as f32);
        Self { omega }
    }

    pub fn detect_block_power(&self, iq: &[[f32; 2]]) -> f32 {
        if iq.is_empty() {
            return 0.0;
        }
        let cos_w = self.omega.cos();
        let sin_w = self.omega.sin();
        let mut p_re = 1.0_f32;
        let mut p_im = 0.0_f32;
        let mut acc_re = 0.0_f32;
        let mut acc_im = 0.0_f32;
        for &[re, im] in iq {
            // Multiply (re + j*im) by conj(p_re + j*p_im)
            acc_re += re * p_re + im * p_im;
            acc_im += im * p_re - re * p_im;
            let next_re = p_re * cos_w - p_im * sin_w;
            let next_im = p_re * sin_w + p_im * cos_w;
            p_re = next_re;
            p_im = next_im;
        }
        let n = iq.len() as f32;
        (acc_re * acc_re + acc_im * acc_im) / (n * n)
    }
}

pub fn demodulate_audio_pcm16(
    iq: &[[f32; 2]],
    sample_rate_hz: f64,
    mode: RadioMode,
    squelch_db: f32,
    peak_dbfs: f32,
    out_len: usize,
) -> Vec<i16> {
    if out_len == 0 || iq.is_empty() || !sample_rate_hz.is_finite() || peak_dbfs < squelch_db {
        return vec![0_i16; out_len];
    }

    // Channel low-pass decimate to audio working rate (~16-48 kS/s depending on mode)
    let block_n = iq.len().max(out_len);
    let stride = (block_n / out_len).max(1);
    let decimated: Vec<[f32; 2]> = iq
        .chunks(stride)
        .take(out_len)
        .map(|chunk| {
            let inv = 1.0 / (chunk.len() as f32);
            let mut sum_re = 0.0_f32;
            let mut sum_im = 0.0_f32;
            for &[r, i] in chunk {
                sum_re += r;
                sum_im += i;
            }
            [sum_re * inv, sum_im * inv]
        })
        .collect();

    let eff_fs = (sample_rate_hz as f32 / stride as f32).max(8_000.0);
    let raw_audio = match mode {
        RadioMode::FM => {
            let mut fm = FmDemodulator::new(eff_fs, 75_000.0);
            fm.demodulate(&decimated)
        }
        RadioMode::NFM | RadioMode::APRS => {
            let mut nfm = FmDemodulator::new(eff_fs, 5_000.0);
            nfm.demodulate(&decimated)
        }
        RadioMode::AM => {
            let mut am = AmDemodulator::new();
            am.demodulate(&decimated)
        }
        RadioMode::USB | RadioMode::FT8 => {
            let mut usb = SsbDemodulator::new(SsbSideband::Usb);
            usb.demodulate(&decimated)
        }
        RadioMode::LSB => {
            let mut lsb = SsbDemodulator::new(SsbSideband::Lsb);
            lsb.demodulate(&decimated)
        }
        RadioMode::CW => decimated
            .iter()
            .enumerate()
            .map(|(i, s)| {
                let env = (s[0] * s[0] + s[1] * s[1]).sqrt();
                let tone = (2.0 * PI * 700.0 * (i as f32) / eff_fs).sin();
                env * tone * 2.0
            })
            .collect(),
    };

    // Simple 1-pole de-emphasis/smoothing + RMS normalization to comfortable [-0.65, 0.65] range
    let mut lp = 0.0_f32;
    let alpha = 0.35_f32;
    let smoothed: Vec<f32> = raw_audio
        .iter()
        .map(|&s| {
            let clean = if s.is_finite() { s } else { 0.0 };
            lp += alpha * (clean - lp);
            lp
        })
        .collect();

    let peak = smoothed
        .iter()
        .map(|x| x.abs())
        .fold(0.0_f32, f32::max)
        .max(1e-4);
    let scale = (0.55_f32 / peak).min(12.0);

    let mut out = Vec::with_capacity(out_len);
    for idx in 0..out_len {
        let src = (idx * smoothed.len()) / out_len.max(1);
        let sample = (smoothed[src] * scale).clamp(-0.95, 0.95);
        out.push((sample * 32767.0) as i16);
    }
    out
}

fn morse_pattern(ch: char) -> &'static str {
    match ch.to_ascii_uppercase() {
        'A' => ".-",
        'B' => "-...",
        'C' => "-.-.",
        'D' => "-..",
        'E' => ".",
        'F' => "..-.",
        'G' => "--.",
        'H' => "....",
        'I' => "..",
        'J' => ".---",
        'K' => "-.-",
        'L' => ".-..",
        'M' => "--",
        'N' => "-.",
        'O' => "---",
        'P' => ".--.",
        'Q' => "--.-",
        'R' => ".-.",
        'S' => "...",
        'T' => "-",
        'U' => "..-",
        'V' => "...-",
        'W' => ".--",
        'X' => "-..-",
        'Y' => "-.--",
        'Z' => "--..",
        '0' => "-----",
        '1' => ".----",
        '2' => "..---",
        '3' => "...--",
        '4' => "....-",
        '5' => ".....",
        '6' => "-....",
        '7' => "--...",
        '8' => "---..",
        '9' => "----.",
        '/' => "-..-.",
        _ => "",
    }
}
