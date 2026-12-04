//! Live VCV Rack 2 bridge client (`VCVBridge` plugin on `127.0.0.1:11265`).
//!
//! Zero-dependency HTTP/1.1 JSON client over loopback `TcpStream`, matching
//! `#![forbid(unsafe_code)]` across `synthcraft-core`.

#[cfg(not(target_arch = "wasm32"))]
use crate::SynthError;
#[cfg(not(target_arch = "wasm32"))]
use serde_json::{json, Value};
#[cfg(not(target_arch = "wasm32"))]
use std::io::{Read, Write};
#[cfg(not(target_arch = "wasm32"))]
use std::net::{Ipv4Addr, SocketAddrV4, TcpStream};
#[cfg(not(target_arch = "wasm32"))]
use std::time::Duration;

/// Default localhost port for the `VCVBridge` VCV Rack 2 plugin (registered in WEBAPP_PORTS.md).
pub const VCV_BRIDGE_DEFAULT_PORT: u16 = 11265;

/// Resolve the active VCVBridge port from `VCV_BRIDGE_PORT` or the fleet default (`11265`).
pub fn vcv_bridge_port() -> u16 {
    std::env::var("VCV_BRIDGE_PORT")
        .ok()
        .and_then(|s| s.trim().parse::<u16>().ok())
        .filter(|&p| p > 0)
        .unwrap_or(VCV_BRIDGE_DEFAULT_PORT)
}

#[cfg(not(target_arch = "wasm32"))]
fn http_json(method: &str, path: &str, body: Option<&Value>) -> Result<Value, SynthError> {
    let port = vcv_bridge_port();
    let addr = SocketAddrV4::new(Ipv4Addr::LOCALHOST, port);
    let mut stream = TcpStream::connect_timeout(&addr.into(), Duration::from_secs(2))
        .map_err(|e| {
            SynthError::Validation(format!(
                "VCVBridge unreachable on 127.0.0.1:{port} ({e}). Ensure VCV Rack 2 is running with the VCVBridge module loaded."
            ))
        })?;
    let _ = stream.set_read_timeout(Some(Duration::from_secs(4)));
    let _ = stream.set_write_timeout(Some(Duration::from_secs(2)));

    let payload = body.map(|v| v.to_string()).unwrap_or_default();
    let req = if body.is_some() {
        format!(
            "{method} {path} HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{payload}",
            payload.len()
        )
    } else {
        format!("{method} {path} HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nConnection: close\r\n\r\n")
    };

    stream
        .write_all(req.as_bytes())
        .map_err(|e| SynthError::Validation(format!("VCVBridge write error: {e}")))?;

    let mut buf = Vec::new();
    stream
        .read_to_end(&mut buf)
        .map_err(|e| SynthError::Validation(format!("VCVBridge read error: {e}")))?;

    let raw = String::from_utf8_lossy(&buf);
    let json_body = raw
        .split_once("\r\n\r\n")
        .map(|(_, b)| b)
        .or_else(|| raw.split_once("\n\n").map(|(_, b)| b))
        .unwrap_or(&raw);

    serde_json::from_str::<Value>(json_body.trim())
        .map_err(|e| SynthError::Validation(format!("VCVBridge invalid JSON response: {e}")))
}

#[cfg(not(target_arch = "wasm32"))]
pub fn vcv_bridge_health() -> Result<Value, SynthError> {
    http_json("GET", "/health", None)
}

#[cfg(not(target_arch = "wasm32"))]
pub fn vcv_bridge_state() -> Result<Value, SynthError> {
    http_json("GET", "/state", None)
}

#[cfg(not(target_arch = "wasm32"))]
pub fn vcv_bridge_add_module(
    plugin: &str,
    model: &str,
    x: f64,
    y: f64,
) -> Result<Value, SynthError> {
    if plugin.trim().is_empty() || model.trim().is_empty() {
        return Err(SynthError::Validation(
            "plugin and model are required".into(),
        ));
    }
    http_json(
        "POST",
        "/module/add",
        Some(&json!({ "plugin": plugin, "model": model, "x": x, "y": y })),
    )
}

#[cfg(not(target_arch = "wasm32"))]
pub fn vcv_bridge_remove_module(module_id: i64) -> Result<Value, SynthError> {
    http_json(
        "POST",
        "/module/remove",
        Some(&json!({ "module_id": module_id })),
    )
}

#[cfg(not(target_arch = "wasm32"))]
pub fn vcv_bridge_add_cable(
    output_module_id: i64,
    output_id: i64,
    input_module_id: i64,
    input_id: i64,
) -> Result<Value, SynthError> {
    http_json(
        "POST",
        "/cable/add",
        Some(&json!({
            "output_module_id": output_module_id,
            "output_id": output_id,
            "input_module_id": input_module_id,
            "input_id": input_id
        })),
    )
}

#[cfg(not(target_arch = "wasm32"))]
pub fn vcv_bridge_remove_cable(cable_id: i64) -> Result<Value, SynthError> {
    http_json(
        "POST",
        "/cable/remove",
        Some(&json!({ "cable_id": cable_id })),
    )
}

#[cfg(not(target_arch = "wasm32"))]
pub fn vcv_bridge_set_param(
    module_id: i64,
    param_id: i64,
    value: f64,
) -> Result<Value, SynthError> {
    http_json(
        "POST",
        "/param/set",
        Some(&json!({ "module_id": module_id, "param_id": param_id, "value": value })),
    )
}

#[cfg(not(target_arch = "wasm32"))]
pub fn vcv_bridge_load_patch(path: &str) -> Result<Value, SynthError> {
    if path.trim().is_empty() {
        return Err(SynthError::Validation("path is required".into()));
    }
    http_json("POST", "/patch/load", Some(&json!({ "path": path })))
}

#[cfg(not(target_arch = "wasm32"))]
pub fn vcv_bridge_save_patch(path: &str) -> Result<Value, SynthError> {
    http_json("POST", "/patch/save", Some(&json!({ "path": path })))
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::*;

    #[test]
    fn default_port_is_11265() {
        assert_eq!(VCV_BRIDGE_DEFAULT_PORT, 11265);
        assert!(vcv_bridge_port() > 0);
    }

    #[test]
    fn empty_plugin_rejected_before_connect() {
        let res = vcv_bridge_add_module("", "VCO", 0.0, 0.0);
        assert!(
            res.as_ref()
                .err()
                .is_some_and(|e| e.to_string().contains("plugin and model are required")),
            "unexpected result: {res:?}"
        );
    }

    #[test]
    fn empty_patch_path_rejected_before_connect() {
        let res = vcv_bridge_load_patch("   ");
        assert!(
            res.as_ref()
                .err()
                .is_some_and(|e| e.to_string().contains("path is required")),
            "unexpected result: {res:?}"
        );
    }
}
