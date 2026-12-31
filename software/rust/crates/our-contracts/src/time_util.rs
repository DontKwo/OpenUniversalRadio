#[cfg(not(target_arch = "wasm32"))]
use std::time::{SystemTime, UNIX_EPOCH};

#[cfg(target_arch = "wasm32")]
use std::sync::atomic::{AtomicU64, Ordering};

#[cfg(target_arch = "wasm32")]
static WASM_CLOCK_MS: AtomicU64 = AtomicU64::new(1_767_225_600_000);

#[cfg(target_arch = "wasm32")]
pub fn set_wasm_clock_ms(ms: u64) {
    WASM_CLOCK_MS.store(ms, Ordering::Relaxed);
}

#[cfg(not(target_arch = "wasm32"))]
pub fn set_wasm_clock_ms(_ms: u64) {}

pub fn unix_now_ms() -> u64 {
    #[cfg(target_arch = "wasm32")]
    {
        WASM_CLOCK_MS.fetch_add(16, Ordering::Relaxed)
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let dur = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default();
        dur.as_millis() as u64
    }
}

pub fn utc_now_iso() -> String {
    let secs = unix_now_ms() / 1_000;
    format_utc_iso(secs)
}

pub fn format_utc_iso(unix_secs: u64) -> String {
    // long-comment-ok: Howard Hinnant civil-from-days algorithm maps Unix epoch seconds to UTC ISO-8601 without timezone deps.
    let days = (unix_secs / 86_400) as i64;
    let rem = unix_secs % 86_400;
    let hour = rem / 3_600;
    let min = (rem % 3_600) / 60;
    let sec = rem % 60;
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = y + if m <= 2 { 1 } else { 0 };
    format!(
        "{:04}-{:02}-{:02}T{:02}:{:02}:{:02}Z",
        year, m, d, hour, min, sec
    )
}
