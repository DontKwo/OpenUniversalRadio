//! Zero-dependency `#![no_std]` WASM DSP plugin implementing a Goertzel complex IQ tone detector.
#![cfg_attr(all(target_arch = "wasm32", not(test)), no_std)]

use core::f32::consts::TAU;
use core::sync::atomic::{AtomicU32, Ordering};

const PLUGIN_INFO_JSON: &[u8] =
    b"{\"id\":\"our.dsp.goertzel_tone\",\"name\":\"Goertzel Tone Detector\",\"version\":\"0.1.0\",\"abi\":1,\"permissions\":[\"receive\",\"audio\"]}\0";

const SCRATCH_FLOATS: usize = 4096;
static mut IQ_SCRATCH_BUFFER: [f32; SCRATCH_FLOATS] = [0.0; SCRATCH_FLOATS];

// Store IEEE-754 f32 bits atomically so `#![no_std]` needs no mutexes.
static SAMPLE_RATE_BITS: AtomicU32 = AtomicU32::new(48_000.0f32.to_bits());

#[cfg(all(target_arch = "wasm32", not(test)))]
#[panic_handler]
fn panic_handler(_info: &core::panic::PanicInfo<'_>) -> ! {
    loop {}
}

#[inline]
fn wrap_angle(mut angle_rad: f32) -> f32 {
    let pi = core::f32::consts::PI;
    while angle_rad > pi {
        angle_rad -= TAU;
    }
    while angle_rad < -pi {
        angle_rad += TAU;
    }
    angle_rad
}

fn sin_cos_approx(angle_rad: f32) -> (f32, f32) {
    let half_pi = core::f32::consts::FRAC_PI_2;
    let wrapped = wrap_angle(angle_rad);
    // Reduce to [-pi/2, pi/2] for tight polynomial convergence.
    let (quad_angle, cos_sign) = if wrapped > half_pi {
        (core::f32::consts::PI - wrapped, -1.0f32)
    } else if wrapped < -half_pi {
        (-core::f32::consts::PI - wrapped, -1.0f32)
    } else {
        (wrapped, 1.0f32)
    };
    let sq = quad_angle * quad_angle;
    let sin_val = quad_angle * (1.0 - sq * (1.0 / 6.0 - sq * (1.0 / 120.0 - sq / 5040.0)));
    let cos_mag = 1.0 - sq * (0.5 - sq * (1.0 / 24.0 - sq * (1.0 / 720.0 - sq / 40320.0)));
    (sin_val, cos_sign * cos_mag)
}

fn goertzel_complex_power(iq_interleaved: &[f32], sample_rate_hz: f32, target_hz: f32) -> f32 {
    let pair_count = iq_interleaved.len() / 2;
    if pair_count == 0 || sample_rate_hz <= 0.0 || target_hz <= 0.0 {
        return 0.0;
    }
    let omega_rad = TAU * target_hz / sample_rate_hz;
    let (sin_w, cos_w) = sin_cos_approx(omega_rad);
    let coeff = 2.0 * cos_w;

    let mut s_re_prev1 = 0.0f32;
    let mut s_re_prev2 = 0.0f32;
    let mut s_im_prev1 = 0.0f32;
    let mut s_im_prev2 = 0.0f32;

    let mut pair_idx = 0usize;
    while pair_idx < pair_count {
        let base_idx = pair_idx * 2;
        let sample_i = iq_interleaved[base_idx];
        let sample_q = iq_interleaved[base_idx + 1];

        let s_re_next = sample_i + coeff * s_re_prev1 - s_re_prev2;
        s_re_prev2 = s_re_prev1;
        s_re_prev1 = s_re_next;

        let s_im_next = sample_q + coeff * s_im_prev1 - s_im_prev2;
        s_im_prev2 = s_im_prev1;
        s_im_prev1 = s_im_next;

        pair_idx += 1;
    }

    let dft_re = s_re_prev1 - (s_re_prev2 * cos_w + s_im_prev2 * sin_w);
    let dft_im = s_im_prev1 - (s_im_prev2 * cos_w - s_re_prev2 * sin_w);
    (dft_re * dft_re + dft_im * dft_im) / ((pair_count * pair_count) as f32)
}

/// Returns pointer to NUL-terminated JSON metadata describing plugin ABI and permissions.
#[no_mangle]
pub extern "C" fn our_plugin_info() -> *const u8 {
    PLUGIN_INFO_JSON.as_ptr()
}

/// Returns byte length of plugin metadata JSON excluding trailing NUL.
#[no_mangle]
pub extern "C" fn our_plugin_info_len() -> usize {
    PLUGIN_INFO_JSON.len() - 1
}

/// Returns mutable pointer to static WASM scratch buffer for host IQ uploads.
#[no_mangle]
pub extern "C" fn our_dsp_scratch_ptr() -> *mut f32 {
    core::ptr::addr_of_mut!(IQ_SCRATCH_BUFFER) as *mut f32
}

/// Returns capacity of the static WASM scratch buffer in f32 elements.
#[no_mangle]
pub extern "C" fn our_dsp_scratch_len() -> usize {
    SCRATCH_FLOATS
}

/// Initializes sample rate for subsequent `our_dsp_process_iq` calls.
#[no_mangle]
pub extern "C" fn our_dsp_init(sample_rate_hz: f32) -> i32 {
    if !sample_rate_hz.is_finite() || sample_rate_hz < 1_000.0 || sample_rate_hz > 100_000_000.0 {
        return -1;
    }
    SAMPLE_RATE_BITS.store(sample_rate_hz.to_bits(), Ordering::Relaxed);
    0
}

/// Scans interleaved `[I, Q, ...]` f32 samples from valid `ptr` (`len` floats) and returns tone Hz.
#[no_mangle]
pub unsafe extern "C" fn our_dsp_process_iq(ptr: *const f32, len: usize) -> f32 {
    if ptr.is_null() || len < 4 || len % 2 != 0 || len > SCRATCH_FLOATS * 64 {
        return 0.0;
    }
    let scratch_start = core::ptr::addr_of!(IQ_SCRATCH_BUFFER) as usize;
    let scratch_end = scratch_start + SCRATCH_FLOATS * core::mem::size_of::<f32>();
    let ptr_addr = ptr as usize;
    if ptr_addr >= scratch_start && ptr_addr < scratch_end {
        let offset_floats = (ptr_addr - scratch_start) / core::mem::size_of::<f32>();
        if offset_floats + len > SCRATCH_FLOATS {
            return 0.0;
        }
    }
    let iq_slice = unsafe { core::slice::from_raw_parts(ptr, len) };
    detect_dominant_tone_hz(iq_slice, f32::from_bits(SAMPLE_RATE_BITS.load(Ordering::Relaxed)))
}

/// Pure safe Rust entrypoint executing coarse-to-fine Goertzel peak detection.
pub fn detect_dominant_tone_hz(iq_interleaved: &[f32], sample_rate_hz: f32) -> f32 {
    let pair_count = iq_interleaved.len() / 2;
    if pair_count < 2 || sample_rate_hz <= 0.0 {
        return 0.0;
    }

    let mut total_energy = 0.0f32;
    let mut pair_idx = 0usize;
    while pair_idx < pair_count {
        let val_i = iq_interleaved[pair_idx * 2];
        let val_q = iq_interleaved[pair_idx * 2 + 1];
        total_energy += val_i * val_i + val_q * val_q;
        pair_idx += 1;
    }
    let mean_power = total_energy / (pair_count as f32);
    if mean_power < 1e-6 {
        return 0.0;
    }

    let max_scan_hz = (sample_rate_hz * 0.45).min(3_500.0);
    let mut best_hz = 0.0f32;
    let mut best_power = 0.0f32;

    let mut scan_hz = 50.0f32;
    while scan_hz <= max_scan_hz {
        let bin_power = goertzel_complex_power(iq_interleaved, sample_rate_hz, scan_hz);
        if bin_power > best_power {
            best_power = bin_power;
            best_hz = scan_hz;
        }
        scan_hz += 25.0;
    }

    if best_power < mean_power * 0.15 {
        return 0.0;
    }

    let fine_start_hz = (best_hz - 24.0).max(20.0);
    let fine_end_hz = (best_hz + 24.0).min(max_scan_hz);
    let mut fine_hz = fine_start_hz;
    let mut refined_hz = best_hz;
    while fine_hz <= fine_end_hz {
        let bin_power = goertzel_complex_power(iq_interleaved, sample_rate_hz, fine_hz);
        if bin_power > best_power {
            best_power = bin_power;
            refined_hz = fine_hz;
        }
        fine_hz += 2.0;
    }
    refined_hz
}

#[cfg(test)]
mod tests {
    use super::*;

    fn generate_iq_tone(sample_rate_hz: f32, tone_hz: f32, pair_count: usize) -> Vec<f32> {
        let mut samples = Vec::with_capacity(pair_count * 2);
        for sample_idx in 0..pair_count {
            let phase = TAU * tone_hz * (sample_idx as f32) / sample_rate_hz;
            samples.push(phase.cos());
            samples.push(phase.sin());
        }
        samples
    }

    #[test]
    fn exposes_valid_plugin_metadata_and_init() {
        assert_eq!(our_dsp_init(-100.0), -1);
        assert_eq!(our_dsp_init(48_000.0), 0);
        let ptr = our_plugin_info();
        let len = our_plugin_info_len();
        let bytes = unsafe { core::slice::from_raw_parts(ptr, len) };
        let text = core::str::from_utf8(bytes).expect("valid utf-8 plugin json");
        assert!(text.contains("our.dsp.goertzel_tone"));
        assert!(text.contains("permissions"));
    }

    #[test]
    fn detects_complex_tones_and_rejects_silence() {
        let sample_rate_hz = 48_000.0;
        assert_eq!(our_dsp_init(sample_rate_hz), 0);

        let silence = vec![0.0f32; 1024];
        let detected_silence =
            unsafe { our_dsp_process_iq(silence.as_ptr(), silence.len()) };
        assert_eq!(detected_silence, 0.0);

        for expected_hz in [440.0f32, 1_000.0, 1_200.0, 2_200.0] {
            let iq = generate_iq_tone(sample_rate_hz, expected_hz, 2048);
            let detected_hz = unsafe { our_dsp_process_iq(iq.as_ptr(), iq.len()) };
            let error_hz = (detected_hz - expected_hz).abs();
            assert!(
                error_hz <= 4.0,
                "expected {expected_hz} Hz, got {detected_hz} Hz"
            );
        }
    }
}
