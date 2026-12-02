use crate::state::DaemonState;
use axum::body::Body;
use axum::extract::{Request, State};
use axum::http::{header, HeaderValue, StatusCode};
use axum::response::{IntoResponse, Response};
use base64::engine::general_purpose::STANDARD as BASE64;
use base64::Engine;
use hyper_util::rt::TokioIo;
use sha1::{Digest, Sha1};
use tokio::io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt};
use tokio::sync::broadcast::error::RecvError;

const WS_GUID: &str = "258EAFA5-E914-47DA-95CA-C5AB0DC85B11";

pub async fn ws_stream_handler(
    State(state): State<DaemonState>,
    mut req: Request<Body>,
) -> Response {
    let host_hdr = req
        .headers()
        .get(header::HOST)
        .and_then(|v| v.to_str().ok())
        .map(|s| s.to_string());
    if let Some(origin) = req.headers().get(header::ORIGIN).and_then(|v| v.to_str().ok()) {
        if !crate::routes::is_allowed_ws_origin(origin, host_hdr.as_deref()) {
            return (StatusCode::FORBIDDEN, "Forbidden WebSocket origin").into_response();
        }
    }
    let key = match req
        .headers()
        .get("sec-websocket-key")
        .and_then(|v| v.to_str().ok())
    {
        Some(k) => k.trim().to_string(),
        None => {
            return (StatusCode::BAD_REQUEST, "Missing Sec-WebSocket-Key").into_response();
        }
    };

    let mut hasher = Sha1::new();
    hasher.update(key.as_bytes());
    hasher.update(WS_GUID.as_bytes());
    let accept = BASE64.encode(hasher.finalize());

    let on_upgrade = hyper::upgrade::on(&mut req);
    tokio::spawn(async move {
        if let Ok(upgraded) = on_upgrade.await {
            let io = TokioIo::new(upgraded);
            run_ws_session(io, state).await;
        }
    });

    let mut resp = Response::new(Body::empty());
    *resp.status_mut() = StatusCode::SWITCHING_PROTOCOLS;
    let headers = resp.headers_mut();
    headers.insert(header::CONNECTION, HeaderValue::from_static("Upgrade"));
    headers.insert(header::UPGRADE, HeaderValue::from_static("websocket"));
    if let Ok(val) = HeaderValue::from_str(&accept) {
        headers.insert("sec-websocket-accept", val);
    }
    resp
}

async fn run_ws_session<S>(mut stream: S, state: DaemonState)
where
    S: AsyncRead + AsyncWrite + Unpin,
{
    let initial = { state.inner.read().await.latest_frame.clone() };
    if let Ok(json) = serde_json::to_string(&initial) {
        if write_ws_frame(&mut stream, 0x1, json.as_bytes()).await.is_err() {
            return;
        }
    }

    let mut rx = state.stream_tx.subscribe();
    let mut header_buf = [0u8; 2];

    loop {
        tokio::select! {
            msg = rx.recv() => {
                match msg {
                    Ok(frame) => {
                        if let Ok(json) = serde_json::to_string(&frame) {
                            if write_ws_frame(&mut stream, 0x1, json.as_bytes()).await.is_err() {
                                break;
                            }
                        }
                    }
                    Err(RecvError::Lagged(_)) => continue,
                    Err(RecvError::Closed) => break,
                }
            }
            read_res = stream.read_exact(&mut header_buf) => {
                match read_res {
                    Ok(_) => {
                        let opcode = header_buf[0] & 0x0F;
                        let masked = (header_buf[1] & 0x80) != 0;
                        let mut len = (header_buf[1] & 0x7F) as usize;
                        if len == 126 {
                            let mut ext = [0u8; 2];
                            if stream.read_exact(&mut ext).await.is_err() {
                                break;
                            }
                            len = u16::from_be_bytes(ext) as usize;
                        } else if len == 127 {
                            let mut ext = [0u8; 8];
                            if stream.read_exact(&mut ext).await.is_err() {
                                break;
                            }
                            let raw_len = u64::from_be_bytes(ext);
                            if raw_len > 1_048_576 {
                                break;
                            }
                            len = raw_len as usize;
                        }
                        if len > 1_048_576 {
                            break;
                        }
                        let mut mask = [0u8; 4];
                        if masked && stream.read_exact(&mut mask).await.is_err() {
                            break;
                        }
                        let mut payload = vec![0u8; len];
                        if len > 0 && stream.read_exact(&mut payload).await.is_err() {
                            break;
                        }
                        if masked {
                            for (i, b) in payload.iter_mut().enumerate() {
                                *b ^= mask[i % 4];
                            }
                        }
                        match opcode {
                            0x8 => {
                                let _ = write_ws_frame(&mut stream, 0x8, &[]).await;
                                break;
                            }
                            0x9 => {
                                if write_ws_frame(&mut stream, 0xA, &payload).await.is_err() {
                                    break;
                                }
                            }
                            _ => {}
                        }
                    }
                    Err(_) => break,
                }
            }
        }
    }
}

pub async fn write_ws_frame<S>(stream: &mut S, opcode: u8, payload: &[u8]) -> std::io::Result<()>
where
    S: AsyncWrite + Unpin,
{
    let mut header = Vec::with_capacity(10);
    header.push(0x80 | (opcode & 0x0F));
    let len = payload.len();
    if len < 126 {
        header.push(len as u8);
    } else if len <= 65_535 {
        header.push(126);
        header.extend_from_slice(&(len as u16).to_be_bytes());
    } else {
        header.push(127);
        header.extend_from_slice(&(len as u64).to_be_bytes());
    }
    stream.write_all(&header).await?;
    if !payload.is_empty() {
        stream.write_all(payload).await?;
    }
    stream.flush().await
}
