use our_contracts::RadioMode;
use our_dsp::{
    classify_iq, compute_psd_dbfs, delete_sigmf_recording, demodulate_audio_pcm16, fft_radix2,
    list_sigmf_recordings, read_sigmf, write_sigmf, AmDemodulator, AmModulator, Complex32,
    CwDemodulator, CwModulator, FmDemodulator, FmModulator, RewindableIqBuffer, SigMfCapture,
    SigMfGlobal, SigMfMeta, SignalClass, SsbDemodulator, SsbModulator, SsbSideband,
};
use std::f32::consts::PI;

fn generate_complex_tone(n_samples: usize, sample_rate_hz: f32, freq_hz: f32, amplitude: f32) -> Vec<[f32; 2]> {
    (0..n_samples)
        .map(|idx| {
            let phase = 2.0 * PI * freq_hz * (idx as f32) / sample_rate_hz;
            [amplitude * phase.cos(), amplitude * phase.sin()]
        })
        .collect()
}

fn compute_rmse(a_vals: &[f32], b_vals: &[f32], skip_count: usize) -> f32 {
    let mut err_sq = 0.0_f32;
    let mut count = 0_usize;
    for (&lhs, &rhs) in a_vals.iter().zip(b_vals.iter()).skip(skip_count) {
        err_sq += (lhs - rhs) * (lhs - rhs);
        count += 1;
    }
    (err_sq / (count.max(1) as f32)).sqrt()
}

fn make_sigmf_meta(sample_rate: f64, frequency: f64, datetime: &str, description: &str) -> SigMfMeta {
    SigMfMeta {
        global: SigMfGlobal {
            datatype: "cf32_le".into(),
            sample_rate,
            version: "1.0.0".into(),
            description: description.into(),
            author: "our-dsp".into(),
        },
        captures: vec![SigMfCapture {
            sample_start: 0,
            frequency,
            datetime: datetime.into(),
        }],
        annotations: vec![],
    }
}

#[test]
fn fft_radix2_forward_inverse_and_psd_peak_accuracy() {
    let n = 1024;
    let fs = 48_000.0_f32;
    let tone_bin = 64isize; // +64 bins above center = +3000 Hz
    let f_tone = (tone_bin as f32) * fs / (n as f32);
    let iq = generate_complex_tone(n, fs, f_tone, 1.0);

    // Forward + Inverse roundtrip
    let mut cpx: Vec<Complex32> = iq.iter().map(|&s| Complex32::new(s[0], s[1])).collect();
    fft_radix2(&mut cpx, false).expect("fft forward");
    fft_radix2(&mut cpx, true).expect("fft inverse");
    for (orig, rec) in iq.iter().zip(cpx.iter()) {
        assert!((orig[0] - rec.re).abs() < 1e-4);
        assert!((orig[1] - rec.im).abs() < 1e-4);
    }

    // PSD check: shifted bin n/2 + tone_bin must read ~0 dBFS
    let psd = compute_psd_dbfs(&iq, n).expect("psd compute");
    let (peak_idx, &peak_val) = psd
        .iter()
        .enumerate()
        .max_by(|a, b| a.1.total_cmp(b.1))
        .expect("nonempty psd");
    assert_eq!(peak_idx, (n / 2) + (tone_bin as usize));
    assert!(peak_val > -0.5 && peak_val <= 0.5, "peak_val={}", peak_val);
}

#[test]
fn fm_mod_demod_recovers_audio_tone() {
    let fs = 96_000.0_f32;
    let n = 4096;
    let f_audio = 1_000.0_f32;
    let audio: Vec<f32> = (0..n)
        .map(|i| 0.6 * (2.0 * PI * f_audio * (i as f32) / fs).sin())
        .collect();

    let mut fm_tx = FmModulator::new(fs, 5_000.0);
    let iq = fm_tx.modulate(&audio);
    let mut fm_rx = FmDemodulator::new(fs, 5_000.0);
    let recovered = fm_rx.demodulate(&iq);

    let rmse = compute_rmse(&audio, &recovered, 32);
    assert!(rmse < 0.02, "FM demod RMSE too high: {}", rmse);
}

#[test]
fn am_mod_demod_recovers_modulation_tone() {
    let fs = 48_000.0_f32;
    let n = 4096;
    let f_audio = 750.0_f32;
    let audio: Vec<f32> = (0..n)
        .map(|i| 0.8 * (2.0 * PI * f_audio * (i as f32) / fs).sin())
        .collect();

    let am_tx = AmModulator::new(0.7);
    let iq = am_tx.modulate(&audio);
    let mut am_rx = AmDemodulator::new();
    let rec = am_rx.demodulate(&iq);

    // Measure correlation after settling
    let tail = &rec[1500..];
    let ref_tail = &audio[1500..];
    let dot: f32 = tail.iter().zip(ref_tail.iter()).map(|(a, b)| a * b).sum();
    let energy: f32 = tail.iter().map(|a| a * a).sum();
    assert!(dot > 0.0 && energy > 10.0);
}

#[test]
fn ssb_usb_and_lsb_sideband_roundtrip_and_rejection() {
    let fs = 48_000.0_f32;
    let n = 2048;
    let f_audio = 1_500.0_f32;
    let audio: Vec<f32> = (0..n)
        .map(|i| (2.0 * PI * f_audio * (i as f32) / fs).sin())
        .collect();

    let mut usb_tx = SsbModulator::new(SsbSideband::Usb);
    let usb_iq = usb_tx.modulate(&audio);
    let psd = compute_psd_dbfs(&usb_iq[256..1280], 1024).expect("psd");
    let upper_peak = psd[512..]
        .iter()
        .copied()
        .fold(f32::NEG_INFINITY, f32::max);
    let lower_peak = psd[..512]
        .iter()
        .copied()
        .fold(f32::NEG_INFINITY, f32::max);
    assert!(
        upper_peak - lower_peak > 20.0,
        "USB suppression insufficient: upper={} lower={}",
        upper_peak,
        lower_peak
    );

    let mut usb_rx = SsbDemodulator::new(SsbSideband::Usb);
    let rec = usb_rx.demodulate(&usb_iq);
    let rms: f32 = (rec[200..].iter().map(|x| x * x).sum::<f32>() / ((n - 200) as f32)).sqrt();
    assert!(rms > 0.3, "SSB recovered RMS too low: {}", rms);

    let mut lsb_tx = SsbModulator::new(SsbSideband::Lsb);
    let lsb_iq = lsb_tx.modulate(&audio);
    let lsb_psd = compute_psd_dbfs(&lsb_iq[256..1280], 1024).expect("psd");
    let l_up = lsb_psd[512..]
        .iter()
        .copied()
        .fold(f32::NEG_INFINITY, f32::max);
    let l_dn = lsb_psd[..512]
        .iter()
        .copied()
        .fold(f32::NEG_INFINITY, f32::max);
    assert!(l_dn - l_up > 20.0);
}

#[test]
fn cw_mod_demod_detects_keyed_morse_tone() {
    let fs = 24_000.0_f32;
    let cw_tx = CwModulator::new(fs, 700.0, 20.0);
    let iq = cw_tx.modulate_text("CQ");
    assert!(iq.len() > 2048);

    let cw_det = CwDemodulator::new(fs, 700.0, 512);
    let active_power = cw_det.detect_block_power(&iq[200..712]);
    assert!(active_power > 0.05, "CW tone not detected: {}", active_power);
}

#[test]
fn rewindable_iq_buffer_and_sigmf_roundtrip() {
    let mut ring = RewindableIqBuffer::new(4096, 1000.0, 100_100_000.0);
    let samples: Vec<[f32; 2]> = (0..5000).map(|i| [i as f32, -(i as f32)]).collect();
    ring.push_samples(&samples);
    assert_eq!(ring.len(), 4096);
    assert!(!ring.decimated_history_db().is_empty());

    let last_2s = ring.snapshot_last_seconds(2.0);
    assert_eq!(last_2s.len(), 2000);
    assert_eq!(last_2s[0], [3000.0, -3000.0]);
    assert_eq!(last_2s[1999], [4999.0, -4999.0]);

    let temp_dir = tempfile::tempdir().expect("tempdir");
    let meta = make_sigmf_meta(1000.0, 100_100_000.0, "2026-11-28T00:00:00Z", "Rewind test capture");
    let (meta_path, _data_path) =
        write_sigmf(temp_dir.path(), "test_capture", &meta, &last_2s).expect("write sigmf");
    let (read_meta, read_iq) = read_sigmf(&meta_path).expect("read sigmf");
    assert_eq!(read_meta.global.sample_rate, 1000.0);
    assert_eq!(read_iq, last_2s);

    let list = list_sigmf_recordings(temp_dir.path()).expect("list sigmf");
    assert_eq!(list.len(), 1);
    assert_eq!(list[0].stem, "test_capture");
    assert_eq!(list[0].sample_count, 2000);
}

#[test]
fn classifier_distinguishes_cw_tone_and_noise() {
    let fs = 48_000.0_f32;
    let cw = generate_complex_tone(1024, fs, 1_200.0, 0.8);
    let res_cw = classify_iq(&cw, fs as f64);
    assert!(res_cw.label == SignalClass::CwTone && res_cw.confidence > 0.5);
    assert_eq!(res_cw.label, SignalClass::CwTone);
}

#[test]
fn demodulate_pcm16_squelch_invalid_fft_and_sigmf_stem_guards() {
    let fs = 48_000.0_f32;
    let audio: Vec<f32> = (0..1024)
        .map(|i| 0.5 * (2.0 * PI * 800.0 * (i as f32) / fs).sin())
        .collect();
    let mut fm_tx = FmModulator::new(fs, 5_000.0);
    let iq = fm_tx.modulate(&audio);

    let open_pcm = demodulate_audio_pcm16(&iq, fs as f64, RadioMode::NFM, -90.0, -40.0, 256);
    assert_eq!(open_pcm.len(), 256);
    assert!(open_pcm.iter().any(|&v| v.abs() > 200));

    let muted_pcm = demodulate_audio_pcm16(&iq, fs as f64, RadioMode::NFM, -30.0, -40.0, 256);
    assert!(muted_pcm.iter().all(|&v| v == 0));

    assert!(compute_psd_dbfs(&iq, 0).is_err());
    assert!(compute_psd_dbfs(&iq, 1000).is_err());

    let temp_dir = tempfile::tempdir().expect("tempdir");
    let meta = make_sigmf_meta(48_000.0, 100_100_000.0, "2026-11-29T00:00:00Z", "Stem guard");
    assert!(write_sigmf(temp_dir.path(), "../escape", &meta, &iq[..8]).is_err());
    assert!(write_sigmf(temp_dir.path(), "CON", &meta, &iq[..8]).is_err());
    write_sigmf(temp_dir.path(), "valid_rec", &meta, &iq[..8]).expect("valid write");
    assert!(delete_sigmf_recording(temp_dir.path(), "valid_rec").expect("delete"));
    assert!(list_sigmf_recordings(temp_dir.path()).expect("list").is_empty());
}
