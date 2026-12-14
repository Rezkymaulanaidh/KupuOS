<p align="center"><img src="assets/branding/kupu-128.png" alt="Logo Kupu OS" width="96"></p>

# Kupu OS

Kupu OS adalah eksperimen sistem operasi untuk laptop lama. Basisnya Debian 13
minimal, desktopnya IceWM dengan tema Windows 98, dan asisten AI-nya berjalan
sebagai daemon Rust yang memanggil API cloud. Targetnya sesi desktop idle di
bawah 300 MB RAM pada mesin dengan 2 GB atau lebih.

Nama "kupu-kupu" dipilih karena serangga itu ringan dan berpindah cepat. Ambisi
proyeknya sama: membuat perangkat yang biasanya cuma kuat membuka satu tab
menjadi bisa dipakai untuk bekerja dengan bantuan bahasa alami.

## Status

Belum bisa dipakai sebagai sistem operasi sehari-hari. Isi repo saat ini:

- `docs/PRD.md` versi 1.1, dokumen acuan tunggal untuk scope, keamanan, dan
  milestone.
- Kerangka Cargo workspace yang bisa dikompilasi, berisi tipe protokol,
  permission policy, dan guardrail di `kupu-core`. Daemon, UI, dan CLI masih
  stub.
- Skrip instalasi dan uninstall yang belum menyentuh unduhan rilis.
- Tema IceWM awal, unit systemd, aturan polkit, dan sudoers sempit untuk helper
  root.
- Logo kupu-kupu pixel art orisinal di `assets/branding/`.

Input suara (push-to-talk dan STT) ditunda ke v0.2. Versi pertama hanya
menerima teks.

## Target

| Metrik | Target |
|---|---|
| RAM sesi desktop saat idle | ≤ 300 MB |
| Batas sistem dasar | < 1 GB |
| RSS `kupud` steady-state | ≤ 25 MB |
| Basis | Debian 13 "Trixie", amd64, X11 |
| Desktop | IceWM + `fltk-rs`, tanpa Electron atau WebView |
| AI | API cloud BYOK (DeepSeek, OpenAI, OpenRouter, Gemini-compatible) |
| Interaksi v0.1 | Teks lewat hotkey `Super+Space` |

Perangkat referensi final belum ditetapkan. Setiap hasil pengukuran harus
menyertakan spesifikasi mesin yang dipakai.

## Struktur repo

```text
docs/PRD.md          # dokumen acuan
crates/kupu-core/    # protokol, policy tier, guard path/perintah, config
crates/kupu-daemon/  # kupud: server UDS, klien LLM, executor, audit
crates/kupu-ui/      # kupu-ui: launcher dan dialog FLTK
crates/kupu-cli/     # kupu: alat debug
assets/icewm/        # tema Kupu98, menu, keybinding
assets/branding/     # logo dan ikon
assets/systemd/      # unit user kupud
assets/polkit/       # izin NetworkManager
assets/sudoers/      # helper instalasi paket
scripts/             # install.sh, uninstall.sh, measure-ram.sh, kupu-hotkey
```

## Membangun

Mesin pengembangan butuh Rust 1.85 atau lebih baru, CMake 3.15, compiler C++17,
dan header X11. Daftar paket Debian ada di PRD §7.2.

```sh
cargo fmt --all --check
cargo clippy --all-targets -- -D warnings
cargo test --workspace
cargo build --release
```

Mesin target tidak perlu toolchain Rust kalau memakai paket `.deb` dari
rilis.

## Urutan membaca

1. `docs/PRD.md` §1 untuk visi dan KPI.
2. §2 untuk scope v0.1 dan daftar non-goal.
3. §5 sebelum menyentuh `guard`, `executor`, atau tool apa pun.
4. §7 untuk struktur modul dan urutan pengerjaan.

Aturan kerja untuk agen coding ada di `AGENTS.md`. Guardrail tidak boleh
dilonggarkan, dan tidak ada `Command::new` di luar `executor.rs`.

## Aset

Logo dan ikon dibuat dari nol, berlisensi CC0-1.0. Palet dan cara regenerasi
ada di `assets/branding/README.md`. Tema IceWM tidak memakai berkas Microsoft;
bentuknya meniru bahasa visual klasik, bukan menyalin aset.

## Lisensi

Kode berlisensi ganda MIT atau Apache-2.0. Pilih salah satu. Teks lengkap ada
di `LICENSE-MIT` dan `LICENSE-APACHE`.

`LICENSE-APACHE` masih berupa catatan singkat. Ganti dengan teks Apache-2.0
resmi sebelum rilis publik pertama.
