pub mod buffer;
pub mod classifier;
pub mod fft;
pub mod modems;
pub mod sigmf;

use thiserror::Error;

#[derive(Debug, Error)]
pub enum DspError {
    #[error("FFT size {0} must be a non-zero power of two")]
    InvalidFftSize(usize),
    #[error("SigMF I/O error: {0}")]
    Io(#[from] std::io::Error),
    #[error("SigMF JSON error: {0}")]
    Json(#[from] serde_json::Error),
    #[error("Invalid SigMF archive: {0}")]
    InvalidArchive(String),
}

pub use buffer::RewindableIqBuffer;
pub use classifier::{classify_iq, ClassificationResult, SignalClass};
pub use fft::{compute_psd_dbfs, fft_radix2, hann_window, Complex32};
pub use modems::{
    AmDemodulator, AmModulator, CwDemodulator, CwModulator, FmDemodulator, FmModulator,
    SsbDemodulator, SsbModulator, SsbSideband,
};
pub use sigmf::{
    list_sigmf_recordings, read_sigmf, write_sigmf, SigMfCapture, SigMfGlobal, SigMfMeta,
    SigMfRecordingInfo,
};
