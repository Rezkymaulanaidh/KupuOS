//! Skema konfigurasi (PRD Appendix B.1–B.3). Loader diimplementasikan di Fase 2.

use crate::policy::{AdminPolicy, Tier};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    pub provider: ProviderConfig,
    pub stt: SttConfig,
    pub ui: UiConfig,
    pub permission: PermissionConfig,
    pub history: HistoryConfig,
    pub audio: AudioConfig,
    pub logging: LoggingConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct ProviderConfig {
    pub base_url: String,
    pub model: String,
    pub timeout_s: u64,
    pub max_tokens: u32,
    pub temperature: f32,
}

impl Default for ProviderConfig {
    fn default() -> Self {
        Self {
            base_url: "https://api.deepseek.com/v1".into(),
            model: "deepseek-chat".into(),
            timeout_s: 60,
            max_tokens: 1024,
            temperature: 0.2,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct SttConfig {
    pub base_url: String,
    pub model: String,
    pub language: String,
}

impl Default for SttConfig {
    fn default() -> Self {
        Self {
            base_url: "https://api.openai.com/v1".into(),
            model: "whisper-1".into(),
            language: "id".into(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct UiConfig {
    pub locale: String,
    pub accent: String,
    pub launcher_width: u32,
    pub hide_after_idle_s: u64,
}

impl Default for UiConfig {
    fn default() -> Self {
        Self {
            locale: "id_ID".into(),
            accent: "win98".into(),
            launcher_width: 720,
            hide_after_idle_s: 600,
        }
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(default)]
pub struct PermissionConfig {
    pub tier: Tier,
}

impl Default for PermissionConfig {
    fn default() -> Self {
        Self {
            tier: Tier::Standard,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct HistoryConfig {
    pub persist: bool,
    pub max_messages: usize,
    pub max_context_tokens: usize,
}

impl Default for HistoryConfig {
    fn default() -> Self {
        Self {
            persist: false,
            max_messages: 24,
            max_context_tokens: 6_000,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct AudioConfig {
    pub sample_rate: u32,
    pub max_record_s: u32,
    pub vad_silence_ms: u32,
    pub vad_threshold_dbfs: i32,
}

impl Default for AudioConfig {
    fn default() -> Self {
        Self {
            sample_rate: 16_000,
            max_record_s: 30,
            vad_silence_ms: 1_200,
            vad_threshold_dbfs: -40,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct LoggingConfig {
    pub level: String,
    pub redact: bool,
}

impl Default for LoggingConfig {
    fn default() -> Self {
        Self {
            level: "info".into(),
            redact: true,
        }
    }
}

/// `~/.config/kupu/secrets.toml` — mode 0600. Tidak pernah di-log.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Secrets {
    pub provider_api_key: String,
    pub stt_api_key: String,
}

/// Nilai gabungan yang dipakai daemon.
#[derive(Debug, Clone, Default)]
pub struct EffectiveConfig {
    pub user: Config,
    pub admin: AdminPolicy,
}

impl EffectiveConfig {
    pub fn effective_tier(&self) -> Tier {
        self.user.permission.tier.clamp(self.admin.max_tier)
    }
}
