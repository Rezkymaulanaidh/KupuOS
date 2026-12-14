//! `kupud` — daemon Kupu OS.
//!
//! Status scaffold: hanya parsing argumen, direktori runtime, dan logging.
//! Implementasi server UDS/JSON-RPC masuk Fase 2 (PRD §7.5).

use std::path::{Path, PathBuf};

use anyhow::{Context, Result};

fn main() -> Result<()> {
    if let Err(err) = run() {
        eprintln!("kupud: {err:#}");
        std::process::exit(1);
    }
    Ok(())
}

fn run() -> Result<()> {
    let mut socket: Option<PathBuf> = None;
    let mut args = std::env::args().skip(1);

    while let Some(arg) = args.next() {
        match arg.as_str() {
            "-V" | "--version" => {
                println!("kupud {}", env!("CARGO_PKG_VERSION"));
                return Ok(());
            }
            "-h" | "--help" => {
                print_help();
                return Ok(());
            }
            "--socket" => {
                let value = args.next().context("--socket membutuhkan path")?;
                socket = Some(PathBuf::from(value));
            }
            other => anyhow::bail!("argumen tidak dikenal: {other}"),
        }
    }

    let socket = socket.unwrap_or_else(default_socket);
    init_tracing();

    if let Some(dir) = socket.parent() {
        prepare_runtime_dir(dir)?;
    }

    tracing::info!(
        version = env!("CARGO_PKG_VERSION"),
        socket = %socket.display(),
        "kupud scaffold aktif; server JSON-RPC belum diimplementasikan (Fase 2)"
    );

    println!(
        "kupud {} — scaffold. Lihat docs/PRD.md §7.5 Fase 2.",
        env!("CARGO_PKG_VERSION")
    );
    Ok(())
}

fn default_socket() -> PathBuf {
    let runtime = std::env::var_os("XDG_RUNTIME_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            PathBuf::from(format!(
                "/tmp/kupu-{}",
                rustix::process::getuid().as_raw()
            ))
        });
    runtime.join("kupu").join("kupud.sock")
}

fn prepare_runtime_dir(dir: &Path) -> Result<()> {
    use std::os::unix::fs::PermissionsExt;

    std::fs::create_dir_all(dir)
        .with_context(|| format!("gagal membuat {}", dir.display()))?;
    std::fs::set_permissions(dir, std::fs::Permissions::from_mode(0o700))
        .with_context(|| format!("gagal mengatur permission {}", dir.display()))?;
    Ok(())
}

fn init_tracing() {
    use tracing_subscriber::EnvFilter;

    let filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info"));
    let _ = tracing_subscriber::fmt()
        .with_env_filter(filter)
        .with_target(false)
        .try_init();
}

fn print_help() {
    println!(
        "kupud {} — Kupu OS AI daemon\n\n\
         USAGE:\n    kupud [--socket <path>]\n\n\
         OPTIONS:\n    \
         --socket <path>  Path Unix socket (default: $XDG_RUNTIME_DIR/kupu/kupud.sock)\n    \
         -V, --version    Tampilkan versi\n    \
         -h, --help       Tampilkan bantuan",
        env!("CARGO_PKG_VERSION")
    );
}
