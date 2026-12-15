//! Optional companion-process bridge for Linux/Proton.
//!
//! The game still loads the Windows ASI under Proton. A host-side helper owns Spotify's
//! MPRIS and PipeWire integration; this module polls its loopback HTTP endpoint.
use serde_json::Value;
use std::io::{Read, Write};
use std::net::{SocketAddr, TcpStream};
use std::time::Duration;

pub struct State {
    pub playing: bool,
    pub was_playing: bool,
    pub title: String,
    pub artist: String,
    pub art_key: String,
    pub art_bytes: Option<Vec<u8>>,
}

pub fn enabled() -> bool {
    std::env::var("VI_RADIO_LINUX_BRIDGE")
        .map(|v| v == "1")
        .unwrap_or(cfg!(feature = "linux-bridge-default"))
}

/// Ask the host helper to synchronize playback/routing with the game's station and return MPRIS metadata.
pub fn poll(want: bool, route: bool, skip: Option<&str>, pause_initial: bool, keep_playing: bool,
            art_enabled: bool, seen_art: &str) -> Result<State, String> {
    let skip = skip.unwrap_or("");
    let path = format!("/state?want={}&route={}&skip={}&pause_initial={}&keep_playing={}&art={}&seen_art={}",
        if want { 1 } else { 0 }, if route { 1 } else { 0 }, skip,
        if pause_initial { 1 } else { 0 }, if keep_playing { 1 } else { 0 },
        if art_enabled { 1 } else { 0 }, seen_art);
    let addr: SocketAddr = "127.0.0.1:47632".parse().unwrap();
    let mut stream = TcpStream::connect_timeout(&addr, Duration::from_millis(300))
        .map_err(|e| format!("Linux helper unavailable at 127.0.0.1:47632: {e}"))?;
    stream.set_read_timeout(Some(Duration::from_secs(3))).ok();
    stream.set_write_timeout(Some(Duration::from_millis(300))).ok();
    write!(stream, "GET {path} HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n")
        .map_err(|e| e.to_string())?;
    let mut response = Vec::new();
    stream.read_to_end(&mut response).map_err(|e| e.to_string())?;
    let body_at = response.windows(4).position(|w| w == b"\r\n\r\n")
        .ok_or_else(|| "invalid helper response".to_string())? + 4;
    let head = String::from_utf8_lossy(&response[..body_at]);
    if !head.lines().next().unwrap_or("").contains(" 200 ") {
        return Err(format!("helper returned {}", head.lines().next().unwrap_or("no status")));
    }
    let value: Value = serde_json::from_slice(&response[body_at..]).map_err(|e| format!("helper JSON: {e}"))?;
    let art_key = value.get("art_key").and_then(Value::as_str).unwrap_or("").to_string();
    let art_bytes = value.get("art_b64").and_then(Value::as_str).filter(|s| !s.is_empty())
        .map(decode_base64).transpose()?;
    Ok(State {
        playing: value.get("playing").and_then(Value::as_bool).unwrap_or(false),
        was_playing: value.get("was_playing").and_then(Value::as_bool).unwrap_or(false),
        title: value.get("title").and_then(Value::as_str).unwrap_or("").to_string(),
        artist: value.get("artist").and_then(Value::as_str).unwrap_or("").to_string(),
        art_key,
        art_bytes,
    })
}

fn decode_base64(s: &str) -> Result<Vec<u8>, String> {
    let mut out = Vec::with_capacity(s.len() * 3 / 4);
    let mut acc = 0u32;
    let mut bits = 0u32;
    for b in s.bytes() {
        let v = match b {
            b'A'..=b'Z' => b - b'A', b'a'..=b'z' => b - b'a' + 26,
            b'0'..=b'9' => b - b'0' + 52, b'+' => 62, b'/' => 63,
            b'=' => break, b'\r' | b'\n' | b' ' | b'\t' => continue,
            _ => return Err("invalid base64 in Linux helper response".into()),
        } as u32;
        acc = (acc << 6) | v;
        bits += 6;
        if bits >= 8 { bits -= 8; out.push((acc >> bits) as u8); }
    }
    Ok(out)
}
