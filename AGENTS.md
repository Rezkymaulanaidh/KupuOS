# Aturan Agen Coding (Kupu OS)

Acuan: `docs/PRD.md`. Baca §5 (keamanan) sebelum menyentuh `guard`, `executor`, atau tool apa pun.

## Non-negotiable

1. Satu task PRD = satu PR. Jangan menyentuh file di luar scope task.
2. Sebelum PR: `cargo fmt --all`, `cargo clippy --all-targets -- -D warnings`, `cargo test --workspace`.
3. Dilarang menambah dependency tanpa memperbarui PRD §7.4 (alasan, lisensi, dampak ukuran).
4. Dilarang melemahkan guardrail atau mengubah test keamanan S-01..S-18 agar lulus.
5. Tidak ada `Command::new` di luar `crates/kupu-daemon/src/executor.rs`.
6. Tidak ada `sh -c` / `bash -c` di seluruh workspace.
7. Anggaran RAM: `kupud` ≤ 25 MB, idle desktop ≤ 300 MB. Ukur, jangan menebak.
8. Jika task gagal 2x, berhenti dan tulis analisis; jangan menebak.

## Urutan kerja

Gelombang task ada di PRD §7.6. Ambil task dengan dependency yang sudah selesai.
Setiap PR menyertakan: ringkasan, bukti test, dampak RAM (jika daemon/UI), screenshot (jika UI).
