//! Framing NDJSON + tipe JSON-RPC 2.0 (PRD Appendix A).

use crate::error::KupuError;
use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Id {
    Number(i64),
    String(String),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Request {
    #[serde(default = "jsonrpc_v2")]
    pub jsonrpc: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub id: Option<Id>,
    pub method: String,
    #[serde(default)]
    pub params: Value,
}

impl Request {
    pub fn is_notification(&self) -> bool {
        self.id.is_none()
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Response {
    #[serde(default = "jsonrpc_v2")]
    pub jsonrpc: String,
    pub id: Option<Id>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub result: Option<Value>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error: Option<RpcError>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Notification {
    #[serde(default = "jsonrpc_v2")]
    pub jsonrpc: String,
    pub method: String,
    #[serde(default)]
    pub params: Value,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RpcError {
    pub code: i32,
    pub message: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub data: Option<Value>,
}

impl From<KupuError> for RpcError {
    fn from(err: KupuError) -> Self {
        Self {
            code: err.rpc_code(),
            message: err.to_string(),
            data: None,
        }
    }
}

fn jsonrpc_v2() -> String {
    "2.0".to_string()
}

/// Satu frame NDJSON tidak boleh melebihi `MAX_FRAME_BYTES` (termasuk newline).
pub fn frame_len(line: &[u8]) -> Result<usize, KupuError> {
    if line.len() > crate::MAX_FRAME_BYTES {
        return Err(KupuError::InvalidParams(format!(
            "frame {} bytes melebihi batas {}",
            line.len(),
            crate::MAX_FRAME_BYTES
        )));
    }
    Ok(line.len())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_request_with_id() {
        let raw = r#"{"jsonrpc":"2.0","id":1,"method":"daemon.status","params":{}}"#;
        let req: Request = serde_json::from_str(raw).unwrap();
        assert_eq!(req.method, "daemon.status");
        assert!(!req.is_notification());
    }

    #[test]
    fn parses_notification_without_id() {
        let raw = r#"{"jsonrpc":"2.0","method":"assistant.delta","params":{"text":"hi"}}"#;
        let req: Request = serde_json::from_str(raw).unwrap();
        assert!(req.is_notification());
    }

    #[test]
    fn rejects_oversized_frame() {
        let big = vec![b'x'; crate::MAX_FRAME_BYTES + 1];
        assert!(frame_len(&big).is_err());
    }
}
