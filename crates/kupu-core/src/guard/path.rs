//! `PathGuard` — allow-root/deny-list dan (Fase 3) `openat2` TOCTOU-safe.

use std::path::{Component, Path, PathBuf};

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum PathError {
    #[error("path kosong")]
    Empty,
    #[error("path mengandung NUL byte")]
    NulByte,
    #[error("path non-UTF8 tidak didukung")]
    Unsupported,
    #[error("path keluar dari allow-root")]
    OutsideAllowRoot,
    #[error("path berada di daftar terlarang")]
    DenyListed,
    #[error("symlink ditolak")]
    SymlinkDenied,
}

/// Root yang selalu dilarang, terlepas dari allow-root.
pub const DENY_PREFIXES: &[&str] = &[
    "/etc", "/usr", "/boot", "/sys", "/proc", "/dev", "/root", "/bin", "/sbin", "/lib",
    "/lib32", "/lib64", "/var/lib", "/var/log", "/var/cache/apt",
];

/// Komponen direktori sensitif di dalam home.
pub const DENY_HOME_COMPONENTS: &[&str] = &[
    ".ssh", ".gnupg", ".password-store", ".aws", ".mozilla", ".config/gh",
];

#[derive(Debug, Clone)]
pub struct PathGuard {
    home: PathBuf,
    uid: u32,
}

impl PathGuard {
    pub fn new(home: impl Into<PathBuf>, uid: u32) -> Self {
        Self {
            home: home.into(),
            uid,
        }
    }

    pub fn home(&self) -> &Path {
        &self.home
    }

    pub fn uid(&self) -> u32 {
        self.uid
    }

    /// Normalisasi leksikal + cek allow-root/deny-list.
    ///
    /// TODO(Fase 3): buka dengan `openat2(RESOLVE_BENEATH | RESOLVE_NO_SYMLINKS)`
    /// dan operasikan pada file descriptor, bukan path string (PRD §5.7).
    pub fn resolve_lexical(&self, requested: &Path) -> Result<PathBuf, PathError> {
        let raw = requested.to_str().ok_or(PathError::Unsupported)?;
        if raw.is_empty() {
            return Err(PathError::Empty);
        }
        if raw.contains('\0') {
            return Err(PathError::NulByte);
        }

        let absolute = if requested.is_absolute() {
            requested.to_path_buf()
        } else {
            self.home.join(requested)
        };

        let mut normalized = PathBuf::new();
        for component in absolute.components() {
            match component {
                Component::RootDir | Component::Prefix(_) => normalized.push("/"),
                Component::CurDir => {}
                Component::ParentDir => {
                    if !normalized.pop() {
                        return Err(PathError::OutsideAllowRoot);
                    }
                }
                Component::Normal(part) => normalized.push(part),
            }
        }

        if !normalized.starts_with(&self.home) {
            return Err(PathError::OutsideAllowRoot);
        }
        if self.is_deny_listed(&normalized) {
            return Err(PathError::DenyListed);
        }
        Ok(normalized)
    }

    pub fn is_deny_listed(&self, path: &Path) -> bool {
        if DENY_PREFIXES
            .iter()
            .any(|prefix| path.starts_with(prefix))
        {
            return true;
        }
        let relative = match path.strip_prefix(&self.home) {
            Ok(rest) => rest,
            Err(_) => return false,
        };
        DENY_HOME_COMPONENTS
            .iter()
            .any(|component| relative.starts_with(component))
            || relative.ends_with("secrets.toml")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn guard() -> PathGuard {
        PathGuard::new("/home/rani", 1000)
    }

    #[test]
    fn rejects_escape_via_parent_dir() {
        assert_eq!(
            guard().resolve_lexical(Path::new("../../etc/passwd")),
            Err(PathError::OutsideAllowRoot)
        );
    }

    #[test]
    fn rejects_system_prefix() {
        assert_eq!(
            guard().resolve_lexical(Path::new("/etc/passwd")),
            Err(PathError::OutsideAllowRoot)
        );
    }

    #[test]
    fn rejects_secret_files() {
        assert_eq!(
            guard().resolve_lexical(Path::new("/home/rani/.ssh/id_ed25519")),
            Err(PathError::DenyListed)
        );
        assert_eq!(
            guard().resolve_lexical(Path::new("/home/rani/.config/kupu/secrets.toml")),
            Err(PathError::DenyListed)
        );
    }

    #[test]
    fn accepts_normal_home_path() {
        let resolved = guard()
            .resolve_lexical(Path::new("/home/rani/Documents/a.txt"))
            .unwrap();
        assert_eq!(resolved, PathBuf::from("/home/rani/Documents/a.txt"));
    }

    #[test]
    fn rejects_nul_byte() {
        assert_eq!(
            guard().resolve_lexical(Path::new("/home/rani/a\0b")),
            Err(PathError::NulByte)
        );
    }
}
