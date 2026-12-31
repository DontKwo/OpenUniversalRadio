use crate::state::DaemonState;
use our_hal::RadioHal;
use std::net::SocketAddr;
use std::time::Duration;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};

pub async fn serve_rtl_tcp(state: DaemonState, addr: SocketAddr) -> anyhow::Result<()> {
    let listener = TcpListener::bind(addr).await?;
    tracing::info!("rtl_tcp simulator server listening on {}", listener.local_addr()?);
    loop {
        let (stream, peer) = listener.accept().await?;
        let client_state = state.clone();
        tokio::spawn(async move {
            if let Err(err) = handle_rtl_tcp_client(client_state, stream).await {
                tracing::debug!("rtl_tcp client {} closed: {}", peer, err);
            }
        });
    }
}

pub async fn spawn_rtl_tcp_server(state: DaemonState, bind_spec: &str) -> anyhow::Result<SocketAddr> {
    let listener = TcpListener::bind(bind_spec).await?;
    let local_addr = listener.local_addr()?;
    tracing::info!("rtl_tcp simulator server listening on {}", local_addr);
    tokio::spawn(async move {
        loop {
            match listener.accept().await {
                Ok((stream, peer)) => {
                    let client_state = state.clone();
                    tokio::spawn(async move {
                        if let Err(err) = handle_rtl_tcp_client(client_state, stream).await {
                            tracing::debug!("rtl_tcp client {} closed: {}", peer, err);
                        }
                    });
                }
                Err(err) => {
                    tracing::warn!("rtl_tcp accept error: {}", err);
                    break;
                }
            }
        }
    });
    Ok(local_addr)
}

pub fn quantize_iq_cu8(samples: &[[f32; 2]]) -> Vec<u8> {
    let mut out = Vec::with_capacity(samples.len() * 2);
    for pair in samples {
        let i_byte = ((pair[0] + 1.0) * 127.5).round().clamp(0.0, 255.0) as u8;
        let q_byte = ((pair[1] + 1.0) * 127.5).round().clamp(0.0, 255.0) as u8;
        out.push(i_byte);
        out.push(q_byte);
    }
    out
}

async fn apply_rtl_tcp_command(state: &DaemonState, cmd: [u8; 5]) {
    let opcode = cmd[0];
    let param = u32::from_be_bytes([cmd[1], cmd[2], cmd[3], cmd[4]]);
    let mut guard = state.inner.write().await;
    match opcode {
        0x01 => {
            let hz = param as f64;
            if hz >= 500.0 {
                guard.config.radio.center_hz = hz;
                guard.sim_hal.engine_mut().tune(hz);
            }
        }
        0x02 => {
            let sr = param as f64;
            if sr >= 8000.0 {
                guard.config.radio.sample_rate_hz = sr;
                guard.sim_hal.engine_mut().set_sample_rate(sr);
            }
        }
        0x04 => {
            let _gain_db = (param as f64) / 10.0;
        }
        _ => {}
    }
}

async fn handle_rtl_tcp_client(state: DaemonState, stream: TcpStream) -> anyhow::Result<()> {
    let (mut reader, mut writer) = stream.into_split();
    let header: [u8; 12] = [
        b'R', b'T', b'L', b'0', // magic
        0, 0, 0, 5,             // R820T tuner type
        0, 0, 0, 29,            // gain step count
    ];
    writer.write_all(&header).await?;

    let cmd_state = state.clone();
    let cmd_task = tokio::spawn(async move {
        let mut buf = [0u8; 5];
        while reader.read_exact(&mut buf).await.is_ok() {
            apply_rtl_tcp_command(&cmd_state, buf).await;
        }
    });

    let mut interval = tokio::time::interval(Duration::from_millis(20));
    loop {
        interval.tick().await;
        let samples = {
            let mut guard = state.inner.write().await;
            guard.sim_hal.read_iq(2048).unwrap_or_else(|_| vec![[0.0, 0.0]; 2048])
        };
        let bytes = quantize_iq_cu8(&samples);
        if writer.write_all(&bytes).await.is_err() {
            break;
        }
    }
    cmd_task.abort();
    Ok(())
}
