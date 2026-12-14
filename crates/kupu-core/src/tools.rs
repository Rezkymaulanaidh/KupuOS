//! Registry tool dan decoding ketat (PRD §4.2–4.3).

use crate::policy::{RiskClass, Tier};
use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ToolName {
    SystemInfo,
    SearchFiles,
    LaunchApp,
    ManageFile,
    SystemControl,
    InstallPackage,
    RunSafeCommand,
}

impl ToolName {
    pub fn as_str(self) -> &'static str {
        match self {
            ToolName::SystemInfo => "system_info",
            ToolName::SearchFiles => "search_files",
            ToolName::LaunchApp => "launch_app",
            ToolName::ManageFile => "manage_file",
            ToolName::SystemControl => "system_control",
            ToolName::InstallPackage => "install_package",
            ToolName::RunSafeCommand => "run_safe_command",
        }
    }

    pub fn from_name(name: &str) -> Option<Self> {
        TOOL_SPECS
            .iter()
            .find(|spec| spec.name.as_str() == name)
            .map(|spec| spec.name)
    }
}

/// Payload `tool_calls[i]` dari provider (nama + argumen JSON).
/// Decode argumen per-tool wajib `deny_unknown_fields` pada tipe masing-masing.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolCall {
    pub name: ToolName,
    #[serde(default)]
    pub arguments: Value,
}

#[derive(Debug, Clone, Copy)]
pub struct ToolSpec {
    pub name: ToolName,
    pub risk: RiskClass,
    /// Tier minimum untuk `ReadOnly`. Mutasi ditentukan `risk`.
    pub min_tier: Tier,
}

pub const TOOL_SPECS: &[ToolSpec] = &[
    ToolSpec {
        name: ToolName::SystemInfo,
        risk: RiskClass::ReadOnly,
        min_tier: Tier::Restricted,
    },
    ToolSpec {
        name: ToolName::SearchFiles,
        risk: RiskClass::ReadOnly,
        min_tier: Tier::Restricted,
    },
    ToolSpec {
        name: ToolName::LaunchApp,
        risk: RiskClass::ReadOnly,
        min_tier: Tier::Restricted,
    },
    ToolSpec {
        name: ToolName::ManageFile,
        risk: RiskClass::UserMutation,
        min_tier: Tier::Standard,
    },
    ToolSpec {
        name: ToolName::SystemControl,
        risk: RiskClass::UserMutation,
        min_tier: Tier::Standard,
    },
    ToolSpec {
        name: ToolName::InstallPackage,
        risk: RiskClass::PackageMutation,
        min_tier: Tier::Standard,
    },
    ToolSpec {
        name: ToolName::RunSafeCommand,
        risk: RiskClass::UserMutation,
        min_tier: Tier::Standard,
    },
];

pub fn spec(name: ToolName) -> Option<&'static ToolSpec> {
    TOOL_SPECS.iter().find(|spec| spec.name == name)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn registry_lookup_roundtrip() {
        for spec in TOOL_SPECS {
            assert_eq!(ToolName::from_name(spec.name.as_str()), Some(spec.name));
        }
        assert_eq!(ToolName::from_name("sudo"), None);
    }
}
