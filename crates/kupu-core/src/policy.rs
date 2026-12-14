//! Permission tier, risk class, dan verdict (PRD §5.2–5.4).

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(try_from = "u8", into = "u8")]
#[repr(u8)]
pub enum Tier {
    Restricted = 1,
    #[default]
    Standard = 2,
    Autonomous = 3,
}

impl Tier {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            1 => Some(Tier::Restricted),
            2 => Some(Tier::Standard),
            3 => Some(Tier::Autonomous),
            _ => None,
        }
    }

    /// Tier efektif = min(pilihan pengguna, batas admin).
    pub fn clamp(self, max: Tier) -> Tier {
        if self > max {
            max
        } else {
            self
        }
    }
}

impl TryFrom<u8> for Tier {
    type Error = String;

    fn try_from(value: u8) -> Result<Self, Self::Error> {
        Tier::from_u8(value).ok_or_else(|| format!("tier tidak valid: {value}"))
    }
}

impl From<Tier> for u8 {
    fn from(value: Tier) -> u8 {
        value as u8
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RiskClass {
    ReadOnly,
    UserMutation,
    PackageMutation,
    PowerState,
    PrivilegeEscalation,
    Forbidden,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConfirmReason {
    UserMutation,
    PackageMutation,
    PowerState,
    PrivilegeEscalation,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DenyReason {
    UnknownTool,
    InvalidArgs,
    TierDenied,
    PathDenied,
    SymlinkDenied,
    BinaryDenied,
    ShellMetaDenied,
    FlagDenied,
    InvalidPackageName,
    ProtectedPackage,
    Forbidden,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Verdict {
    Allow,
    Confirm(ConfirmReason),
    Deny(DenyReason),
}

impl Verdict {
    /// Matriks keputusan tunggal. Semua tool call wajib lewat sini.
    pub fn evaluate(tier: Tier, risk: RiskClass) -> Verdict {
        match risk {
            RiskClass::ReadOnly => Verdict::Allow,
            RiskClass::Forbidden => Verdict::Deny(DenyReason::Forbidden),
            RiskClass::UserMutation => match tier {
                Tier::Restricted => Verdict::Deny(DenyReason::TierDenied),
                Tier::Standard => Verdict::Confirm(ConfirmReason::UserMutation),
                Tier::Autonomous => Verdict::Allow,
            },
            RiskClass::PackageMutation => match tier {
                Tier::Restricted => Verdict::Deny(DenyReason::TierDenied),
                Tier::Standard => Verdict::Confirm(ConfirmReason::PackageMutation),
                Tier::Autonomous => Verdict::Allow,
            },
            RiskClass::PowerState => match tier {
                Tier::Restricted => Verdict::Deny(DenyReason::TierDenied),
                Tier::Standard => Verdict::Confirm(ConfirmReason::PowerState),
                Tier::Autonomous => Verdict::Allow,
            },
            // Eskalasi hak akses SELALU butuh izin eksplisit (PRD INV-5).
            RiskClass::PrivilegeEscalation => match tier {
                Tier::Restricted => Verdict::Deny(DenyReason::TierDenied),
                _ => Verdict::Confirm(ConfirmReason::PrivilegeEscalation),
            },
        }
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct AdminPolicy {
    pub max_tier: Tier,
    pub allow_network_tools: bool,
    pub allow_privileged_tools: bool,
    pub audit_hash_chain: bool,
}

impl Default for AdminPolicy {
    fn default() -> Self {
        Self {
            max_tier: Tier::Autonomous,
            allow_network_tools: false,
            allow_privileged_tools: false,
            audit_hash_chain: true,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn privilege_escalation_always_requires_confirmation() {
        for tier in [Tier::Standard, Tier::Autonomous] {
            assert!(matches!(
                Verdict::evaluate(tier, RiskClass::PrivilegeEscalation),
                Verdict::Confirm(ConfirmReason::PrivilegeEscalation)
            ));
        }
    }

    #[test]
    fn restricted_tier_denies_all_mutations() {
        for risk in [
            RiskClass::UserMutation,
            RiskClass::PackageMutation,
            RiskClass::PowerState,
        ] {
            assert!(matches!(
                Verdict::evaluate(Tier::Restricted, risk),
                Verdict::Deny(DenyReason::TierDenied)
            ));
        }
    }

    #[test]
    fn forbidden_is_denied_at_every_tier() {
        for tier in [Tier::Restricted, Tier::Standard, Tier::Autonomous] {
            assert!(matches!(
                Verdict::evaluate(tier, RiskClass::Forbidden),
                Verdict::Deny(DenyReason::Forbidden)
            ));
        }
    }

    #[test]
    fn clamp_never_exceeds_admin_cap() {
        assert_eq!(Tier::Autonomous.clamp(Tier::Standard), Tier::Standard);
        assert_eq!(Tier::Restricted.clamp(Tier::Autonomous), Tier::Restricted);
    }
}
