#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use adt_tauri_host::{acquire_single_instance, attach_parent_console_if_needed, HostCliOptions};
use clap::Parser;
use our_daemon::embedded::resolve_or_extract_data_dir;
use our_daemon::state::{build_safety_inputs, ActiveHal};
use our_daemon::{build_router, DaemonState};
use our_hal::{FileHal, NetworkHal, NetworkProtocol, RadioHal};
use std::io::Write;
use std::net::{SocketAddr, ToSocketAddrs};
use std::path::PathBuf;
use std::time::Duration;
use tauri::Manager;
use tracing_subscriber::EnvFilter;

#[derive(Debug, Parser)]
#[command(
    name = "open-universal-radio",
    version = env!("CARGO_PKG_VERSION"),
    about = "Open Universal Radio Native Desktop & SDR Daemon"
)]
struct DesktopArgs {
    #[arg(long, default_value_t = false)]
    daemon: bool,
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
    #[arg(long)]
    serve_rtl_tcp: Option<String>,
    #[arg(long)]
    decoder_udp: Option<String>,
    #[arg(long)]
    screenshot: Option<PathBuf>,
}

async fn init_daemon_state(args: &DesktopArgs) -> Result<DaemonState, String> {
    let resolved_data_dir =
        resolve_or_extract_data_dir(&args.data_dir).map_err(|e| e.to_string())?;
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
    )
    .map_err(|e| e.to_string())?;

    if let Some(ref rtl_bind) = args.serve_rtl_tcp {
        our_daemon::rtl_tcp_server::spawn_rtl_tcp_server(state.clone(), rtl_bind)
            .await
            .map_err(|e| e.to_string())?;
    }
    if let Some(ref udp_bind) = args.decoder_udp {
        our_daemon::decoders::spawn_udp_decoder_listener(state.clone(), udp_bind)
            .await
            .map_err(|e| e.to_string())?;
    }

    match args.hal.trim().to_ascii_lowercase().as_str() {
        "sim" | "our_sim" => {}
        "rtl-tcp" | "rtl_tcp" => {
            let mut nhal = NetworkHal::new(args.rtl_tcp.clone(), NetworkProtocol::RtlTcp);
            nhal.connect().map_err(|e| e.to_string())?;
            let mut guard = state.inner.write().await;
            let _ = nhal.tune(guard.config.radio.center_hz);
            guard.active_hal = ActiveHal::RtlTcp {
                hal: nhal,
                endpoint: args.rtl_tcp.clone(),
            };
        }
        "file" | "sigmf" => {
            let meta_path = args.sigmf_file.clone().ok_or_else(|| {
                "--hal file requires --sigmf-file <path/to/capture.sigmf-meta>".to_string()
            })?;
            let fhal = FileHal::from_sigmf(meta_path.clone(), true).map_err(|e| e.to_string())?;
            let stem = meta_path
                .file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or("clip")
                .to_string();
            let mut guard = state.inner.write().await;
            guard.active_hal = ActiveHal::File { hal: fhal, stem };
        }
        other => {
            return Err(format!(
                "Unsupported --hal backend '{}'; use sim, rtl-tcp, or file",
                other
            ));
        }
    }
    Ok(state)
}

fn spawn_dsp_loop(state: DaemonState) -> tokio::sync::oneshot::Sender<()> {
    let (stop_tx, mut stop_rx) = tokio::sync::oneshot::channel::<()>();
    tokio::spawn(async move {
        let mut ticker = tokio::time::interval(Duration::from_millis(66));
        loop {
            tokio::select! {
                _ = ticker.tick() => {
                    state.step_dsp_tick().await;
                }
                _ = &mut stop_rx => {
                    break;
                }
            }
        }
    });
    stop_tx
}

async fn bind_server_listener(host: &str, port: u16) -> Result<tokio::net::TcpListener, String> {
    let resolve_host = if host.contains(':') && !host.starts_with('[') {
        format!("[{}]:{}", host, port)
    } else {
        format!("{}:{}", host, port)
    };
    let addr: SocketAddr = resolve_host
        .to_socket_addrs()
        .map_err(|e| format!("Cannot resolve '{}': {}", resolve_host, e))?
        .next()
        .ok_or_else(|| format!("No socket address resolved for '{}'", resolve_host))?;
    tokio::net::TcpListener::bind(addr)
        .await
        .map_err(|e| format!("Failed to bind {} ({})", addr, e))
}

fn run_cli_mode(args: DesktopArgs) -> i32 {
    let Ok(rt) = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
    else {
        eprintln!("Failed to initialize Tokio runtime");
        return 1;
    };
    rt.block_on(async move {
        let state = match init_daemon_state(&args).await {
            Ok(s) => s,
            Err(err) => {
                eprintln!("Initialization error: {err}");
                return 1;
            }
        };
        if args.self_test {
            let report = state.run_self_test().await;
            match serde_json::to_string_pretty(&report) {
                Ok(json) => {
                    let mut out = std::io::stdout().lock();
                    let _ = writeln!(out, "{json}");
                    let _ = out.flush();
                }
                Err(err) => {
                    eprintln!("Serialization error: {err}");
                    return 1;
                }
            }
            return if report.ok { 0 } else { 1 };
        }

        let stop_tx = spawn_dsp_loop(state.clone());
        let port = if args.screenshot.is_some() && args.port == 8080 {
            0
        } else {
            args.port
        };
        let listener = match bind_server_listener(&args.host, port).await {
            Ok(l) => l,
            Err(err) => {
                eprintln!("{err}");
                return 1;
            }
        };
        let local_addr = match listener.local_addr() {
            Ok(a) => a,
            Err(err) => {
                eprintln!("Socket address lookup failed: {err}");
                return 1;
            }
        };
        let ui_url = format!("http://127.0.0.1:{}/", local_addr.port());
        let router = build_router(state.clone());

        if let Some(shot_path) = args.screenshot {
            let shot_url = ui_url.clone();
            let shot_res = tokio::spawn(async move {
                tokio::time::sleep(Duration::from_millis(800)).await;
                tokio::task::spawn_blocking(move || {
                    our_daemon::capture_headless_screenshot(&shot_url, &shot_path)
                        .map_err(|e| e.to_string())
                })
                .await
                .map_err(|e| e.to_string())?
            });
            tokio::select! {
                _ = axum::serve(listener, router) => {}
                res = shot_res => {
                    if let Ok(Err(err)) = res {
                        eprintln!("{err}");
                        let _ = stop_tx.send(());
                        return 1;
                    }
                }
            }
            let _ = stop_tx.send(());
            return 0;
        }

        tracing::info!("our-daemon listening on {} (API /api/v1, WS /ws/stream)", ui_url);
        let shutdown_state = state.clone();
        let _ = axum::serve(listener, router)
            .with_graceful_shutdown(async move {
                our_daemon::shutdown_signal().await;
                let mut guard = shutdown_state.inner.write().await;
                let sin = build_safety_inputs(&guard);
                let _ = guard.transmit.unkey(&sin);
                guard.unkey_active_hal();
                let _ = stop_tx.send(());
            })
            .await;
        0
    })
}

fn main() {
    let args = DesktopArgs::parse();
    if args.self_test || args.daemon || args.screenshot.is_some() {
        attach_parent_console_if_needed(&HostCliOptions {
            self_test: args.self_test,
            headless: args.daemon,
            screenshot: args.screenshot.clone(),
            ..Default::default()
        });
        if !args.self_test {
            let filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info"));
            let _ = tracing_subscriber::fmt().with_env_filter(filter).try_init();
        }
        std::process::exit(run_cli_mode(args));
    }

    let _guard = match acquire_single_instance("open-universal-radio") {
        Ok(guard) => guard,
        Err(_) => return,
    };

    let (ready_tx, ready_rx) = std::sync::mpsc::channel::<Result<u16, String>>();
    let (quit_tx, quit_rx) = tokio::sync::oneshot::channel::<()>();

    std::thread::spawn(move || {
        let Ok(rt) = tokio::runtime::Builder::new_multi_thread()
            .enable_all()
            .build()
        else {
            let _ = ready_tx.send(Err("Failed to build Tokio runtime".to_string()));
            return;
        };
        rt.block_on(async move {
            let state = match init_daemon_state(&args).await {
                Ok(s) => s,
                Err(err) => {
                    let _ = ready_tx.send(Err(err));
                    return;
                }
            };
            let listener = match bind_server_listener("127.0.0.1", 0).await {
                Ok(l) => l,
                Err(err) => {
                    let _ = ready_tx.send(Err(err));
                    return;
                }
            };
            let Ok(local_addr) = listener.local_addr() else {
                let _ = ready_tx.send(Err("Unable to read bound address".to_string()));
                return;
            };
            let stop_tx = spawn_dsp_loop(state.clone());
            let _ = ready_tx.send(Ok(local_addr.port()));
            let router = build_router(state.clone());
            let _ = axum::serve(listener, router)
                .with_graceful_shutdown(async move {
                    let _ = quit_rx.await;
                    let mut guard = state.inner.write().await;
                    let sin = build_safety_inputs(&guard);
                    let _ = guard.transmit.unkey(&sin);
                    guard.unkey_active_hal();
                    let _ = stop_tx.send(());
                })
                .await;
        });
    });

    let Ok(Ok(bound_port)) = ready_rx.recv() else {
        return;
    };
    let Ok(app_url) = format!("http://127.0.0.1:{bound_port}/").parse::<tauri::Url>() else {
        return;
    };

    let tauri_res = tauri::Builder::default()
        .setup(move |app| {
            tauri::WebviewWindowBuilder::new(app, "main", tauri::WebviewUrl::External(app_url))
                .title("Open Universal Radio")
                .inner_size(1440.0, 900.0)
                .min_inner_size(360.0, 540.0)
                .resizable(true)
                .build()?;
            Ok(())
        })
        .on_window_event(|window, event| {
            if matches!(event, tauri::WindowEvent::Destroyed) {
                let _ = window.app_handle().exit(0);
            }
        })
        .build(tauri::generate_context!());

    if let Ok(app) = tauri_res {
        app.run(|_app_handle, _event| {});
    }
    let _ = quit_tx.send(());
}
