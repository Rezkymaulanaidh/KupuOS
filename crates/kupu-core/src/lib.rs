//! `kupu-core` — lapisan murni (tanpa I/O) untuk Kupu OS.
//!
//! Modul di sini sengaja tidak bergantung pada Tokio/FLTK agar guardrail
//! mudah diuji dan diaudit. Lihat `docs/PRD.md` §5.

#![forbid(unsafe_code)]

pub mod config;
pub mod error;
pub mod guard;
pub mod policy;
pub mod protocol;
pub mod tools;

/// Versi protokol JSON-RPC yang didukung daemon.
pub const PROTOCOL_VERSION: &str = "0.1";

/// Batas satu frame NDJSON (1 MiB). Lihat PRD Appendix A.1.
pub const MAX_FRAME_BYTES: usize = 1024 * 1024;
