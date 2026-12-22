#[cfg(target_os = "windows")]
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

pub mod decoders;
pub mod embedded;
pub mod routes;
pub mod routes_ops;
pub mod rtl_tcp_server;
pub mod state;
pub mod ws;

pub use routes::build_router;
pub use state::{DaemonState, SelfTestReport, StreamFrame};

pub async fn shutdown_signal() {
    #[cfg(unix)]
    {
        match tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate()) {
            Ok(mut sigterm) => {
                tokio::select! {
                    _ = tokio::signal::ctrl_c() => {}
                    _ = sigterm.recv() => {}
                }
            }
            Err(_) => {
                let _ = tokio::signal::ctrl_c().await;
            }
        }
    }
    #[cfg(not(unix))]
    {
        let _ = tokio::signal::ctrl_c().await;
    }
}

pub fn capture_headless_screenshot(url: &str, out_path: &Path) -> anyhow::Result<()> {
    let abs_out = if out_path.is_absolute() {
        out_path.to_path_buf()
    } else {
        std::env::current_dir()?.join(out_path)
    };
    if let Some(parent) = abs_out.parent() {
        if !parent.as_os_str().is_empty() {
            std::fs::create_dir_all(parent)?;
        }
    }
    let mut candidates: Vec<PathBuf> = Vec::new();
    #[cfg(target_os = "windows")]
    {
        for env_key in ["PROGRAMFILES(X86)", "PROGRAMFILES", "LOCALAPPDATA"] {
            if let Some(root) = std::env::var_os(env_key) {
                let r = PathBuf::from(&root);
                let edge = r.join("Microsoft").join("Edge").join("Application").join("msedge.exe");
                if edge.is_file() && !candidates.contains(&edge) {
                    candidates.push(edge);
                }
                let chrome = r.join("Google").join("Chrome").join("Application").join("chrome.exe");
                if chrome.is_file() && !candidates.contains(&chrome) {
                    candidates.push(chrome);
                }
            }
        }
    }
    #[cfg(not(target_os = "windows"))]
    {
        for name in ["google-chrome", "chromium", "chromium-browser", "msedge"] {
            if let Ok(which_out) = Command::new("which").arg(name).output() {
                if which_out.status.success() {
                    let bin_path = PathBuf::from(String::from_utf8_lossy(&which_out.stdout).trim());
                    if bin_path.is_file() && !candidates.contains(&bin_path) {
                        candidates.push(bin_path);
                    }
                }
            }
        }
    }

    for (idx, bin) in candidates.iter().enumerate() {
        let nanos = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(0);
        let temp_profile = std::env::temp_dir().join(format!("our_headless_{}_{}_{}", std::process::id(), idx, nanos));
        let _ = std::fs::create_dir_all(&temp_profile);
        let mut cmd = Command::new(bin);
        cmd.args([
            "--headless=new",
            "--disable-gpu",
            "--no-sandbox",
            "--no-first-run",
            "--no-default-browser-check",
            "--bwsi",
            "--no-service-autorun",
            "--disable-sync",
            "--disable-background-networking",
            "--disable-default-apps",
            "--disable-extensions",
            "--hide-scrollbars",
            &format!("--user-data-dir={}", temp_profile.display()),
            "--window-size=1280,800",
            &format!("--screenshot={}", abs_out.display()),
            url,
        ])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
        #[cfg(target_os = "windows")]
        cmd.creation_flags(0x08000000);

        if let Ok(mut child) = cmd.spawn() {
            let start = Instant::now();
            while start.elapsed() < Duration::from_secs(12) {
                if std::fs::metadata(&abs_out).is_ok_and(|meta| meta.len() > 0) {
                    let _ = child.kill();
                    let _ = child.wait();
                    let _ = std::fs::remove_dir_all(&temp_profile);
                    return Ok(());
                }
                std::thread::sleep(Duration::from_millis(150));
            }
            let _ = child.kill();
            let _ = child.wait();
        }
        let _ = std::fs::remove_dir_all(&temp_profile);
    }
    anyhow::bail!("No headless Chromium/Edge binary found to render screenshot at {}", abs_out.display())
}
