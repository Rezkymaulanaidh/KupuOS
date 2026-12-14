//! Error domain Kupu + pemetaan ke JSON-RPC error code (PRD Appendix A.5).

use thiserror::Error;

#[derive(Debug, Error)]
pub enum KupuError {
    #[error("invalid params: {0}")]
    InvalidParams(String),
    #[error("permission denied: {0}")]
    PermissionDenied(String),
    #[error("guardrail blocked: {0}")]
    GuardrailBlocked(String),
    #[error("provider unavailable: {0}")]
    ProviderUnavailable(String),
    #[error("tier cap exceeded")]
    TierCapExceeded,
    #[error("secret missing: API key belum diatur")]
    SecretMissing,
    #[error("cancelled")]
    Cancelled,
    #[error("too many connections")]
    TooManyConnections,
    #[error("io error: {0}")]
    Io(#[from] std::io::Error),
    #[error("json error: {0}")]
    Json(#[from] serde_json::Error),
}

impl KupuError {
    pub fn rpc_code(&self) -> i32 {
        match self {
            KupuError::Json(_) => -32700,
            KupuError::InvalidParams(_) => -32602,
            KupuError::PermissionDenied(_) => -32000,
            KupuError::GuardrailBlocked(_) => -32001,
            KupuError::ProviderUnavailable(_) => -32002,
            KupuError::TierCapExceeded => -32003,
            KupuError::Cancelled => -32004,
            KupuError::TooManyConnections => -32005,
            KupuError::SecretMissing => -32006,
            KupuError::Io(_) => -32603,
        }
    }
}
