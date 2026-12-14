//! `CmdGuard` — allowlist binary/flag dan penolakan shell meta (PRD §5.6, §5.8).

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum CmdError {
    #[error("argv kosong")]
    Empty,
    #[error("program harus berupa basename tanpa path")]
    NotBasename,
    #[error("binary terlarang")]
    ForbiddenBinary,
    #[error("binary tidak ada di allowlist")]
    NotAllowed,
    #[error("argumen mengandung shell meta")]
    ShellMeta,
    #[error("flag terlarang")]
    ForbiddenFlag,
}

/// Karakter yang tidak boleh muncul di argumen mana pun (defense in depth).
pub const SHELL_META: &[char] = &[';', '|', '&', '$', '`', '>', '<', '\\', '\n', '\0'];

pub const READ_ONLY_BINS: &[&str] = &[
    "ls", "cat", "head", "tail", "wc", "file", "stat", "du", "df", "free", "uptime", "uname",
    "hostname", "whoami", "id", "groups", "ps", "pgrep", "ip", "ss", "lsblk", "lscpu", "lspci",
    "lsusb", "date", "cal", "which", "echo", "pwd", "find", "grep", "sort", "uniq", "cut", "tr",
    "diff",
];

pub const MUTATING_BINS: &[&str] = &[
    "mkdir", "cp", "mv", "rm", "touch", "chmod", "tar", "unzip", "ln", "realpath",
];

pub const FORBIDDEN_BINS: &[&str] = &[
    "sudo", "su", "doas", "pkexec", "sh", "bash", "zsh", "fish", "dash", "ksh", "csh", "tcsh",
    "eval", "exec", "source", "python", "python3", "perl", "ruby", "node", "php", "lua", "dd",
    "mkfs", "fdisk", "sfdisk", "parted", "gdisk", "wipefs", "shred", "mount", "umount", "swapon",
    "swapoff", "chroot", "pivot_root", "unshare", "nsenter", "insmod", "rmmod", "modprobe",
    "depmod", "iptables", "ip6tables", "nft", "ebtables", "ufw", "firewall-cmd", "systemctl",
    "service", "initctl", "update-rc.d", "crontab", "at", "apt", "apt-get", "dpkg", "aptitude",
    "snap", "flatpak", "curl", "wget", "nc", "netcat", "ncat", "socat", "telnet", "ssh", "scp",
    "rsync", "kill", "killall", "pkill", "reboot", "shutdown", "halt", "poweroff", "init",
    "telinit", "chown", "chgrp", "setcap",
];

/// Flag yang dilarang per binary (contoh: `find -exec`, `tar --checkpoint-action`).
pub fn forbidden_flags(program: &str) -> &'static [&'static str] {
    match program {
        "find" => &[
            "-exec", "-execdir", "-ok", "-okdir", "-delete", "-fprint", "-fprintf", "-fls",
        ],
        "tar" => &["--absolute-names", "--checkpoint-action", "-P"],
        _ => &[],
    }
}

#[derive(Debug, Clone, Copy)]
pub struct CmdGuard {
    pub allow_mutating: bool,
}

impl CmdGuard {
    pub fn new(allow_mutating: bool) -> Self {
        Self { allow_mutating }
    }

    pub fn validate(&self, argv: &[String]) -> Result<(), CmdError> {
        let program = argv.first().ok_or(CmdError::Empty)?;
        if program.is_empty() || program.contains('/') {
            return Err(CmdError::NotBasename);
        }
        if FORBIDDEN_BINS.contains(&program.as_str()) {
            return Err(CmdError::ForbiddenBinary);
        }

        let allowed = READ_ONLY_BINS.contains(&program.as_str())
            || (self.allow_mutating && MUTATING_BINS.contains(&program.as_str()));
        if !allowed {
            return Err(CmdError::NotAllowed);
        }

        let banned = forbidden_flags(program);
        for arg in &argv[1..] {
            if arg.chars().any(|c| SHELL_META.contains(&c)) {
                return Err(CmdError::ShellMeta);
            }
            if banned.iter().any(|flag| arg == flag || arg.starts_with(&format!("{flag}="))) {
                return Err(CmdError::ForbiddenFlag);
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn argv(parts: &[&str]) -> Vec<String> {
        parts.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn rejects_shell_and_sudo() {
        let guard = CmdGuard::new(true);
        assert_eq!(guard.validate(&argv(&["sh", "-c", "id"])), Err(CmdError::ForbiddenBinary));
        assert_eq!(guard.validate(&argv(&["sudo", "apt", "update"])), Err(CmdError::ForbiddenBinary));
    }

    #[test]
    fn rejects_shell_meta() {
        let guard = CmdGuard::new(true);
        assert_eq!(
            guard.validate(&argv(&["ls", ";rm", "-rf", "/"])),
            Err(CmdError::ShellMeta)
        );
    }

    #[test]
    fn rejects_find_exec() {
        let guard = CmdGuard::new(true);
        assert_eq!(
            guard.validate(&argv(&["find", ".", "-delete"])),
            Err(CmdError::ForbiddenFlag)
        );
        assert_eq!(
            guard.validate(&argv(&["tar", "--absolute-names", "-cf", "a.tar", "x"])),
            Err(CmdError::ForbiddenFlag)
        );
    }

    #[test]
    fn mutating_requires_opt_in() {
        let read_only = CmdGuard::new(false);
        assert_eq!(
            read_only.validate(&argv(&["rm", "a.txt"])),
            Err(CmdError::NotAllowed)
        );
        assert!(CmdGuard::new(true).validate(&argv(&["rm", "a.txt"])).is_ok());
    }

    #[test]
    fn rejects_absolute_program_path() {
        let guard = CmdGuard::new(true);
        assert_eq!(
            guard.validate(&argv(&["/usr/bin/ls"])),
            Err(CmdError::NotBasename)
        );
    }
}
