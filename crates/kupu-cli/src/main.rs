//! `kupu` — CLI debug: mengirim satu request JSON-RPC ke `kupud`.
//!
//! Contoh: `kupu status`, `kupu ask halo`, `kupu audit`.

use std::io::{BufRead, BufReader, Write};
use std::os::unix::net::UnixStream;
use std::path::PathBuf;

use anyhow::{Context, Result};
use serde_json::{json, Value};

fn main() -> Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();

    match args.first().map(String::as_str) {
        Some("-V") | Some("--version") => {
            println!("kupu {}", env!("CARGO_PKG_VERSION"));
            Ok(())
        }
        Some("status") => call("daemon.status", json!({})),
        Some("audit") => call("audit.tail", json!({ "limit": 20 })),
        Some("ask") => {
            let text = args[1..].join(" ");
            anyhow::ensure!(!text.is_empty(), "pemakaian: kupu ask <teks>");
            call("assistant.ask", json!({ "text": text }))
        }
        _ => {
            println!(
                "kupu {} — CLI debug\n\nPemakaian:\n  kupu status\n  kupu ask <teks>\n  kupu audit\n\n\
                 Env: KUPU_SOCKET=/path/ke/kupud.sock",
                env!("CARGO_PKG_VERSION")
            );
            Ok(())
        }
    }
}

fn call(method: &str, params: Value) -> Result<()> {
    let path = socket_path();
    let mut stream = UnixStream::connect(&path)
        .with_context(|| format!("tidak bisa terhubung ke {}", path.display()))?;

    let request = json!({
        "jsonrpc": "2.0",
        "id": 1,
        "method": method,
        "params": params,
    });

    stream.write_all(request.to_string().as_bytes())?;
    stream.write_all(b"\n")?;
    stream.flush()?;

    let mut reader = BufReader::new(stream);
    let mut line = String::new();
    reader.read_line(&mut line)?;

    let trimmed = line.trim_end();
    if trimmed.is_empty() {
        anyhow::bail!("daemon menutup koneksi tanpa respons");
    }
    println!("{trimmed}");
    Ok(())
}

fn socket_path() -> PathBuf {
    if let Ok(path) = std::env::var("KUPU_SOCKET") {
        return PathBuf::from(path);
    }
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
