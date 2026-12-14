//! Guardrail hardcoded (PRD §5.5–5.8).
//!
//! Urutan evaluasi wajib: schema → registry → tier → argumen → risk gate.
//! Jangan pernah memanggil `executor` tanpa melewati `policy::Verdict`.

pub mod cmd;
pub mod path;
pub mod patterns;

pub use cmd::{CmdError, CmdGuard};
pub use path::{PathError, PathGuard};
