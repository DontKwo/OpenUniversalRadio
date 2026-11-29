use clap::Parser;
use our_daemon::embedded::resolve_or_extract_data_dir;
use our_daemon::{build_router, DaemonState};
use std::io::Write;
use std::net::SocketAddr;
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
    #[arg(long, default_value_t = false)]
    self_test: bool,
    #[arg(long, default_value_t = false)]
    no_browser: bool,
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

    let addr: SocketAddr = format!("{}:{}", args.host, args.port).parse()?;
    let listener = tokio::net::TcpListener::bind(addr).await?;
    let local_addr = listener.local_addr()?;
    let ui_url = format!("http://{}", local_addr);
    tracing::info!(
        "our-daemon listening on {} (API /api/v1, WS /ws/stream)",
        ui_url
    );

    if should_auto_open_browser(&args) {
        open_browser_url_platform(&ui_url);
    }

    let router = build_router(state);
    axum::serve(listener, router)
        .with_graceful_shutdown(async move {
            let _ = tokio::signal::ctrl_c().await;
            let _ = stop_tx.send(());
        })
        .await?;

    Ok(())
}
