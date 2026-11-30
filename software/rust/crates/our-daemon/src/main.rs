use clap::Parser;
use our_daemon::embedded::resolve_or_extract_data_dir;
use our_daemon::state::{build_safety_inputs, ActiveHal};
use our_daemon::{build_router, DaemonState};
use our_hal::{FileHal, NetworkHal, NetworkProtocol, RadioHal};
use std::io::Write;
use std::net::{SocketAddr, ToSocketAddrs};
use std::path::PathBuf;
use std::process::Command;
use std::time::Duration;
use tracing_subscriber::EnvFilter;

#[derive(Debug, Parser)]
#[command(name = "our-daemon", version, about = "Open Universal Radio Core Daemon")]
struct CliArgs {
    #[arg(long, default_value = "127.0.0.1")]
    host: String,
    #[arg(long, default_value_t = 8080)]
    port: u16,
    #[arg(long, default_value = "data")]
    data_dir: PathBuf,
    #[arg(long, default_value = "software/ui/dist")]
    ui_dir: PathBuf,
    #[arg(long, default_value = "data/recordings")]
    recordings_dir: PathBuf,
    #[arg(long)]
    variant: Option<String>,
    #[arg(long, default_value = "sim")]
    hal: String,
    #[arg(long, default_value = "127.0.0.1:1234")]
    rtl_tcp: String,
    #[arg(long)]
    sigmf_file: Option<PathBuf>,
    #[arg(long, default_value_t = false)]
    self_test: bool,
    #[arg(long, default_value_t = false)]
    no_browser: bool,
    #[arg(long)]
    screenshot: Option<PathBuf>,
}

#[cfg(target_os = "windows")]
fn open_browser_url_platform(url: &str) {
    let _ = Command::new("cmd").args(["/C", "start", "", url]).spawn();
}

#[cfg(target_os = "macos")]
fn open_browser_url_platform(url: &str) {
    let _ = Command::new("open").arg(url).spawn();
}

#[cfg(all(unix, not(target_os = "macos")))]
fn open_browser_url_platform(url: &str) {
    let _ = Command::new("xdg-open").arg(url).spawn();
}

fn should_auto_open_browser(args: &CliArgs) -> bool {
    !args.self_test
        && !args.no_browser
        && std::env::var_os("CI").is_none()
        && std::env::var_os("OUR_NO_BROWSER").is_none()
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let args = CliArgs::parse();

    if !args.self_test {
        let filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info"));
        tracing_subscriber::fmt().with_env_filter(filter).init();
    }

    let resolved_data_dir = resolve_or_extract_data_dir(&args.data_dir)?;
    let recordings_dir = if args.recordings_dir == PathBuf::from("data/recordings")
        && resolved_data_dir != args.data_dir
    {
        resolved_data_dir.join("recordings")
    } else {
        args.recordings_dir.clone()
    };

    let state = DaemonState::initialize(
        &resolved_data_dir,
        args.ui_dir.clone(),
        recordings_dir,
        args.variant.clone(),
    )?;

    match args.hal.trim().to_ascii_lowercase().as_str() {
        "sim" | "our_sim" => {}
        "rtl-tcp" | "rtl_tcp" => {
            let mut nhal = NetworkHal::new(args.rtl_tcp.clone(), NetworkProtocol::RtlTcp);
            nhal.connect()?;
            {
                let mut g = state.inner.write().await;
                let _ = nhal.tune(g.config.radio.center_hz);
                g.active_hal = ActiveHal::RtlTcp {
                    hal: nhal,
                    endpoint: args.rtl_tcp.clone(),
                };
            }
        }
        "file" | "sigmf" => {
            let meta_path = args.sigmf_file.clone().ok_or_else(|| {
                anyhow::anyhow!("--hal file requires --sigmf-file <path/to/capture.sigmf-meta>")
            })?;
            let fhal = FileHal::from_sigmf(meta_path.clone(), true)?;
            let stem = meta_path
                .file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or("clip")
                .to_string();
            let mut g = state.inner.write().await;
            g.active_hal = ActiveHal::File { hal: fhal, stem };
        }
        other => anyhow::bail!("Unsupported --hal backend '{}'; use sim, rtl-tcp, or file", other),
    }

    if args.self_test {
        let report = state.run_self_test().await;
        let json = serde_json::to_string_pretty(&report)?;
        let mut out = std::io::stdout().lock();
        writeln!(out, "{}", json)?;
        if !report.ok {
            std::process::exit(1);
        }
        return Ok(());
    }

    let dsp_state = state.clone();
    let (stop_tx, mut stop_rx) = tokio::sync::oneshot::channel::<()>();
    tokio::spawn(async move {
        let mut ticker = tokio::time::interval(Duration::from_millis(66));
        loop {
            tokio::select! {
                _ = ticker.tick() => {
                    dsp_state.step_dsp_tick().await;
                }
                _ = &mut stop_rx => {
                    break;
                }
            }
        }
    });

    let resolve_host = if args.host.contains(':') && !args.host.starts_with('[') {
        format!("[{}]:{}", args.host, args.port)
    } else {
        format!("{}:{}", args.host, args.port)
    };
    let addr: SocketAddr = resolve_host
        .to_socket_addrs()
        .map_err(|e| anyhow::anyhow!("Cannot resolve '{}': {}", resolve_host, e))?
        .next()
        .ok_or_else(|| anyhow::anyhow!("No socket address resolved for '{}'", resolve_host))?;

    let listener = tokio::net::TcpListener::bind(addr).await.map_err(|e| {
        anyhow::anyhow!(
            "Failed to bind {} ({}). Try another port with --port <PORT>, e.g. --port 8090.",
            addr,
            e
        )
    })?;
    let local_addr = listener.local_addr()?;
    let browser_host = if local_addr.ip().is_unspecified() {
        "127.0.0.1".to_string()
    } else if local_addr.is_ipv6() {
        format!("[{}]", local_addr.ip())
    } else {
        local_addr.ip().to_string()
    };
    let ui_url = format!("http://{}:{}", browser_host, local_addr.port());
    tracing::info!(
        "our-daemon listening on {} (API /api/v1, WS /ws/stream)",
        ui_url
    );

    if should_auto_open_browser(&args) && args.screenshot.is_none() {
        open_browser_url_platform(&ui_url);
    }

    let shutdown_state = state.clone();
    if let Some(ref shot_path) = args.screenshot {
        let out_path = shot_path.clone();
        let shot_url = ui_url.clone();
        let shot_res = tokio::spawn(async move {
            tokio::time::sleep(Duration::from_millis(250)).await;
            capture_headless_screenshot(&shot_url, &out_path)
        });
        let router = build_router(state);
        tokio::select! {
            res = axum::serve(listener, router) => { res?; }
            cap = shot_res => {
                cap??;
            }
        }
        let mut g = shutdown_state.inner.write().await;
        let safety_in = build_safety_inputs(&g);
        let _ = g.transmit.unkey(&safety_in);
        g.unkey_active_hal();
        let _ = stop_tx.send(());
        return Ok(());
    }

    let router = build_router(state);
    axum::serve(listener, router)
        .with_graceful_shutdown(async move {
            shutdown_signal().await;
            let mut g = shutdown_state.inner.write().await;
            let safety_in = build_safety_inputs(&g);
            let _ = g.transmit.unkey(&safety_in);
            g.unkey_active_hal();
            let _ = stop_tx.send(());
        })
        .await?;

    Ok(())
}

async fn shutdown_signal() {
    #[cfg(unix)]
    {
        let mut sigterm =
            tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())
                .expect("install SIGTERM handler");
        tokio::select! {
            _ = tokio::signal::ctrl_c() => {}
            _ = sigterm.recv() => {}
        }
    }
    #[cfg(not(unix))]
    {
        let _ = tokio::signal::ctrl_c().await;
    }
}

fn capture_headless_screenshot(url: &str, out_path: &std::path::Path) -> anyhow::Result<()> {
    if let Some(parent) = out_path.parent() {
        if !parent.as_os_str().is_empty() {
            std::fs::create_dir_all(parent)?;
        }
    }
    let mut candidates: Vec<std::ffi::OsString> = vec![
        "google-chrome".into(),
        "chromium".into(),
        "chromium-browser".into(),
        "msedge".into(),
    ];
    for env_key in ["PROGRAMFILES(X86)", "PROGRAMFILES"] {
        if let Some(root) = std::env::var_os(env_key) {
            candidates.push(PathBuf::from(&root).join("Microsoft").join("Edge").join("Application").join("msedge.exe").into_os_string());
            candidates.push(PathBuf::from(&root).join("Google").join("Chrome").join("Application").join("chrome.exe").into_os_string());
        }
    }
    for bin in &candidates {
        if let Ok(status) = Command::new(bin)
            .args([
                "--headless=new",
                "--disable-gpu",
                "--no-sandbox",
                "--window-size=1280,800",
                &format!("--screenshot={}", out_path.display()),
                url,
            ])
            .status()
        {
            if status.success() && out_path.is_file() {
                return Ok(());
            }
        }
    }
    anyhow::bail!(
        "No headless Chromium/Edge binary found on PATH to render screenshot at {}",
        out_path.display()
    )
}
