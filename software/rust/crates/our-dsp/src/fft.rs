use crate::DspError;
use std::f32::consts::PI;

#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Complex32 {
    pub re: f32,
    pub im: f32,
}

impl Complex32 {
    pub fn new(re: f32, im: f32) -> Self {
        Self { re, im }
    }

    pub fn norm_sq(self) -> f32 {
        self.re * self.re + self.im * self.im
    }

    pub fn norm(self) -> f32 {
        self.norm_sq().sqrt()
    }

    pub fn conj(self) -> Self {
        Self {
            re: self.re,
            im: -self.im,
        }
    }

    pub fn mul(self, rhs: Self) -> Self {
        Self {
            re: self.re * rhs.re - self.im * rhs.im,
            im: self.re * rhs.im + self.im * rhs.re,
        }
    }
}

pub fn fft_radix2(buf: &mut [Complex32], inverse: bool) -> Result<(), DspError> {
    let n = buf.len();
    if n == 0 || !n.is_power_of_two() {
        return Err(DspError::InvalidFftSize(n));
    }
    if n == 1 {
        return Ok(());
    }

    let mut j = 0usize;
    for i in 1..n {
        let mut bit = n >> 1;
        while (j & bit) != 0 {
            j ^= bit;
            bit >>= 1;
        }
        j ^= bit;
        if i < j {
            buf.swap(i, j);
        }
    }

    let sign = if inverse { 1.0_f32 } else { -1.0_f32 };
    let mut len = 2usize;
    while len <= n {
        let half = len / 2;
        let angle = sign * (2.0_f32 * PI) / (len as f32);
        let w_step = Complex32::new(angle.cos(), angle.sin());
        for start in (0..n).step_by(len) {
            let mut w = Complex32::new(1.0, 0.0);
            for k in 0..half {
                let u = buf[start + k];
                let t = w.mul(buf[start + k + half]);
                buf[start + k] = Complex32::new(u.re + t.re, u.im + t.im);
                buf[start + k + half] = Complex32::new(u.re - t.re, u.im - t.im);
                w = w.mul(w_step);
            }
        }
        len <<= 1;
    }

    if inverse {
        let inv_n = 1.0_f32 / (n as f32);
        for c in buf.iter_mut() {
            c.re *= inv_n;
            c.im *= inv_n;
        }
    }
    Ok(())
}

pub fn hann_window(len: usize) -> Vec<f32> {
    if len <= 1 {
        return vec![1.0; len];
    }
    let denom = (len - 1) as f32;
    (0..len)
        .map(|i| 0.5 * (1.0 - (2.0 * PI * (i as f32) / denom).cos()))
        .collect()
}

pub fn compute_psd_dbfs(iq: &[[f32; 2]], fft_size: usize) -> Result<Vec<f32>, DspError> {
    if fft_size == 0 || !fft_size.is_power_of_two() {
        return Err(DspError::InvalidFftSize(fft_size));
    }
    thread_local! {
        static CACHE: std::cell::RefCell<(usize, Vec<f32>, f32, Vec<Complex32>)> =
            const { std::cell::RefCell::new((0, Vec::new(), 1.0, Vec::new())) };
    }
    CACHE.with(|cell| {
        let mut cache = cell.borrow_mut();
        if cache.0 != fft_size {
            let win = hann_window(fft_size);
            let gain = win.iter().sum::<f32>().max(1e-9);
            cache.0 = fft_size;
            cache.1 = win;
            cache.2 = gain;
            cache.3.resize(fft_size, Complex32::default());
        }
        let (_, ref win, coherent_gain, ref mut buf) = *cache;
        buf.fill(Complex32::default());

        let copy_len = iq.len().min(fft_size);
        let offset = iq.len().saturating_sub(fft_size);
        for i in 0..copy_len {
            let w = win[i];
            buf[i] = Complex32::new(iq[offset + i][0] * w, iq[offset + i][1] * w);
        }

        fft_radix2(buf, false)?;

        // FFT shift: [-Fs/2 .. 0 .. +Fs/2), avoiding per-bin sqrt via 10*log10(norm_sq).
        let half = fft_size / 2;
        let scale_db = 20.0 * coherent_gain.log10();
        let mut psd = Vec::with_capacity(fft_size);
        for idx in 0..fft_size {
            let src_idx = if idx < half { idx + half } else { idx - half };
            let p_sq = buf[src_idx].norm_sq().max(1e-14);
            let db = 10.0 * p_sq.log10() - scale_db;
            psd.push(db.clamp(-140.0, 6.0));
        }
        Ok(psd)
    })
}
