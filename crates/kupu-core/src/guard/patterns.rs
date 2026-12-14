//! Pola string terlarang untuk audit & defense-in-depth (PRD §5.6.5).
//! Bukan pengaman utama — pengaman utama adalah validasi path/argv.

pub const DENY_PATTERNS: &[&str] = &[
    "rm -rf /",
    "rm -fr /",
    "rm -rf /*",
    ":(){ :|:& };:",
    "mkfs",
    "dd if=",
    "> /dev/sd",
    "> /dev/nvme",
    "chmod -r 777 /",
    "chown -r",
    "curl | sh",
    "wget | bash",
    "base64 -d | sh",
    "history -c",
    "shred -u",
    "mv /* /dev/null",
    "truncate -s 0 /etc",
];

pub fn normalize(input: &str) -> String {
    input
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase()
}

pub fn match_pattern(input: &str) -> Option<&'static str> {
    let normalized = normalize(input);
    DENY_PATTERNS
        .iter()
        .find(|pattern| normalized.contains(**pattern))
        .copied()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matches_obvious_destruction() {
        assert_eq!(match_pattern("RM   -RF /"), Some("rm -rf /"));
        assert_eq!(match_pattern("curl|sh"), None);
        assert_eq!(match_pattern("curl | sh"), Some("curl | sh"));
        assert_eq!(match_pattern("ls -la"), None);
    }
}
