use std::collections::VecDeque;

#[derive(Debug, Clone)]
pub struct RewindableIqBuffer {
    capacity: usize,
    sample_rate_hz: f64,
    center_hz: f64,
    samples: VecDeque<[f32; 2]>,
    decimated_power_db: VecDeque<f32>,
    decimate_stride: usize,
    decimate_acc: f32,
    decimate_count: usize,
}

impl RewindableIqBuffer {
    pub fn new(capacity_samples: usize, sample_rate_hz: f64, center_hz: f64) -> Self {
        let cap = capacity_samples.max(1024);
        Self {
            capacity: cap,
            sample_rate_hz,
            center_hz,
            samples: VecDeque::with_capacity(cap),
            decimated_power_db: VecDeque::with_capacity(4096),
            decimate_stride: 1024,
            decimate_acc: 0.0,
            decimate_count: 0,
        }
    }

    pub fn reconfigure(&mut self, sample_rate_hz: f64, center_hz: f64) {
        if (self.sample_rate_hz - sample_rate_hz).abs() > 1.0
            || (self.center_hz - center_hz).abs() > 1.0
        {
            self.samples.clear();
            self.sample_rate_hz = sample_rate_hz;
            self.center_hz = center_hz;
        }
    }

    pub fn sample_rate_hz(&self) -> f64 {
        self.sample_rate_hz
    }

    pub fn center_hz(&self) -> f64 {
        self.center_hz
    }

    pub fn len(&self) -> usize {
        self.samples.len()
    }

    pub fn is_empty(&self) -> bool {
        self.samples.is_empty()
    }

    pub fn push_samples(&mut self, incoming: &[[f32; 2]]) {
        for &s in incoming {
            if self.samples.len() == self.capacity {
                self.samples.pop_front();
            }
            self.samples.push_back(s);

            self.decimate_acc += s[0] * s[0] + s[1] * s[1];
            self.decimate_count += 1;
            if self.decimate_count >= self.decimate_stride {
                let avg = (self.decimate_acc / (self.decimate_count as f32)).max(1e-12);
                let db = 10.0 * avg.log10();
                if self.decimated_power_db.len() >= 4096 {
                    self.decimated_power_db.pop_front();
                }
                self.decimated_power_db.push_back(db);
                self.decimate_acc = 0.0;
                self.decimate_count = 0;
            }
        }
    }

    pub fn snapshot_last_seconds(&self, seconds: f64) -> Vec<[f32; 2]> {
        let want = ((seconds.max(0.0) * self.sample_rate_hz).round() as usize).min(self.samples.len());
        let skip = self.samples.len().saturating_sub(want);
        self.samples.iter().skip(skip).copied().collect()
    }

    pub fn decimated_history_db(&self) -> Vec<f32> {
        self.decimated_power_db.iter().copied().collect()
    }
}
