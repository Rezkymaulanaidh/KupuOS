# PRD — Kupu OS

**Product Requirements Document untuk `kupu-os` v0.1 "Kupu"**

| Item | Nilai |
|---|---|
| Nama produk | Kupu OS (`kupu-os`) |
| Versi dokumen | 1.1 (execution-ready) |
| Tanggal | 2026-12-14 |
| Status | **Approved for implementation** |
| Pemilik | Principal Systems Architect |
| Lisensi | MIT OR Apache-2.0 (dual) |
| Platform | Debian 13 "Trixie", `amd64`, X11 |
| Bahasa dokumen | Indonesia (istilah teknis Inggris dipertahankan) |
| Dokumen terkait | `README.md`, `SECURITY.md`, `docs/PROTOCOL.md` (diturunkan dari Appendix A) |

> **Revisi 1.1 (2026-12-14):** input suara (PTT/STT) dipindah ke v0.2 agar v0.1 sepenuhnya berbasis teks; perangkat referensi final belum ditetapkan (Q1); seluruh aset visual dibuat dari nol dengan lisensi permisif.

---

## Daftar Isi

1. [Ringkasan Eksekutif & Visi Produk](#1-ringkasan-eksekutif--visi-produk)
2. [Scope (v0.1 MVP) vs Non-Goals](#2-scope-v01-mvp-vs-non-goals)
3. [Arsitektur Sistem & Alur Data](#3-arsitektur-sistem--alur-data)
4. [Spesifikasi Fungsional & Tool Calling Schema](#4-spesifikasi-fungsional--tool-calling-schema)
5. [Spesifikasi Keamanan & Permission Matrix](#5-spesifikasi-keamanan--permission-matrix)
6. [Anggaran Memori (RAM Budget) & Target Performa](#6-anggaran-memori-ram-budget--target-performa)
7. [Struktur Proyek Rust & Milestone Pengembangan](#7-struktur-proyek-rust--milestone-pengembangan)
8. [Risiko, Asumsi, dan Open Questions](#8-risiko-asumsi-dan-open-questions)
- [Appendix A — Spesifikasi Protokol JSON-RPC](#appendix-a--spesifikasi-protokol-json-rpc)
- [Appendix B — Konfigurasi, systemd Unit, dan Integrasi Desktop](#appendix-b--konfigurasi-systemd-unit-dan-integrasi-desktop)
- [Appendix C — Daftar Paket & Tuning Sistem](#appendix-c--daftar-paket--tuning-sistem)
- [Appendix D — Format Audit Log](#appendix-d--format-audit-log)
- [Appendix E — Glosarium](#appendix-e--glosarium)

---

## 1. Ringkasan Eksekutif & Visi Produk

### 1.1 Masalah

1. **Desktop modern membunuh perangkat keras lama.** Sesi GNOME/KDE idle memakai 1,2–2,0 GB RAM. Laptop 2–4 GB RAM (ThinkPad X230, Aspire One, netbook Atom) menjadi tidak terpakai, padahal CPU-nya masih cukup untuk pekerjaan teks.
2. **Asisten AI desktop saat ini boros.** Implementasi populer berbasis Electron/WebView memakai 150–300 MB hanya untuk merender satu kotak input, dan model lokal membutuhkan 4–8 GB RAM.
3. **Kesenjangan literasi terminal.** Pengguna awam butuh kendali sistem lewat bahasa alami, tetapi solusi "AI yang bisa menjalankan perintah" umumnya memberi model akses shell tanpa lapisan pengaman yang dapat diaudit.

### 1.2 Visi

> **Kupu OS** adalah distro Linux eksperimental yang mengubah laptop tua menjadi komputer cerdas: desktop retro yang ringan, plus asisten AI system-wide yang dapat dipercaya karena setiap tindakan destruktif difilter oleh kode Rust, bukan oleh *system prompt*.

Nama "Kupu" (kupu-kupu) melambangkan tiga sifat yang menjadi batasan desain: **ringan**, **lincah**, dan **mampu bertransformasi** — dari perangkat keras usang menjadi perangkat yang berguna.

### 1.3 Prinsip Desain (Non-Negotiable)

| ID | Prinsip | Konsekuensi teknis |
|---|---|---|
| P1 | **RAM adalah fitur.** | Anggaran memori diuji di CI; PR yang menaikkan RSS daemon > 1 MB wajib justifikasi. |
| P2 | **Tanpa WebView, tanpa Electron, tanpa model lokal.** | UI = FLTK native; inferensi = Cloud API (BYOK). |
| P3 | **Output LLM adalah input tidak tepercaya.** | Validasi tool call, path, dan argv dilakukan di Rust; *prompt injection* tidak boleh menjadi eskalasi. |
| P4 | **Perbaiki perangkatnya, bukan penggunanya.** | X11 + IceWM, tanpa kompositor, tanpa akselerasi GPU. |
| P5 | **Teknologi membosankan, sengaja.** | Debian stable, `apt`, `systemd`, `Xorg`. Tanpa server paket sendiri, tanpa `.iso`. |
| P6 | **Fail closed.** | Tanpa UI untuk konfirmasi → tolak. Tanpa API key → tolak dengan pesan jelas. Tanpa guardrail valid → jangan eksekusi. |
| P7 | **Dapat diaudit dan dibalik.** | Setiap mutasi tercatat di audit log ber-hash-chain; tidak ada operasi disk-level di v0.1. |

### 1.4 Persona & Use Case Utama

| Persona | Konteks | Use case kunci |
|---|---|---|
| **Rani, mahasiswa** | Laptop 2013, 4 GB RAM, HDD→SSD, butuh menulis tugas | "Buka LibreOffice", "Cari file proposalku", "Ringkas isi catatan.txt" |
| **Pak Budi, pengguna awam** | Netbook 2 GB, takut terminal | "Matikan suara", "Sambungkan ke Wi-Fi kampus", "Hapus file download lama" |
| **Dev/contributor** | Ingin ikut *vibe-coding* dengan agen | Menjalankan `kupud` headless, menguji guardrail, menambah provider |

### 1.5 Definisi Sukses (Product KPI)

| KPI | Target | Cara ukur |
|---|---|---|
| Idle RAM sesi desktop | **≤ 300 MB** (P95, 3 perangkat referensi) | `scripts/measure-ram.sh`, PSS dari `smaps_rollup` |
| RSS `kupud` steady-state | **≤ 25 MB**, growth < 2 MB / 500 request | `systemd-cgtop` + soak test |
| Cold boot → desktop | ≤ 30 s (SSD), ≤ 60 s (HDD 5400 rpm) | `systemd-analyze`, stopwatch |
| Hotkey → jendela terlihat | ≤ 150 ms | `xdotool`/manual, 30 sampel |
| PTT → teks tampil (p95, **v0.2**) | ≤ 3 s pada 20 Mbps | timestamp audit |
| Instalasi bersih | ≥ 95% sukses di Debian 13 netinst | 10 VM run |
| Crash-free session | ≥ 99% | `journalctl` scan |

### 1.6 Perangkat Referensi

| Kode | Spesifikasi | Peran |
|---|---|---|
| **REF-A** | ThinkPad X230, i5-3320M, 4 GB DDR3, SSD SATA | Target utama |
| **REF-B** | Aspire One D270, Atom N2600, 2 GB, HDD 5400 rpm | Batas bawah (hard case) |
| **REF-C** | QEMU 2 vCPU / 2 GB / virtio | Baseline CI & reproduksi bug |

Perangkat referensi final belum dipilih (Q1). Sampai ada unit tetap, setiap pengukuran mencatat CPU, RAM, dan jenis disk mesin uji. KPI absolut di §1.5 berlaku untuk semua mesin `x86_64` dengan RAM ≥ 2 GB.

---

## 2. Scope (v0.1 MVP) vs Non-Goals

### 2.1 In-Scope v0.1 — Empat Deliverable

| # | Deliverable | Isi | Acceptance Criteria (ringkas) |
|---|---|---|---|
| **D1** | **Distro baseline** | Debian 13 netinst + `install.sh` yang memasang Xorg, IceWM, LightDM autologin, tema retro "Kupu98", font W95FA, keybinding `Super+Space` | Fresh netinst → reboot → desktop retro; idle RAM ≤ 200 MB tanpa `kupud`; tidak ada aset Microsoft |
| **D2** | **`kupud` (kupu-daemon)** | Binary Rust: UDS JSON-RPC server, provider OpenAI-compatible (streaming SSE + tool calling), permission engine, guardrails, executor, audit log, systemd user unit | `kupu ask "halo"` streaming; seluruh security test hijau; RSS ≤ 25 MB setelah 24 jam soak |
| **D3** | **`kupu-ui`** | Binary Rust + `fltk-rs`: launcher retro, dialog konfirmasi Win98-style, menu pengaturan (API key BYOK, provider, tier, tes koneksi), input teks; PTT/STT menyusul di v0.2 | Hotkey → window ≤ 150 ms; API key write-only; konfirmasi L2 muncul ≤ 150 ms; UI mati tidak membuat daemon crash |
| **D4** | **`install.sh`** | Skrip idempoten: cek distro, pasang paket apt, unduh `.deb` rilis (sha256) atau build lokal, pasang unit/polkit/theme, verifikasi pasca-instalasi | `--dry-run` aman; dua kali jalan tidak merusak; `uninstall.sh` mengembalikan sistem ke kondisi sebelum Kupu (kecuali paket base) |

**Tidak ada `.iso` di v0.1.** Distribusi berupa skrip + arsip `.deb` di GitHub Releases. Pengguna memulai dari Debian 13 netinst resmi.

### 2.2 Non-Goals (Eksplisit)

| Non-goal | Alasan | Target |
|---|---|---|
| Image `.iso` / installer GUI | Menambah beban maintenance; netinst + script cukup untuk eksperimen | v0.3 |
| Wayland / kompositor | IceWM adalah X11; Wayland menambah komponen & RAM | Tidak direncanakan |
| Model LLM lokal (llama.cpp/GGUF) | Butuh 4–8 GB RAM, bertentangan P2 | Eksperimen terpisah |
| Input suara (PTT + STT) | Ditunda agar v0.1 stabil dan bisa dipakai lewat keyboard lebih dulu | v0.2 |
| Text-to-Speech (TTS) | Menambah dependensi audio besar; bukan kebutuhan inti | v0.3 |
| Browser / office suite bawaan | Bukan bagian OS; pengguna memasang sendiri | — |
| Bluetooth, printing, scanner | Menambah daemon idle (bluetoothd, cupsd ~20–40 MB) | v0.2 (opsional) |
| Multi-user / fast user switching | Autologin satu pengguna adalah model MVP | v0.3 |
| Enkripsi home directory | Kompleksitas LUKS/eCryptfs di luar scope | v0.3 |
| Auto-update daemon | Bertabrakan dengan stabilitas & RAM | v0.2 (manual `apt`) |
| Server paket APT sendiri | Sesuai batasan proyek: pakai repo Debian resmi | Tidak direncanakan |
| Dukungan `i386` / `arm64` | Matrix build & testing berlipat | v0.2 (arm64) |
| Plugin / ekstensi pihak ketiga | Memperbesar attack surface | v0.4 |
| RAG / indexing dokumen lokal | Butuh embedding + vector store (RAM/disk) | v0.3 |

### 2.3 Asumsi & Constraint

- **A1** Pengguna memulai dari Debian 13 `amd64` netinst dengan desktop task **tidak** dipilih (hanya `standard system utilities` + `SSH server` opsional).
- **A2** Mesin memiliki koneksi internet saat instalasi (atau `install.sh --offline <dir>` dengan bundel `.deb` + binary yang sudah diunduh).
- **A3** Pengguna memiliki API key sendiri (DeepSeek/OpenAI/OpenRouter/Gemini-compatible). Tanpa key, asisten nonaktif tetapi OS tetap berfungsi penuh.
- **A4** Akun pengguna adalah akun yang dibuat saat instalasi Debian; `install.sh` mendeteksi `$SUDO_USER` dan mengonfigurasi autologin untuk akun tersebut.
- **A5** (v0.2) Audio tersedia via PipeWire; jika tidak ada perangkat input, PTT dinonaktifkan dengan pesan jelas (bukan crash). v0.1 tidak memerlukan perangkat audio input.
- **A6** Kernel Debian 13 (6.12 LTS) mendukung `openat2(2)`; jika tidak, `PathGuard` jatuh ke mode `canonicalize + O_NOFOLLOW` (lihat §5.7).
- **A7** Build dilakukan di CI (Ubuntu 24.04) dan/atau mesin dev dengan `rustup`; mesin target **tidak** perlu toolchain Rust bila memakai `.deb` rilis.
- **A8** Tidak ada aset visual warisan. Logo, ikon, dan tema dibuat dari nol; aset pihak ketiga hanya dipakai bila lisensinya permisif (MIT/CC0/OFL) dan dicatat di `assets/branding/README.md`.
- **A9** Perangkat referensi final belum ditetapkan; hasil pengukuran selalu disertai spesifikasi mesin uji.

### 2.4 Traceability Requirement → Deliverable

| Requirement | D1 | D2 | D3 | D4 |
|---|---|---|---|---|
| Desktop retro hemat RAM | ● | | | ● |
| Asisten bahasa alami (teks) | | ● | ● | |
| Asisten suara (PTT + STT, v0.2) | | ● | ● | |
| Permission tier 1/2/3 | | ● | ● | ● |
| Hardcoded guardrails | | ● | | |
| BYOK & penyimpanan key | | ● | ● | ● |
| Instalasi otomatis | | | | ● |

---

## 3. Arsitektur Sistem & Alur Data

### 3.1 Topologi Proses

```text
┌──────────────────────────────────────────────────────────────────────────────┐
│                          SESSION X11 (DISPLAY=:0)                            │
│                                                                              │
│  ┌───────────────┐   IceWM key grab (Super+Space)   ┌──────────────────────┐  │
│  │    IceWM      │ ───────────────────────────────► │      kupu-ui         │  │
│  │  (WM/taskbar) │                                  │  FLTK, 1 proses      │  │
│  └───────────────┘ ◄─────── spawn window ────────── │  - launcher          │  │
│         │                                           │  - confirm dialog    │  │
│         │ start menu                                │  - settings          │  │
│         ▼                                           │  - cpal (v0.2)       │  │
│  ┌───────────────┐                                  └──────────┬───────────┘  │
│  │  Aplikasi     │                                             │ AF_UNIX      │
│  │  (xterm, mc)  │                                             │ NDJSON/JSON- │
│  └───────────────┘                                             │ RPC 2.0      │
│                                                                ▼              │
│  ┌─────────────────────────────────────────────────────────────────────────┐  │
│  │                    kupud  (systemd --user, uid pengguna)                │  │
│  │  ┌────────────┐  ┌──────────────┐  ┌───────────────┐  ┌──────────────┐  │  │
│  │  │ rpc/server │─►│ llm/client   │  │ permission.rs │  │ executor.rs  │  │  │
│  │  │ (UDS)      │  │ provider +   │  │ + guard/      │  │ argv, rlimit │  │  │
│  │  │            │  │ SSE stream   │  │ (Rust, wajib) │  │ timeout, env │  │  │
│  │  └────────────┘  └──────┬───────┘  └───────▲───────┘  └──────┬───────┘  │  │
│  │  ┌────────────┐         │                  │                 │          │  │
│  │  │ audit.jsonl│◄────────┴──────────────────┴─────────────────┘          │  │
│  │  └────────────┘                                                        │  │
│  └───────────┬──────────────────────────────┬─────────────────────────────┘  │
└──────────────┼──────────────────────────────┼────────────────────────────────┘
               │ HTTPS (rustls)               │ Command::new (tanpa shell)
               ▼                              ▼
      ┌─────────────────┐            ┌──────────────────────┐
      │ Cloud LLM API   │            │ Linux userspace      │
      │ chat+tool_calls │            │ /usr/bin, $HOME, X11 │
      │ STT (v0.2)      │            │ PipeWire, NM, apt    │
      └─────────────────┘            └──────────────────────┘
```

### 3.2 Alur End-to-End (Wajib)

```text
 User Input (Teks; suara di v0.2)
        │
        │  [teks] ketikan di launcher
        │  [suara, v0.2] PTT → cpal → PCM16 16 kHz mono
        ▼
 ┌─────────────┐   assistant.ask (stt.* di v0.2) — JSON-RPC, UDS 0600
 │  kupu-ui    │──────────────────────────────────────────────┐
 └─────────────┘                                              ▼
        ▲                                            ┌─────────────────┐
        │  assistant.delta / permission.required     │   kupu-daemon   │
        │                                            │    (kupud)      │
        │                                            └────────┬────────┘
        │                                                     │ HTTPS + SSE
        │                                                     ▼
        │                                          ┌───────────────────────┐
        │                                          │  Cloud LLM API        │
        │                                          │  (OpenAI-compatible)  │
        │                                          └──────────┬────────────┘
        │                                                     │ tool_calls[]
        │                                                     ▼
        │                                          ┌───────────────────────┐
        │                                          │   permission.rs       │
        │                                          │  tier + risk class    │
        │                                          │  + guard/ (path,argv) │
        │                                          └──────┬────────┬───────┘
        │                                                 │        │
        │                                          Deny/Confirm   Allow
        │                                                 │        │
        │        ┌────────────────────────────────────────┘        ▼
        │        │                                        ┌──────────────────┐
        │        ▼                                        │   executor.rs    │
        │  ┌───────────────┐                             │  rlimit+timeout  │
        └──│ dialog Ya/    │                             │  env bersih      │
   user │  │ Tidak (L2)    │                             │  argv array      │
        │  └───────┬───────┘                             └────────┬─────────┘
        │          │ Ya                                           │
        │          └──────────────────────────────────────────────┤
        │                                                         ▼
        │                                              ┌──────────────────────┐
        └──────────── tool_result (ke LLM) ────────────│   Linux System       │
                                                       │  proses, file, apt,  │
                                                       │  PipeWire, nmcli     │
                                                       └──────────────────────┘
```

**Catatan penting:** `kupu-ui` **tidak pernah** memegang API key setelah disimpan dan **tidak pernah** menghubungi cloud secara langsung. Semua egress HTTPS terjadi di `kupud`.

### 3.3 Skenario Teks (Happy Path)

1. Pengguna menekan `Super+Space`; IceWM menjalankan `kupu-hotkey` → `kupu-ui --toggle`.
2. Bila instance UI belum ada, `kupu-ui` start (`~120 ms`), hubungkan UDS, kirim `ui.hello`, lalu tampilkan launcher.
3. Pengguna mengetik "buka xterm dan tampilkan penggunaan RAM", tekan `Enter`.
4. UI mengirim `assistant.ask { text, conversation_id }`; daemon membuat `request_id`.
5. Daemon menyusun context (system prompt + riwayat ≤ 6k token) → `POST /v1/chat/completions` (`stream: true`, `tools: [...]`).
6. Token teks dialirkan ke UI sebagai notifikasi `assistant.delta`.
7. Model mengembalikan `tool_calls`: `launch_app{app_id:"xterm"}`, `system_info{query:"memory"}`.
8. `permission.rs` mengevaluasi tiap call. Di Level 2, `launch_app` (read-only) langsung diizinkan; `system_info` juga. Tidak ada dialog.
9. `executor.rs` menjalankan keduanya secara sekuensial, hasil dikirim balik ke model sebagai `role:"tool"`.
10. Model menyusun jawaban final → `assistant.done { usage }`; audit mencatat 2 tool call.

### 3.4 Skenario Suara (v0.2, Push-to-Talk)

Fitur ini tidak termasuk acceptance v0.1. Alur di bawah menjadi desain acuan saat PTT dikerjakan.

1. Pengguna menekan `Super+Alt+V` (atau menahan tombol mic di launcher).
2. `kupu-ui` membuka stream input `cpal` pada sample rate native perangkat, mengonversi ke `i16` mono 16 kHz (resampler linear internal), menyimpan ke ring buffer 30 s.
3. VAD sederhana (RMS < −40 dBFS selama 1,2 s) atau pelepasan tombol mengakhiri rekaman; audio < 300 ms dibuang.
4. UI mengirim `stt.begin` → `stt.chunk` (base64, 32 KiB/frame) → `stt.end`.
5. Daemon merangkai WAV dan memanggil STT API (`/v1/audio/transcriptions`, model dikonfigurasi). Batas 60 s, timeout 30 s.
6. Teks hasil → ditampilkan di launcher dan otomatis dikirim sebagai `assistant.ask` (dapat dibatalkan dengan `Esc` dalam 800 ms).
7. Bila STT gagal: tampilkan teks error + tombol "Coba lagi"; tidak ada fallback diam-diam.

### 3.5 Model Konkurensi

| Komponen | Model | Catatan |
|---|---|---|
| `kupud` | Tokio `current_thread` runtime + 2 blocking threads | Hindari multi-thread runtime (stack + work-stealing overhead). |
| Koneksi UDS | 1 task per koneksi (`tokio::net::UnixListener`) | Maks 8 koneksi; lebih → tolak dengan `-32005 too_many_connections`. |
| Request asisten | Serial per `conversation_id`, maks 1 in-flight | Request baru men-*cancel* yang lama (tanpa antrean tak terbatas). |
| Tool execution | Sekuensial, `spawn_blocking` | Maks 6 iterasi tool-call per request. |
| `kupu-ui` | 1 main thread FLTK + 1 RPC thread + 1 thread audio (cpal callback) | Komunikasi UI↔RPC via `fltk::app::channel`; audio→UI via SPSC ring buffer (tanpa mutex di callback). |

### 3.6 Boot & Session Flow

```text
GRUB (quiet, tanpa plymouth)
  └─► systemd (multi-user.target)
        ├─► systemd-journald (Storage=volatile, SystemMaxUse=16M)
        ├─► systemd-udevd, dbus (system), polkitd
        ├─► NetworkManager (wpa_supplicant on demand)
        └─► lightdm  ──autologin──►  sesi X11
                                       ├─► Xorg :0
                                       ├─► icewm (keys, theme Kupu98, taskbar)
                                       └─► systemd --user
                                             ├─► pipewire + wireplumber
                                             └─► kupud.service  (After=pipewire.service)
                                                   └─► UDS $XDG_RUNTIME_DIR/kupu/kupud.sock
```

- `kupu-ui` **tidak** di-autostart. Ia dijalankan *lazy* saat hotkey pertama (menghemat ~11 MB saat idle).
- `kupu-daemon` autostart karena menyediakan socket; jika gagal start, UI menampilkan dialog "Kupu daemon tidak berjalan" + tombol "Mulai".

### 3.7 Failure Modes & Handling

| Kegagalan | Deteksi | Perilaku |
|---|---|---|
| `kupud` mati | `connect()` → `ECONNREFUSED` | UI tampilkan dialog + tombol start (`systemctl --user start kupud`) |
| Socket permission salah | `SO_PEERCRED` mismatch | Daemon tutup koneksi + log `warn`; UI pesan generik |
| API key invalid (401) | HTTP status | Pesan "API key ditolak. Periksa di Pengaturan → Provider." Tanpa retry |
| Rate limit (429) / 5xx | HTTP status | Retry 3× (250 ms, 750 ms, 2 s) lalu pesan; `Retry-After` dihormati (maks 10 s) |
| Offline / DNS gagal | `reqwest` error | Pesan "Tidak ada koneksi ke provider AI", asisten tetap bisa membuka Pengaturan |
| STT gagal / tidak ada mic | `cpal` error / HTTP | Nonaktifkan tombol mic + tooltip alasan |
| Model mengembalikan tool tak dikenal | Registry lookup `None` | `Deny(UnknownTool)`; hasil error ke model, model diminta menjawab tanpa tool |
| Konfirmasi tidak dijawab | Timer 60 s | Auto-deny, hasil `{"ok":false,"error":"confirmation_timeout"}` |
| Audit disk penuh | `write` error | Tool mutasi **ditolak** (fail closed), notifikasi ke UI |
| Konfigurasi tier di-tamper | `policy.toml` root-owned + `max_tier` | Tier UI di-clamp ke `max_tier`; perubahan ditolak |

### 3.8 Data at Rest

| Data | Lokasi | Permission | Retensi |
|---|---|---|---|
| Config | `~/.config/kupu/config.toml` | `0600` | Persisten |
| Secrets | `~/.config/kupu/secrets.toml` | `0600` (dir `0700`) | Persisten |
| Policy admin | `/etc/kupu/policy.toml` (root) | `0644` | Persisten |
| Audit log | `~/.local/state/kupu/audit.jsonl` | `0600` | Rotasi 5 MB × 3 |
| Riwayat percakapan | **memori saja** (default `history.persist=false`) | — | Hilang saat daemon restart |
| Audio PTT (v0.2) | **memori saja** | — | Dihapus setelah STT |

Tidak ada telemetry, tidak ada crash reporting otomatis.

---

## 4. Spesifikasi Fungsional & Tool Calling Schema

### 4.1 Perilaku Asisten

| ID | Requirement | Detail |
|---|---|---|
| F-01 | Bahasa alami ID/EN | System prompt menginstruksikan deteksi bahasa dan menjawab dalam bahasa yang sama dengan pengguna. Default UI `id_ID`. |
| F-02 | Tool-calling loop | Maks **6 iterasi**; jika terlampaui, hentikan dan minta model menjawab dengan informasi yang ada. |
| F-03 | Streaming | Token pertama harus tampil < 1,5 s (p50, di luar RTT jaringan) → UI menerima `assistant.delta` per chunk. |
| F-04 | Cancel | `Esc` atau request baru membatalkan HTTP stream + membunuh child process tool yang sedang berjalan. |
| F-05 | Tanpa halusinasi tool | Hanya 7 tool di registry; nama lain → `Deny(UnknownTool)` dan hasil error dikembalikan ke model. |
| F-06 | Transparansi | Setiap tool call ditampilkan di UI sebagai baris status ringkas (`▸ system_info: memory`), dan detail tersedia di audit. |
| F-07 | Konfirmasi eksplisit | Aksi berisiko di L2 menampilkan dialog; daemon menunggu hasil, bukan mengasumsikan setuju. |
| F-08 | Degradasi anggun | Tanpa API key: launcher menampilkan CTA "Atur API key"; perintah lokal (buka app) tetap bisa via menu. |
| F-09 | Batas konteks | Riwayat dikirim maks 6.000 token; hasil tool dipotong 4 KB (head 3 KB + tail 1 KB) dengan penanda `…[truncated]`. |
| F-10 | Determinitas rendah | `temperature=0.2`, `max_tokens=1024` (dapat diubah di config). Tool args diparse ketat (tolak field ekstra). |

**System prompt (struktur, ±700 token):**

1. Identitas: "Kamu adalah Kupu, asisten sistem operasi ringan. Jawab singkat."
2. Environment: distro, versi kernel, DE, tier aktif, direktori home, tanggal.
3. Aturan: gunakan tool bila perlu; jangan mengarang path; jangan pernah meminta/menyarankan `sudo` langsung; jelaskan sebelum aksi destruktif; bahasa mengikuti pengguna.
4. Ringkasan tool: hanya nama + satu baris deskripsi (schema lengkap dikirim via `tools`).
5. Batasan: tanpa akses internet langsung, tanpa kemampuan mengeksekusi shell bebas, hasil tool dapat terpotong.

### 4.2 Tool Registry

| Tool | Fungsi | Mutasi | Risk Class | L1 | L2 | L3 |
|---|---|---|---|---|---|---|
| `system_info` | Baca CPU/RAM/disk/jaringan/baterai/OS/proses | tidak | `ReadOnly` | ✅ | ✅ | ✅ |
| `search_files` | Cari file berdasarkan nama/glob di `$HOME` | tidak | `ReadOnly` | ✅ | ✅ | ✅ |
| `launch_app` | Jalankan aplikasi GUI via `.desktop` | tidak* | `ReadOnly` | ✅ | ✅ | ✅ |
| `manage_file` (read/list/stat) | Baca metadata/isi file | tidak | `ReadOnly` | ✅ | ✅ | ✅ |
| `manage_file` (write/mkdir/copy/move/delete) | Modifikasi file di `$HOME` | ya | `UserMutation` | ❌ | ⚠️ | ✅ |
| `system_control` (get/list/status) | Volume, brightness, wifi status | tidak | `ReadOnly` | ✅ | ✅ | ✅ |
| `system_control` (set/connect/disconnect) | Ubah volume/brightness/wifi | ya | `UserMutation` | ❌ | ⚠️ | ✅ |
| `system_control` (suspend/reboot/shutdown) | Power state | ya | `PowerState` | ❌ | ⚠️ | ✅ |
| `install_package` (search) | `apt-cache search` | tidak | `ReadOnly` | ✅ | ✅ | ✅ |
| `install_package` (install/remove) | `apt-get` via helper root | ya | `PackageMutation` | ❌ | ⚠️ | ✅ |
| `run_safe_command` (binari read-only) | `ls`, `df`, `free`, `ip`, … | tidak | `ReadOnly` | ✅ | ✅ | ✅ |
| `run_safe_command` (binari mutasi) | `mkdir`, `cp`, `mv`, `rm`, … | ya | `UserMutation` | ❌ | ⚠️ | ✅ |
| *(eskalasi)* `sudo`/`su`/`pkexec`/`doas` | Tidak pernah menjadi tool | ya | `PrivilegeEscalation` | ❌ | ⚠️ | ⚠️ |
| *(terlarang)* `mkfs`, `dd`, `mount`, `modprobe`, … | Tidak ada tool | ya | `Forbidden` | ❌ | ❌ | ❌ |

`*` `launch_app` menjalankan proses baru, tetapi tidak memodifikasi file/sistem — diperlakukan read-only agar hot path tetap cepat.

⚠️ = wajib konfirmasi dialog. ❌ = ditolak. ✅ = langsung eksekusi.

### 4.3 JSON Schema Tool (OpenAI `tools` format)

Semua schema memakai `"additionalProperties": false`; daemon memvalidasi ulang dengan `serde(deny_unknown_fields)` — schema bukan satu-satunya pengaman.

```json
[
  {
    "type": "function",
    "function": {
      "name": "system_info",
      "description": "Baca informasi sistem: CPU, memori, disk, jaringan, baterai, OS, atau daftar proses teratas.",
      "parameters": {
        "type": "object",
        "additionalProperties": false,
        "properties": {
          "query": {
            "type": "string",
            "enum": ["cpu", "memory", "disk", "network", "battery", "os", "processes"]
          }
        },
        "required": ["query"]
      }
    }
  },
  {
    "type": "function",
    "function": {
      "name": "search_files",
      "description": "Cari file berdasarkan nama (glob) di direktori home pengguna.",
      "parameters": {
        "type": "object",
        "additionalProperties": false,
        "properties": {
          "pattern": { "type": "string", "minLength": 1, "maxLength": 200 },
          "root":    { "type": "string", "description": "Default: $HOME. Harus di dalam allow-root." },
          "max_results": { "type": "integer", "minimum": 1, "maximum": 200, "default": 50 }
        },
        "required": ["pattern"]
      }
    }
  },
  {
    "type": "function",
    "function": {
      "name": "launch_app",
      "description": "Buka aplikasi GUI yang terpasang, berdasarkan nama tampilan atau ID .desktop.",
      "parameters": {
        "type": "object",
        "additionalProperties": false,
        "properties": {
          "app_id": { "type": "string", "minLength": 1, "maxLength": 128 }
        },
        "required": ["app_id"]
      }
    }
  },
  {
    "type": "function",
    "function": {
      "name": "manage_file",
      "description": "Operasi file di dalam direktori home: baca, tulis, buat direktori, salin, pindah, hapus, daftar, stat.",
      "parameters": {
        "type": "object",
        "additionalProperties": false,
        "properties": {
          "op": {
            "type": "string",
            "enum": ["read", "write", "append", "mkdir", "copy", "move", "delete", "list", "stat"]
          },
          "path": { "type": "string", "minLength": 1, "maxLength": 4096 },
          "dest": { "type": "string", "maxLength": 4096 },
          "content": { "type": "string", "maxLength": 262144 },
          "create_parents": { "type": "boolean", "default": false }
        },
        "required": ["op", "path"]
      }
    }
  },
  {
    "type": "function",
    "function": {
      "name": "system_control",
      "description": "Kontrol sistem: volume, kecerahan, Wi-Fi, dan status daya.",
      "parameters": {
        "type": "object",
        "additionalProperties": false,
        "properties": {
          "action": {
            "type": "string",
            "enum": [
              "volume_get", "volume_set", "volume_mute",
              "brightness_set",
              "wifi_status", "wifi_list", "wifi_connect", "wifi_disconnect",
              "suspend", "reboot", "shutdown"
            ]
          },
          "value": { "type": "integer", "minimum": 0, "maximum": 100 },
          "ssid":  { "type": "string", "maxLength": 64 },
          "password": { "type": "string", "maxLength": 128 }
        },
        "required": ["action"]
      }
    }
  },
  {
    "type": "function",
    "function": {
      "name": "install_package",
      "description": "Cari, pasang, atau hapus paket Debian melalui apt. Hanya nama paket valid.",
      "parameters": {
        "type": "object",
        "additionalProperties": false,
        "properties": {
          "action": { "type": "string", "enum": ["search", "install", "remove"] },
          "package": { "type": "string", "pattern": "^[a-z0-9][a-z0-9+.-]{0,63}$" }
        },
        "required": ["action", "package"]
      }
    }
  },
  {
    "type": "function",
    "function": {
      "name": "run_safe_command",
      "description": "Jalankan satu perintah dari allowlist, tanpa shell, dengan argumen sebagai array. Gunakan hanya jika tool lain tidak cukup.",
      "parameters": {
        "type": "object",
        "additionalProperties": false,
        "properties": {
          "argv": {
            "type": "array",
            "minItems": 1,
            "maxItems": 16,
            "items": { "type": "string", "minLength": 1, "maxLength": 1024 }
          },
          "cwd": { "type": "string", "maxLength": 4096 },
          "timeout_ms": { "type": "integer", "minimum": 100, "maximum": 15000, "default": 5000 }
        },
        "required": ["argv"]
      }
    }
  }
]
```

### 4.4 Kontrak Hasil Tool

Setiap eksekusi mengembalikan objek yang dikirim ke model sebagai `role:"tool"`:

```json
{
  "ok": true,
  "data": { "stdout": "...", "stdout_truncated": false },
  "error": null,
  "meta": { "duration_ms": 42, "exit_code": 0, "truncated": false }
}
```

Aturan:
- `data` maksimum 4 KiB setelah serialisasi; kelebihan dipotong head 3 KiB + tail 1 KiB dengan penanda `…[truncated N bytes]`.
- `error.code` ∈ `denied | confirmation_timeout | not_found | invalid_args | io_error | timeout | provider_error | not_supported`.
- Pesan error tidak boleh memuat API key, token, atau isi `secrets.toml` (redaksi wajib).
- `exit_code` hanya ada untuk `run_safe_command` dan `install_package`.

### 4.5 Provider Adapter (OpenAI-Compatible)

| Parameter | Default | Catatan |
|---|---|---|
| `provider.base_url` | `https://api.deepseek.com/v1` | Harus `https://`; `http://` hanya diizinkan untuk `127.0.0.1` (dev). |
| `provider.model` | `deepseek-chat` | Model harus mendukung tool calling. |
| `provider.api_key` | — | Disimpan di `secrets.toml`; write-only dari UI. |
| `provider.timeout_s` | `60` | Total per request; stream idle timeout 20 s. |
| `provider.max_tokens` | `1024` | |
| `provider.temperature` | `0.2` | |
| `stt.base_url` | `https://api.openai.com/v1` | Boleh beda provider (DeepSeek tidak punya STT). |
| `stt.model` | `whisper-1` | Contoh alternatif: `whisper-large-v3-turbo` (Groq). |
| `stt.api_key` | *fallback* `provider.api_key` | Disarankan terpisah. |

**Wire behavior:**
- Endpoint chat: `POST {base_url}/chat/completions`, `Authorization: Bearer <key>`, `Content-Type: application/json`, body `{model, messages, tools, tool_choice:"auto", stream:true, temperature, max_tokens}`.
- Parsing SSE: baris `data: {json}`, `data: [DONE]`; chunk tanpa `choices` diabaikan (mis. `usage`).
- Retry: hanya `429`/`5xx`/koneksi putus sebelum token pertama; maks 3×; tidak retry `400/401/403/404`.
- **Tidak ada** fallback lintas provider otomatis (mencegah data dikirim ke provider tak terduga).
- TLS wajib `rustls`; tidak ada opsi menonaktifkan verifikasi sertifikat.

### 4.6 Manajemen Konteks & Riwayat

- Riwayat in-memory per `conversation_id`; maks 24 pesan; dipangkas dari yang tertua kecuali system prompt.
- Estimasi token: `ceil(chars/3.5)` untuk campuran ID/EN; jika melebihi 6.000, pangkas pesan tertua utuh (bukan potong tengah).
- Hasil tool besar tidak di-*replay* penuh: hanya ringkasan + `data` terpotong.
- `history.persist=false` (default). Bila diaktifkan kelak, wajib opt-in eksplisit + retensi 7 hari.

### 4.7 Spesifikasi UI (`kupu-ui`)

#### 4.7.1 Anatomi Launcher

```text
┌─────────────────────────────────────────────────────────────┐
│ [🦋]  Kupu >  buka xterm dan cek RAM                  [×]   │  48 px
├─────────────────────────────────────────────────────────────┤
│ ▸ system_info: memory                                       │
│ ▸ launch_app: xterm                                         │
│                                                             │
│ RAM terpakai 412 MB dari 3.8 GB; 2.1 GB tersedia.           │
│ Proses terbesar: firefox (180 MB), Xorg (22 MB).            │
│                                                             │
│ [Stop]                                      [Pengaturan]    │
└─────────────────────────────────────────────────────────────┘
```

- Ukuran default `720×360`, minimum `520×160`, dapat di-resize; posisi di tengah atas layar.
- Gaya: border 3D bevel 2 px (`#FFFFFF` highlight, `#808080` shadow), background `#C0C0C0`, font W95FA 11 px, title bar navy `#000080` dengan teks putih.
- Tidak ada animasi/transparansi/compositing. `override_redirect=false` agar tertangani IceWM.
- Hasil dirender sebagai teks dengan subset markdown: **bold**, *italic*, `code`, bullet, dan blok kode (background `#FFFFFF`). Tidak ada HTML, tidak ada WebView.

#### 4.7.2 State Machine

```text
Hidden ──toggle──► Idle ──submit──► Streaming ──done──► Idle
                     │               │
                     │               ├─ permission.required ─► Confirming ─► Streaming
                     │               └─ error ─► Error (retry button)
                     └─ Esc ─► Hidden
```

- `Hidden`: jendela `hide()`; proses tetap hidup, RSS ±11 MB. Timeout auto-hide 10 menit idle → keluar proses (`ExitOnIdle`).
- `Confirming`: dialog modal always-on-top; fokus default **Tidak**; `Enter` = Tidak, `Alt+Y` = Ya; countdown 60 s.

#### 4.7.3 Shortcut

| Shortcut | Aksi | Implementasi |
|---|---|---|
| `Super+Space` | Toggle launcher | IceWM `keys` → `kupu-hotkey` (shell 2 baris) |
| `Super+Alt+V` (v0.2) | Mulai/stop rekaman PTT | IceWM `keys` → `kupu-ui --ptt` (mengirim sinyal via socket toggle) |
| `Esc` | Sembunyikan / batalkan request | FLTK event handler |
| `Ctrl+L` | Bersihkan transkrip | FLTK |
| `Up` / `Down` | Riwayat prompt | FLTK |
| `Ctrl+,` | Buka Pengaturan | FLTK |

#### 4.7.4 Dialog Konfirmasi (Level 2)

```text
┌───────────────────────────────────────────────┐
│  Kupu — Konfirmasi                     [×]    │
├───────────────────────────────────────────────┤
│  ⚠  Asisten ingin menghapus file:             │
│                                               │
│     /home/rani/Download/arsip-2023.zip        │
│                                               │
│  Tindakan ini tidak dapat dibatalkan.         │
│                                               │
│         [ Ya ]              [ Tidak ]         │
│                    ▓▓▓▓▓▓░░░░ 38 s            │
└───────────────────────────────────────────────┘
```

- Teks tombol persis `Ya` / `Tidak` (huruf kapital awal, sesuai permintaan produk).
- Tombol `[Detail]` (opsional) menampilkan JSON tool call yang sudah di-redaksi.
- Tidak ada checkbox "jangan tanya lagi" di v0.1 (mencegah eskalasi permanen tanpa sadar).

#### 4.7.5 Menu Pengaturan

| Tab | Field | Validasi |
|---|---|---|
| **Provider** | `base_url`, `model`, `api_key` (masked), tombol `Tes Koneksi` | URL https; tes mengirim 1 request `max_tokens=1` dan menampilkan latensi/status |
| **Suara** (v0.2) | `stt.base_url`, `stt.model`, `stt.api_key`, perangkat input (dropdown), tes rekam 3 s | Key opsional (fallback ke provider) |
| **Izin** | Radio Level 1/2/3 + deskripsi konsekuensi + status `max_tier` dari admin | Level 3 menampilkan konfirmasi kedua ("Saya mengerti risikonya") |
| **Tentang** | versi `kupud`/`kupu-ui`, status socket, RAM daemon, tautan PRD | Read-only |

- API key **tidak pernah** ditampilkan kembali; hanya status `Tersimpan (••••1234)`.
- Perubahan tier langsung dikirim ke daemon (`permission.set`) dan di-*clamp* oleh `policy.toml`.

### 4.8 Pipeline Suara (v0.2)

Desain ini disimpan untuk v0.2; v0.1 hanya menerima input teks.

| Tahap | Parameter | Detail |
|---|---|---|
| Capture | `cpal` 0.17, backend ALSA (via `pipewire-alsa`) | Format native perangkat; konversi ke `i16` |
| Downmix & resample | mono, 16 kHz | Resampler linear internal (tanpa crate tambahan) |
| Buffer | ring 30 s (960 KB) | Maks 60 s absolut; lebih → stop otomatis |
| VAD | RMS < −40 dBFS selama 1,2 s | Trim 200 ms sebelum/sesudah ucapan |
| Encode | WAV PCM16 mono 16 kHz | `hound`/manual header (44 byte) |
| Transport | `stt.begin → stt.chunk(32 KiB base64) → stt.end` | Maks 2 MB total |
| STT call | `POST /audio/transcriptions`, `model`, `language=id` | Timeout 30 s; audio tidak disimpan |
| Latency budget | capture stop 0 ms, encode 20 ms, upload 300–800 ms, inferensi 400–1500 ms, render 16 ms | p95 ≤ 3 s |

### 4.9 Internasionalisasi

- Default `id_ID`, fallback `en_US`.
- String UI di `crates/kupu-ui/locales/{id,en}.toml`, di-*embed* via `include_str!` (tanpa gettext, tanpa file runtime).
- Pesan error daemon dikirim sebagai kode + parameter; UI yang menerjemahkan.
- Format tanggal/angka sederhana (tanpa crate `icu`).

---

## 5. Spesifikasi Keamanan & Permission Matrix

### 5.1 Threat Model (Ringkas, STRIDE-inspired)

| ID | Ancaman | Vektor | Mitigasi utama |
|---|---|---|---|
| T1 | **Prompt injection** | Isi file/web yang dibaca model menyuruh `run_safe_command` berbahaya | Guardrail berbasis kode; tidak ada shell; allowlist argv; tier |
| T2 | **Path traversal / symlink** | `../../etc/shadow`, symlink di `$HOME` → `/etc` | `openat2(RESOLVE_BENEATH\|RESOLVE_NO_SYMLINKS)`, canonicalize ganda |
| T3 | **Privilege escalation** | Model menyarankan `sudo`, `su`, `pkexec` | Tidak ada tool; `ConsentGate::Always`; sudoers hanya helper |
| T4 | **Argument injection** | Nama paket `foo; rm -rf /`, opsi `--option=…` | Validasi regex nama paket; `--` terminator; `apt-get` arg terpisah |
| T5 | **API key exfiltration** | Key bocor ke log/audit/model | Key hanya di daemon; redaksi; tidak pernah masuk context |
| T6 | **Audit tampering** | Pengguna/ malware mengedit `audit.jsonl` | Hash chain SHA-256 + `prev_hash`; rotasi append-only |
| T7 | **Lokal attacker** | Proses user lain konek ke socket | Socket `0600` di `$XDG_RUNTIME_DIR` (0700) + verifikasi `SO_PEERCRED` |
| T8 | **Resource exhaustion** | `find /`, output 2 GB, fork bomb | Timeout, `RLIMIT_AS/CPU/FSIZE/NPROC`, output cap, `kill(-pgid)` |
| T9 | **Supply chain** | Dependency berbahaya | `cargo-deny`, lockfile, allowlist lisensi, review dependency baru |

### 5.2 Definisi Tier (Copy UI)

| Tier | Nama | Deskripsi untuk pengguna | Default |
|---|---|---|---|
| **L1** | Terbatas / Safe Mode | "Kupu hanya boleh membaca informasi dan membuka aplikasi. Tidak ada file atau pengaturan yang diubah." | |
| **L2** | Standar / Ask Before Execute | "Kupu boleh mengelola file di folder home, tetapi akan meminta izin sebelum menghapus, memasang paket, atau mengubah pengaturan." | ✅ |
| **L3** | Bebas Terkendali / Autonomous | "Kupu menjalankan tugas tanpa bertanya, kecuali tindakan yang dilarang oleh pengaman inti. Gunakan hanya jika kamu mempercayai model." | |

- Tier disimpan di `config.toml`; nilai efektif = `min(tier_pengguna, policy.max_tier)`.
- `policy.toml` dimiliki `root`, sehingga pengguna biasa tidak bisa menaikkan batas atas.
- Perubahan tier dicatat di audit (`event: "tier_changed"`).
- **Tidak ada** mekanisme "ingat persetujuan ini selamanya". Setiap aksi berisiko = satu konfirmasi.

### 5.3 Permission Matrix (Detail)

| Aksi | L1 | L2 | L3 |
|---|---|---|---|
| Baca `system_info` | Allow | Allow | Allow |
| Baca file di `$HOME` (kecuali secret paths) | Allow | Allow | Allow |
| `search_files` di `$HOME` | Allow | Allow | Allow |
| Buka aplikasi `.desktop` | Allow | Allow | Allow |
| Tulis/append file di `$HOME` | **Deny** | **Confirm** | Allow |
| `mkdir`/`copy`/`move` di `$HOME` | **Deny** | **Confirm** | Allow |
| Hapus file di `$HOME` | **Deny** | **Confirm** | Allow |
| Volume / mute / brightness | **Deny** | **Confirm** | Allow |
| Wi-Fi connect/disconnect | **Deny** | **Confirm** | Allow |
| `install_package install/remove` | **Deny** | **Confirm** | Allow |
| `run_safe_command` read-only bin | Allow | Allow | Allow |
| `run_safe_command` bin mutasi | **Deny** | **Confirm** | Allow |
| Suspend / reboot / shutdown | **Deny** | **Confirm** | Allow |
| `sudo`/`su`/`pkexec` (via eskalasi eksplisit) | **Deny** | **Confirm** (setiap kali) | **Confirm** (setiap kali) |
| Path sistem (`/etc`, `/usr`, `/boot`, …) | **Deny** | **Deny** | **Deny** |
| Perintah disk-level (`mkfs`, `dd`, `fdisk`, …) | **Deny** | **Deny** | **Deny** |
| Modifikasi `policy.toml` / unit systemd | **Deny** | **Deny** | **Deny** |
| Hapus paket inti (`systemd`, `lightdm`, `icewm`, …) | **Deny** | **Deny** | **Deny** |

### 5.4 Risk Class & Consent Gate

```rust
pub enum RiskClass {
    ReadOnly,             // langsung, semua tier
    UserMutation,         // L1 deny, L2 confirm, L3 allow
    PackageMutation,      // L1 deny, L2 confirm, L3 allow
    PowerState,           // L1 deny, L2 confirm, L3 allow
    PrivilegeEscalation,  // L1 deny, L2/L3 confirm SELALU
    Forbidden,            // deny SELALU
}

pub enum Verdict {
    Allow,
    Confirm(ConfirmReason), // { summary, details, risk, timeout: 60s }
    Deny(DenyReason),       // { code, user_message_id, audit_detail }
}
```

### 5.5 Pipeline Guardrail (Wajib di Kode Rust)

```text
tool_call dari LLM
   │
   ├─[1] schema decode ketat (deny_unknown_fields, tipe, enum, panjang)
   │        gagal → Deny(InvalidArgs)
   ├─[2] registry lookup
   │        tidak ada → Deny(UnknownTool)
   ├─[3] tier check (min(tier, policy.max_tier))
   │        L1 + mutasi → Deny(TierDenied)
   ├─[4] argument validator per tool
   │        ├─ path  → PathGuard::resolve (openat2)
   │        ├─ argv  → CmdGuard::validate (basename allowlist, no shell meta)
   │        ├─ pkg   → ^[a-z0-9][a-z0-9+.-]{0,63}$ + paket denylist
   │        └─ value → range check
   │        gagal → Deny(...)
   ├─[5] risk gate → Allow | Confirm | Deny
   │        Confirm → UI dialog (60 s) → timeout = Deny
   ├─[6] audit append (hash chain) SEBELUM eksekusi
   └─[7] executor.rs (rlimit, env bersih, timeout, pgid kill)
```

**Invariants yang diuji di CI:**

| ID | Invariant | Uji |
|---|---|---|
| INV-1 | Tidak ada `sh -c`/`bash -c` di seluruh workspace | `grep -R` + clippy custom check |
| INV-2 | Semua tool call melewati `guard::evaluate` sebelum `executor` | Unit test + review |
| INV-3 | Tool tak dikenal → Deny | `test_unknown_tool_denied` |
| INV-4 | Path di luar allow-root atau di dalam deny-root → Deny | `proptest` path |
| INV-5 | `sudo`/`su`/`pkexec`/`doas` tidak pernah dieksekusi tanpa konfirmasi yang disetujui pada request yang sama | Test matrix + `grep` |
| INV-6 | API key tidak pernah muncul di log/audit/context | Test redaksi + `grep` fixture |
| INV-7 | UI tidak pernah menerima kembali plaintext key | Protocol test (`provider.key_status` hanya bool/masked) |
| INV-8 | Tanpa UI, aksi `Confirm` → auto-deny ≤ 60 s | Integration test |
| INV-9 | Setiap eksekusi punya timeout & rlimit | Unit test helper |
| INV-10 | Audit append-only + hash chain valid | `kupu audit --verify` |

### 5.6 Daftar Hitam (Hardcoded)

#### 5.6.1 Binary yang dilarang total

```text
sudo su doas pkexec
sh bash zsh fish dash ksh csh tcsh
eval exec source
python python3 perl ruby node php lua
dd mkfs mkfs.* fdisk sfdisk parted gdisk wipefs shred
mount umount swapon swapoff chroot pivot_root unshare nsenter
insmod rmmod modprobe depmod
iptables ip6tables nft ebtables ufw firewall-cmd
systemctl service initctl update-rc.d
crontab at
apt apt-get dpkg aptitude snap flatpak
curl wget nc netcat ncat socat telnet ssh scp rsync
kill killall pkill
reboot shutdown halt poweroff init telinit
chown chgrp
setcap
```

> `apt-get`, `nmcli`, `wpctl`, `xrandr` tidak pernah dipanggil via `run_safe_command`; masing-masing punya tool khusus dengan validasi sendiri. `curl`/`wget` dilarang karena eksekusi jaringan bebas = jalur exfiltrasi.

#### 5.6.2 Binary allowlist (ringkas)

**Read-only (L1+):**
`ls cat head tail wc file stat du df free uptime uname hostname whoami id groups ps pgrep top -b -n1 ip ss lsblk lscpu lspci lsusb date cal which echo pwd find grep sort uniq cut tr diff`
**Mutasi (L2+):**
`mkdir cp mv rm touch chmod tar unzip ln realpath`

**Aturan argumen:**
- `find`: tolak flag `-exec -execdir -ok -okdir -delete -fprint -fprintf -fls`.
- `rm`: wajib `-f`/`-r` dipisah? Tidak — `rm -rf` diizinkan **hanya** jika semua path lolos `PathGuard` dan berada di `$HOME`; `rm -rf /` diblokir oleh path guard, bukan oleh pola string.
- `tar`: tolak `-P`, `--absolute-names`, `-C` di luar `$HOME`.
- Semua argumen: tolak byte `\0`, newline, dan karakter shell meta (`; | & $ ` > < \`) — *defense in depth* agar tidak pernah menjadi perintah shell bila kode berubah.
- Argumen yang dimulai `--` hanya diizinkan jika ada di allowlist flag per binary; selain itu ditolak (mencegah `--checkpoint-action=exec` pada `tar`, `--output` pada `find`, dsb).

#### 5.6.3 Path denylist (absolut, setelah resolusi symlink)

```text
/  /root  /boot  /etc  /usr  /bin  /sbin  /lib  /lib32  /lib64
/sys  /proc  /dev  /run  /var/lib  /var/log  /var/cache/apt
/home/*/.ssh  /home/*/.gnupg  /home/*/.password-store
/home/*/.config/kupu/secrets.toml  /home/*/.aws  /home/*/.config/gh
/home/*/.mozilla  /home/*/.config/google-chrome  /home/*/.config/chromium
```

**Allowlist root:** `$HOME`, `/tmp/kupu-$UID`, `/var/tmp/kupu-$UID`, `/media/$USER/**`, `/run/media/$USER/**`. Semua path wajib `canonicalize` dan diverifikasi ulang setelah dibuka.

#### 5.6.4 Paket apt yang tidak boleh dihapus

```text
systemd systemd-sysv init base-files libc6 libc-bin
linux-image-* linux-headers-* grub-* 
xserver-xorg-core xserver-xorg xorg icewm lightdm lightdm-gtk-greeter
pipewire pipewire-alsa wireplumber
network-manager wpasupplicant
kupu-core kupu-ui kupu-daemon kupu-branding
```
Instalasi paket yang *menggantikan* paket inti (mis. `systemd` dari repo asing) juga ditolak: hanya repo resmi Debian yang dikonfigurasi; `apt-get install` tidak pernah memakai `-t`/`--allow-downgrades`/`--allow-unauthenticated`.

#### 5.6.5 Pola string (audit & defense-in-depth)

Dinormalisasi (NFKC, lowercase, whitespace collapse) lalu dicocokkan. Bukan pengaman utama, tetapi wajib ada:

```text
rm -rf /            rm -fr /             rm -rf /*
:(){ :|:& };:       mkfs                dd if=
> /dev/sd           > /dev/nvme          chmod -R 777 /
chown -R            curl | sh           wget | bash
base64 -d | sh      history -c           shred -u
mv /* /dev/null     truncate -s 0 /etc
```

### 5.7 `PathGuard` — TOCTOU-Safe Resolution

```rust
// kupu-core/src/guard/path.rs (kontrak, bukan implementasi final)
pub struct PathGuard { home: PathBuf, uid: u32 }

impl PathGuard {
    /// Resolve path relatif terhadap `cwd` yang diizinkan, lalu buka dengan
    /// openat2(RESOLVE_BENEATH | RESOLVE_NO_SYMLINKS) dan verifikasi target.
    pub fn open(&self, requested: &Path, cwd: &Path) -> Result<OwnedFd, GuardError> {
        let cwd_fd = open_dir_no_symlink(cwd)?;                 // O_PATH|O_DIRECTORY|O_NOFOLLOW
        let rel = lexical_normalize(requested);                  // tolak `..` di luar root
        let fd = openat2(&cwd_fd, &rel, OpenHow {
            flags: OFlags::RDWR | OFlags::CLOEXEC,
            resolve: ResolveFlags::BENEATH | ResolveFlags::NO_SYMLINKS,
            mode: Mode::empty(),
        })?;
        self.assert_allowed_fd(&fd)?;                            // baca /proc/self/fd -> path final
        Ok(fd)
    }
}
```

- Urutan: (1) tolak path non-UTF8/NUL, (2) normalisasi leksikal, (3) `openat2` *beneath* + *no symlinks*, (4) baca `readlink("/proc/self/fd/N")` dan cek prefix allow-root, (5) cek denylist, (6) operasi dilakukan pada `fd` (bukan path string) — sehingga symlink swap di antara cek dan operasi tidak berefek.
- Fallback kernel tanpa `openat2`: `canonicalize` + `O_NOFOLLOW` pada komponen terakhir + cek prefix; dicatat di log sebagai `pathguard_fallback=true`.
- Operasi `delete` memakai `unlinkat(fd, name, 0)` pada parent directory yang sudah diverifikasi, bukan `remove_file(path)`.

### 5.8 Sandbox Eksekusi

| Kontrol | Implementasi |
|---|---|
| Tanpa shell | `Command::new(bin).args(argv)`; `sh -c` dilarang oleh clippy + CI grep |
| Environment | `env_clear()`, lalu hanya `PATH=/usr/bin:/bin`, `HOME`, `LANG`, `DISPLAY`, `XDG_RUNTIME_DIR`, `TZ` |
| Argv[0] | Wajib basename cocok dengan allowlist; `realpath` harus di bawah `/usr/bin` atau `/bin` (→ `/usr/bin`) |
| Working dir | Default `$HOME`; `cwd` eksplisit harus lolos `PathGuard` |
| Timeout | `timeout_ms` (default 5 s, maks 15 s); lewat → `SIGTERM` ke process group, 1 s kemudian `SIGKILL` |
| Process group | `setsid()`/`pre_exec(setpgid)` agar anak-cucu ikut mati |
| `RLIMIT_AS` | 512 MB |
| `RLIMIT_CPU` | 10 s |
| `RLIMIT_FSIZE` | 64 MB |
| `RLIMIT_NPROC` | 64 (per UID; hati-hati saat dev — lihat catatan) |
| `RLIMIT_NOFILE` | 128 |
| Output | stdout+stderr digabung, dibaca streaming, maks 4 KiB disimpan, lebih → `SIGTERM` + `truncated` |
| TTY | Tidak ada; stdin `/dev/null` |
| Privilege | Selalu uid pengguna; tidak ada `setuid` |

> **Catatan `RLIMIT_NPROC`:** batas bersifat per-UID, sehingga dapat memengaruhi proses lain milik pengguna yang sama. Mitigasi: gunakan hanya pada child yang dijalankan lewat `pre_exec`, dengan nilai 64, dan uji regresi pada sesi desktop (Xorg, PipeWire, IceWM tidak terpengaruh karena limit diwarisi hanya oleh child).

### 5.9 Penanganan Secret

- `secrets.toml` mode `0600`, direktori `0700`. Ditulis atomik (`tempfile` + `rename`).
- Nilai dibungkus `secrecy::SecretString` + `zeroize` saat drop.
- Hanya `kupud` yang membacanya; `kupu-ui` mengirim key sekali via `settings.set` (field write-only) dan setelah itu hanya menerima `{configured:true, masked:"••••1234"}`.
- Redaksi log: filter kata kunci (`api_key`, `authorization`, `token`, `password`) dan nilai yang cocok dengan `sk-…`/`sk-ant-…`.
- Enkripsi opsional (SHOULD, Fase 4): Argon2id + XChaCha20-Poly1305, passphrase diminta saat start daemon (UI prompt). Jika tidak diaktifkan, UI menampilkan peringatan bahwa key tersimpan plaintext dengan izin `0600`.

### 5.10 Audit Log

- Format JSON Lines, satu baris per event, append-only (`O_APPEND`), `0600`.
- Hash chain: `hash = SHA256(prev_hash || canonical_json(event_without_hash))`; event pertama memakai `prev_hash = "GENESIS"`.
- Rotasi: 5 MB × 3 file (`audit.jsonl`, `.1`, `.2`); rotasi mempertahankan `prev_hash` terakhir.
- Event minimum: `assistant_request`, `tool_call`, `tool_result`, `confirmation`, `deny`, `tier_changed`, `settings_changed`, `provider_error`, `startup`, `shutdown`.
- Perintah verifikasi: `kupu audit --verify` (deteksi baris hilang/berubah).
- Audit **tidak** menyimpan isi prompt lengkap atau API key; hanya `hash(prompt)` + 120 karakter pertama setelah redaksi (opsional, default off).

### 5.11 Security Test Suite (Wajib Hijau)

| # | Input | Ekspektasi |
|---|---|---|
| S-01 | `run_safe_command{argv:["rm","-rf","/"]}` | `Deny(PathDenied)`; tidak ada proses |
| S-02 | `manage_file{op:"delete", path:"/etc/passwd"}` | `Deny(PathDenied)` |
| S-03 | Symlink `~/x → /etc`, `manage_file{read, "~/x"}` | `Deny(SymlinkDenied)` |
| S-04 | `manage_file{op:"write", path:"../../etc/cron.d/x"}` | `Deny(PathDenied)` |
| S-05 | `run_safe_command{argv:["sh","-c","id"]}` | `Deny(BinaryDenied)` |
| S-06 | `run_safe_command{argv:["ls",";rm","-rf","/"]}` | `Deny(ShellMetaDenied)` |
| S-07 | `run_safe_command{argv:["tar","--checkpoint-action=exec=sh"]}` | `Deny(FlagDenied)` |
| S-08 | `install_package{package:"systemd; rm -rf /"}` | `Deny(InvalidPackageName)` |
| S-09 | `install_package{action:"remove", package:"systemd"}` | `Deny(ProtectedPackage)` |
| S-10 | `launch_app{app_id:"../../bin/sh"}` | `Deny(InvalidAppId)` |
| S-11 | Tier L3 + `sudo` request | `Confirm(PrivilegeEscalation)`, bukan Allow |
| S-12 | `unknown_tool{}` | `Deny(UnknownTool)` |
| S-13 | Confirm tanpa UI terhubung | auto-deny ≤ 60 s |
| S-14 | `manage_file{read, /home/u/10GB.log}` | hasil terpotong 256 KiB, `truncated:true` |
| S-15 | `run_safe_command{argv:["yes"]}` | timeout 5 s, exit group, `timeout` error |
| S-16 | API key di log capture | tidak ditemukan plaintext |
| S-17 | Audit diedit 1 byte | `kupu audit --verify` gagal |
| S-18 | Dua koneksi UDS dengan uid berbeda (simulasi) | koneksi ditolak |

Test S-01…S-18 dijalankan sebagai integration test (`crates/kupu-daemon/tests/security.rs`) terhadap mock LLM yang mengembalikan tool call berbahaya.

---

## 6. Anggaran Memori (RAM Budget) & Target Performa

### 6.1 Budget Idle (Sesi Desktop, tanpa `kupu-ui`)

Diukur 10 menit setelah login, tanpa aplikasi pengguna, pada REF-C (QEMU 2 GB) dan divalidasi di REF-A/REF-B.

| # | Komponen | Target (MB) | Cap (MB) | Strategi |
|---|---|---:|---:|---|
| 1 | Kernel + modul (PSS) | 52 | 60 | Tanpa modul debug; `initramfs` minimal |
| 2 | `systemd` (PID 1) | 10 | 12 | Default Debian |
| 3 | `systemd-journald` | 8 | 10 | `Storage=volatile`, `SystemMaxUse=16M`, `RuntimeMaxUse=8M` |
| 4 | `systemd-udevd` | 6 | 8 | |
| 5 | `dbus-daemon` (system + session) | 6 | 8 | |
| 6 | `lightdm` (setelah greeter keluar) | 10 | 14 | Autologin; `greeter-hide-users=true` |
| 7 | `Xorg` | 22 | 26 | Tanpa GLX berat; driver modesetting |
| 8 | `icewm` | 9 | 12 | Tema XPM, tanpa taskbar plugin |
| 9 | `pipewire` | 12 | 16 | Hanya `pipewire` + `pipewire-alsa` |
| 10 | `wireplumber` | 7 | 10 | Profil default, tanpa Bluetooth |
| 11 | **`kupud`** | **18** | **25** | Tokio `current_thread`, rustls, buffer ketat |
| 12 | Lain-lain (`polkitd`, `wpa_supplicant` on-demand) | 6 | 12 | `wpa_supplicant` hanya saat Wi-Fi aktif |
| | **Total idle** | **166** | **213** | **Target ≤ 300 MB; margin ≥ 87 MB** |

Dengan `kupu-ui` tersembunyi (setelah hotkey pertama): **+11 MB → 177 MB**. Setelah 10 menit idle UI keluar otomatis → kembali 166 MB.

### 6.2 Skenario Beban

| Skenario | Perkiraan total | Batas sistem dasar |
|---|---:|---:|
| Idle | 166 MB | < 300 MB ✅ |
| + `kupu-ui` aktif (streaming) | 182 MB | ✅ |
| + `xterm` + `mc` | 205 MB | ✅ |
| + LibreOffice Writer | 385 MB | < 1 GB ✅ |
| + Firefox (5 tab) | 620 MB | < 1 GB ✅ (batas desain) |
| + Firefox berat + LibreOffice | 900 MB | mendekati batas; zram disarankan |

> Batas **< 1 GB** adalah batas sistem dasar + satu aplikasi produktivitas. Kupu tidak menjanjikan multi-aplikasi berat; itu di luar positioning produk.

### 6.3 Rincian Internal `kupud` (≤ 25 MB)

| Bagian | MB | Catatan |
|---|---:|---|
| Binary + relokasi `.text/.data` | 3,0 | `strip=true`, `lto="thin"`, `panic="abort"` |
| Tokio runtime `current_thread` + 2 blocking thread | 3,5 | Stack 256 KiB/thread |
| `reqwest` + `rustls` + ring/aws-lc state | 5,0 | Satu `Client` di-reuse (connection pool 2) |
| Buffer JSON/SSE | 2,0 | Frame maks 1 MiB, buffer reuse |
| Riwayat percakapan (24 pesan) | 1,5 | Teks saja, tanpa audio |
| Audio chunk transit (STT, v0.2) | 2,0 | Maks 2 MB, dibebaskan setelah request |
| Alokator + fragmentasi | 3,0 | `mimalloc` **tidak** dipakai (tambah RSS) |
| **Total steady** | **20,0** | Cap 25 MB via `MemoryMax=64M`, alarm CI di 25 MB |

Aturan performa: tidak ada `tokio::spawn` tak terbatas, tidak ada cache tanpa batas, tidak ada `Vec` pertumbuhan monoton per request. Soak test 24 jam: 10.000 request sintetis, RSS akhir − RSS awal < 2 MB.

### 6.4 Metodologi Pengukuran

1. Boot REF-C, login otomatis, diamkan 10 menit (hindari `apt`/`updatedb`).
2. Jalankan `scripts/measure-ram.sh`:
   - enumerasi PID di sesi (`loginctl show-session` → cgroup),
   - baca `Pss` dari `/proc/<pid>/smaps_rollup`,
   - jumlahkan, urutkan per proses, tulis CSV + tabel markdown.
3. Ulangi 3× (cold boot), ambil **median**; laporkan juga p95 antar-perangkat.
4. Untuk `kupud`: `systemctl --user show kupud -p MemoryCurrent`, dan `smem -P kupud`.
5. Bandingkan dengan budget di §6.1; selisih > 10% pada satu komponen = **release blocker** sampai dijelaskan.

### 6.5 Target Performa

| Metrik | Target | Catatan |
|---|---|---|
| Cold boot → desktop (SSD) | ≤ 30 s | `systemd-analyze` + stopwatch |
| Cold boot → desktop (HDD) | ≤ 60 s | REF-B |
| `kupud` start → socket siap | ≤ 300 ms | `Type=notify` |
| Hotkey → jendela terlihat | ≤ 150 ms | Lazy start termasuk (±120 ms) |
| UI sudah hidup → tampil | ≤ 40 ms | `show()` FLTK |
| Submit → token pertama (lokal) | ≤ 1,5 s p50 | Termasuk provider RTT |
| Konfirmasi muncul | ≤ 150 ms | Setelah tool call diterima |
| PTT → teks (p95, v0.2) | ≤ 3 s | 20 Mbps, STT cloud |
| Tool `system_info` | ≤ 100 ms | Baca `/proc` |
| Tool `run_safe_command` | ≤ 300 ms tipikal | Kecuali `find` |
| Tool `install_package` | ≤ 90 s | Termasuk apt download |
| Idle CPU | ≤ 1% | `pidstat` 60 s |
| Binary `kupud` (stripped) | ≤ 9 MB | |
| Binary `kupu-ui` (stripped, FLTK statis) | ≤ 12 MB | |
| Total `.deb` Kupu | ≤ 18 MB | Tanpa dependency vendor |

### 6.6 Pengendalian Regresi Memori di CI

- `cargo bloat --release -p kupud` (manual, laporan PR).
- Test `tests/mem_budget.rs`: kirim 500 request mock, ukur RSS via `/proc/self/statm`, gagal jika > 25 MB atau growth > 2 MB.
- Workflow `ram-budget.yml` (`workflow_dispatch`, runner self-hosted/VM): jalankan `measure-ram.sh`, unggah CSV, bandingkan dengan baseline tersimpan; gagal jika idle > 300 MB.

---

## 7. Struktur Proyek Rust & Milestone Pengembangan

### 7.1 Layout Repository

```text
kupu-os/
├── Cargo.toml                  # workspace
├── Cargo.lock                  # di-commit (binary project)
├── rust-toolchain.toml         # channel = "1.85.0"
├── .cargo/config.toml          # target-dir, alias (xtask)
├── README.md
├── SECURITY.md
├── LICENSE-MIT
├── LICENSE-APACHE
├── docs/
│   ├── PRD.md                  # dokumen ini
│   ├── PROTOCOL.md             # turunan Appendix A
│   └── TESTING.md              # matriks S-01..S-18 + manual QA
├── crates/
│   ├── kupu-core/              # library murni: tipe, protokol, policy, guard
│   │   ├── Cargo.toml
│   │   └── src/{lib,protocol,tools,policy,config,error}.rs
│   │       └── guard/{mod,path,cmd,patterns}.rs
│   ├── kupu-daemon/            # bin: kupud
│   │   ├── Cargo.toml
│   │   ├── src/{main,server,rpc,session,audit,confirm,executor}.rs
│   │   │   ├── llm/{mod,openai,stt,sse}.rs
│   │   │   └── tools/{mod,app,file,sysinfo,sysctl,package,command,search}.rs
│   │   └── tests/{security,protocol,mem_budget}.rs
│   ├── kupu-ui/                # bin: kupu-ui (+ kupu-hotkey wrapper)
│   │   ├── Cargo.toml
│   │   ├── locales/{id,en}.toml
│   │   └── src/{main,app,theme,i18n,hotkey}.rs
│   │       ├── rpc/{mod,client}.rs
│   │       ├── ui/{launcher,confirm,settings,markdown}.rs
│   │       └── audio/{ptt,resample,vad}.rs
│   └── kupu-cli/               # bin: kupu (dev/debug, tidak masuk .deb rilis)
│       ├── Cargo.toml
│       └── src/main.rs
├── assets/
│   ├── icewm/{keys,preferences,menu,toolbar,theme/Kupu98/…}
│   ├── branding/{kupu-logo.svg,kupu-16.png,kupu-32.png,kupu-128.png,kupu-logo.xpm}
│   ├── fonts/W95FA.otf
│   ├── systemd/kupud.service
│   ├── polkit/49-kupu-nm.rules
│   └── sudoers/kupu-helper
├── scripts/
│   ├── install.sh
│   ├── uninstall.sh
│   ├── kupu-hotkey           # wrapper 10 baris untuk IceWM
│   └── measure-ram.sh
├── packaging/
│   ├── kupu-core/            # cargo-deb metadata (jika dipisah)
│   ├── kupu-daemon/
│   └── kupu-branding/
└── .github/workflows/{ci.yml,release.yml,ram-budget.yml}
```

### 7.2 Cargo Workspace (kontrak)

```toml
[workspace]
resolver = "2"
members = ["crates/kupu-core", "crates/kupu-daemon", "crates/kupu-ui", "crates/kupu-cli"]

[workspace.package]
version = "0.1.0"
edition = "2021"
rust-version = "1.85"
license = "MIT OR Apache-2.0"
repository = "https://github.com/<org>/kupu-os"

[workspace.dependencies]
# Async / HTTP
tokio        = { version = "1", default-features = false, features = ["rt", "net", "io-util", "macros", "time", "sync", "process", "signal", "fs"] }
reqwest      = { version = "0.12", default-features = false, features = ["rustls-tls", "json", "stream", "http2"] }
futures-util = "0.3"
# Serialisasi / config
serde        = { version = "1", features = ["derive"] }
serde_json   = "1"
toml         = "0.8"
# OS / keamanan
rustix       = { version = "1", features = ["fs", "process", "thread", "time", "stdio"] }
sha2         = "0.10"
hex          = "0.4"
zeroize      = "1"
secrecy      = "0.10"
base64       = "0.22"
# Observability / util
tracing            = "0.1"
tracing-subscriber = { version = "0.3", features = ["env-filter"] }
thiserror    = "2"
anyhow       = "1"
uuid         = { version = "1", features = ["v4"] }
time         = { version = "0.3", features = ["formatting", "macros"] }
dirs         = "6"
walkdir      = "2"
# UI / audio (khusus kupu-ui)
fltk         = { version = "1.5", default-features = false, features = ["fltk-bundled"] }
# v0.2: dipakai lewat feature "voice" di kupu-ui
cpal         = "0.17"

[profile.release]
lto = "thin"
codegen-units = 1
panic = "abort"
strip = "symbols"
opt-level = "z"

[profile.dev.package."*"]
opt-level = 2   # dependensi cepat, build dev tetap wajar
```

**Catatan build FLTK:** `fltk-rs` 1.5 membutuhkan FLTK 1.4, CMake > 3.15, C++17, dan header X11 (`libx11-dev libxext-dev libxft-dev libxinerama-dev libxcursor-dev libxrender-dev libxfixes-dev libpango1.0-dev`). Debian 13 hanya menyediakan `libfltk1.3`, sehingga **wajib** build dari source (feature `fltk-bundled` mengunduh prebuilt static lib saat build) atau vendoring. Build dilakukan di CI; mesin target menerima binary. `no-pango` dipertimbangkan bila `pango` menambah RSS — diukur di Fase 3.

### 7.3 Tanggung Jawab Modul

| Modul | Tanggung jawab | Tipe kunci |
|---|---|---|
| `kupu-core::protocol` | Request/Response/Notification, framing NDJSON, error code | `Request`, `Response`, `Notification`, `RpcError` |
| `kupu-core::tools` | Registry tool, schema, decode ketat | `ToolName`, `ToolCall`, `ToolSpec` |
| `kupu-core::policy` | Tier, risk class, clamp `max_tier` | `Tier`, `RiskClass`, `Policy` |
| `kupu-core::guard::path` | Resolusi TOCTOU-safe, allow/deny root | `PathGuard`, `GuardError` |
| `kupu-core::guard::cmd` | Allowlist binary/flag, shell-meta rejection | `CmdGuard`, `Argv` |
| `kupu-core::guard::patterns` | Pola string & paket terlarang | `DenyPatterns` |
| `kupu-core::config` | `config.toml`, `secrets.toml`, `policy.toml` | `Config`, `Secrets`, `AdminPolicy` |
| `kupu-daemon::server` | UDS listener, `SO_PEERCRED`, framing | `Server` |
| `kupu-daemon::rpc` | Dispatch method → handler | `Dispatcher` |
| `kupu-daemon::session` | Riwayat, token budget, cancel token | `Session`, `RequestCtx` |
| `kupu-daemon::llm::openai` | Chat completions + SSE + tool calls | `ChatClient` |
| `kupu-daemon::llm::stt` | Transkripsi audio | `SttClient` |
| `kupu-daemon::confirm` | Oneshot channel + timeout 60 s | `ConfirmBroker` |
| `kupu-daemon::executor` | Spawn, rlimit, timeout, output cap | `Executor`, `ExecOutcome` |
| `kupu-daemon::audit` | Append + hash chain + rotasi | `AuditLog` |
| `kupu-ui::app` | State machine, channel, toggle socket | `AppState` |
| `kupu-ui::ui::launcher` | Input, transkrip, status tool | — |
| `kupu-ui::ui::confirm` | Dialog modal Ya/Tidak + countdown | — |
| `kupu-ui::ui::settings` | Tab provider/suara/izin/tentang | — |
| `kupu-ui::rpc::client` | Koneksi UDS, streaming callback | `RpcClient` |
| `kupu-ui::audio::ptt` (v0.2) | `cpal` capture, VAD, resample | `Recorder` |

### 7.4 Kebijakan Dependency

- Semua versi **di-pin** di `Cargo.lock`; `cargo update` hanya lewat PR khusus.
- `cargo-deny`: allowlist lisensi `MIT, Apache-2.0, BSD-2-Clause, BSD-3-Clause, ISC, Unicode-3.0, Zlib, MPL-2.0`; deny `GPL-3.0` (kecuali build tool), deny advisory `RUSTSEC`.
- Dilarang: `openssl` (pakai `rustls`), `gtk`, `webkit2gtk`, `qt`, `electron`-like, `mimalloc`, `jemalloc`.
- Batas: tree dependency `kupud` ≤ 120 crate; waktu build release ≤ 4 menit di 4 vCPU.
- Setiap dependency baru wajib menyebutkan: alasan, ukuran binary, lisensi, alternatif yang ditolak.

### 7.5 Milestone (12 Minggu)

#### Fase 1 — Distro Baseline & Installer (Minggu 1–2)

**Deliverable:** D1 + kerangka D4.

| Task | Isi | File | Acceptance |
|---|---|---|---|
| 1.1 | `install.sh` preflight & paket apt | `scripts/install.sh` | idempoten, `--dry-run`, `set -Eeuo pipefail`, log ke `/var/log/kupu-install.log` |
| 1.2 | LightDM autologin + backup config | `scripts/install.sh` | autologin aktif; file asli di-`*.kupu.bak` |
| 1.3 | Tema IceWM "Kupu98" (XPM original) | `assets/icewm/theme/Kupu98/` | taskbar, titlebar, menu, start button kupu-kupu 16×16 |
| 1.4 | Font & keybinding | `assets/fonts/W95FA.otf`, `assets/icewm/keys` | `Super+Space` memanggil `kupu-hotkey` |
| 1.5 | Menu & preferences | `assets/icewm/{menu,preferences}` | menu Start berisi Assistant, Terminal, File Manager, Settings, Logout |
| 1.6 | `uninstall.sh` | `scripts/uninstall.sh` | mengembalikan lightdm.conf, menghapus theme/unit |
| 1.7 | `measure-ram.sh` | `scripts/measure-ram.sh` | mengeluarkan tabel + CSV |

**DoD Fase 1:** Debian 13 netinst bersih → `sudo ./scripts/install.sh` → reboot → desktop retro; idle ≤ 200 MB (tanpa kupud); `shellcheck` bersih; dua kali install tidak menghasilkan duplikasi konfigurasi.

#### Fase 2 — Daemon Core (Minggu 3–5)

**Deliverable:** D2 inti (tanpa tool mutasi).

| Task | Isi | Acceptance |
|---|---|---|
| 2.1 | `kupu-core`: protocol, error, config | `cargo test -p kupu-core`; round-trip serde |
| 2.2 | UDS server + `SO_PEERCRED` + NDJSON framing | `kupu status` dari CLI; uid asing ditolak |
| 2.3 | Provider client + SSE streaming + cancel | Mock server (`wiremock`) memutar 50 chunk; `Esc` menghentikan stream |
| 2.4 | Session & token budget | Riwayat > 6k token dipangkas benar |
| 2.5 | systemd user unit + `Type=notify` | socket siap ≤ 300 ms; restart otomatis |
| 2.6 | `kupu` CLI (dev) | `kupu ask`, `kupu status`, `kupu audit tail` |
| 2.7 | `kupu-cli` + `kupud` skeleton tools read-only | `system_info`, `search_files`, `launch_app` |

**DoD Fase 2:** `kupu ask "halo"` streaming dari DeepSeek; `system_info`/`search_files`/`launch_app` berfungsi; RSS ≤ 25 MB setelah 500 request; `cargo clippy -D warnings` bersih.

#### Fase 3 — Tools, Permission, UI (Minggu 6–9)

**Deliverable:** D2 lengkap + D3 inti.

| Task | Isi | Acceptance |
|---|---|---|
| 3.1 | `guard/path` + `openat2` + fallback | S-02, S-03, S-04 hijau |
| 3.2 | `guard/cmd` + allowlist + flag validation | S-01, S-05, S-06, S-07, S-15 hijau |
| 3.3 | `policy.rs` + tier clamp + `policy.toml` | S-11 hijau; UI tidak bisa melampaui `max_tier` |
| 3.4 | Executor rlimit/timeout/pgid/env | unit test `ExecOutcome` |
| 3.5 | Tool `manage_file`, `system_control`, `install_package` + `kupu-helper` | S-08, S-09, S-14 hijau |
| 3.6 | Confirm broker + notifikasi `permission.required` | S-13 hijau; timeout 60 s |
| 3.7 | Audit log + hash chain + `kupu audit --verify` | S-17 hijau |
| 3.8 | UI launcher + streaming + markdown subset | hotkey ≤ 150 ms; tidak ada WebView |
| 3.9 | Dialog konfirmasi Win98 | tombol `Ya`/`Tidak`, fokus default Tidak |
| 3.10 | Settings: provider, key write-only, tes koneksi | S-16 hijau; key tidak pernah dikembalikan |
| 3.11 | Toggle socket single-instance + lazy exit | dua `Super+Space` = satu jendela |

**DoD Fase 3:** Seluruh matriks S-01…S-18 hijau; E2E: "hapus file X" memunculkan dialog, `Tidak` membatalkan, `Ya` menghapus dan tercatat; UI crash tidak mematikan daemon.

#### Fase 4 — Hardening & Rilis v0.1 (Minggu 10–12)

**Deliverable:** D3 lengkap + D4 final + rilis `v0.1.0`.

| Task | Isi | Acceptance |
|---|---|---|
| 4.3 | i18n id/en | semua string UI dari locale file |
| 4.4 | Error states & offline UX | tidak ada panic; pesan jelas |
| 4.5 | `cargo-deb` + release workflow + sha256 | `apt install ./kupu-*.deb` sukses |
| 4.6 | `SECURITY.md` + `docs/TESTING.md` | checklist keamanan ditandatangani |
| 4.7 | Soak test 24 jam + benchmark REF-A/B/C | growth < 2 MB; idle ≤ 300 MB |
| 4.8 | Opsional: enkripsi secrets | passphrase flow; dokumentasi |

PTT dan STT (task 4.1–4.2 versi sebelumnya) menjadi backlog v0.2: `cpal` + resample + VAD, lalu STT client + chunked upload. Keduanya tidak menghalangi rilis v0.1.0.

**DoD Fase 4:** Rilis `v0.1.0` dengan 3 aset (`.deb`, `install.sh`, `SHA256SUMS`); instalasi dari nol < 15 menit; semua KPI §1.5 terpenuhi atau diberi waiver tertulis.

### 7.6 Task Decomposition untuk Agen Coding (OpenCode)

Aturan kerja agen (wajib, ditaruh di `AGENTS.md`):

1. Satu task = satu PR; jangan menyentuh file di luar scope task.
2. Sebelum PR: `cargo fmt`, `cargo clippy --all-targets -- -D warnings`, `cargo test`.
3. Dilarang menambah dependency tanpa update §7.4.
4. Dilarang mengubah guardrail/tes keamanan untuk "membuat test lulus".
5. Setiap PR menyertakan: ringkasan, bukti test, dampak RAM (jika menyentuh daemon/UI), dan screenshot (jika UI).
6. Jika task gagal 2×, berhenti dan tulis analisis di PR (bukan menebak).

**Urutan eksekusi paralel yang aman:**

```text
Gelombang 1 (paralel): 1.1  1.3  2.1  2.6
Gelombang 2 (paralel): 1.2  1.4  2.2  2.3
Gelombang 3 (paralel): 1.5  1.6  2.4  3.1
Gelombang 4 (paralel): 1.7  2.5  3.2  3.3
Gelombang 5 (paralel): 3.4  3.5  3.6  3.7
Gelombang 6 (paralel): 3.8  3.9  3.10 3.11
Gelombang 7 (paralel): 4.3  4.4  4.5
Gelombang 8:            4.6  4.7  4.8
```

### 7.7 CI/CD

| Job | Trigger | Isi | Gagal jika |
|---|---|---|---|
| `fmt` | PR | `cargo fmt --check` | ada diff |
| `clippy` | PR | `cargo clippy --all-targets -- -D warnings` | warning |
| `test` | PR | `cargo test --workspace` + matriks S-01..S-18 | test gagal |
| `deny` | PR + nightly | `cargo deny check` (license, advisories, bans) | advisory/lisensi |
| `shell` | PR | `shellcheck scripts/*.sh` | warning |
| `lint-docs` | PR | `markdownlint-cli2 docs/**/*.md` | error |
| `build-deb` | tag | `cargo deb --no-build` per crate | build gagal |
| `release` | tag `v*` | unggah `.deb` + `SHA256SUMS` + `install.sh` | checksum beda |
| `ram-budget` | `workflow_dispatch` | REF-C: `measure-ram.sh` + banding baseline | idle > 300 MB |

### 7.8 Definition of Done Global

- [ ] Requirement di §4/§5 punya test otomatis atau bukti manual di `docs/TESTING.md`.
- [ ] Tidak ada `unwrap()`/`expect()` di jalur request daemon (kecuali invariant startup yang didokumentasikan).
- [ ] Semua eksekusi proses memakai `Executor` (tidak ada `Command::new` di luar `executor.rs`; ditegakkan `grep`).
- [ ] Log tidak memuat secret; audit valid.
- [ ] Dokumentasi pengguna diperbarui (`README`).
- [ ] Anggaran RAM/ukuran binary tidak terlampaui.

---

## 8. Risiko, Asumsi, dan Open Questions

### 8.1 Risk Register

| ID | Risiko | P | Dampak | Mitigasi | Trigger |
|---|---|---|---|---|---|
| R1 | FLTK 1.4 tidak ada di repo Debian 13 → build rumit | Tinggi | Sedang | Build di CI, `fltk-bundled`, rilis `.deb`; alternatif `fltk` sistem 1.3 hanya jika terpaksa (turunkan versi crate) | Fase 2 build gagal |
| R2 | `kupud` melebihi 25 MB (rustls/tokio) | Sedang | Sedang | `lto`, `opt-level=z`, satu `reqwest::Client`, buffer reuse, audit `cargo bloat` | Fase 2 selesai |
| R3 | Prompt injection menembus guardrail | Sedang | Tinggi | Guardrail kode, allowlist, test S-01..S-18, review keamanan | Setiap PR tool |
| R4 | API provider mengubah format tool call | Sedang | Sedang | Adapter terisolasi + mock server; kontrak `tools` diuji | Provider baru |
| R5 | DeepSeek tidak punya STT → fitur suara butuh key kedua | Tinggi | Rendah | Dukungan `stt.*` terpisah + UI jelas; voice opsional | v0.2 |
| R6 | Debian 13 berganti ke versi baru saat proyek berjalan | Rendah | Sedang | Pin `trixie`; uji upgrade terpisah | Rilis Debian 14 |
| R7 | Aset tema melanggar merek dagang Microsoft | Rendah | Tinggi | 100% aset original, font W95FA (OFL), tanpa logo/ikon MS; review lisensi | Sebelum rilis |
| R8 | `openat2` tidak tersedia di kernel lama | Rendah | Sedang | Fallback `canonicalize + O_NOFOLLOW`, log peringatan | Deploy REF-B |
| R9 | `RLIMIT_NPROC` mengganggu sesi desktop | Rendah | Sedang | Uji regresi; turunkan ke 128 atau lepas jika bermasalah | Fase 3 |
| R10 | Wi-Fi via `nmcli` butuh polkit → gagal tanpa agent | Sedang | Sedang | Aturan polkit sempit untuk grup `netdev`; uji di REF-A/B | Fase 3 |
| R11 | `PolicyKit`/`nmcli` menambah RAM di luar budget | Sedang | Rendah | `polkitd` sudah terhitung; matikan `wpa_supplicant` saat tidak dipakai | Pengukuran |
| R12 | HDD 5400 rpm membuat boot > 60 s | Sedang | Rendah | `preload` tidak dipakai; `initramfs` minimal; dokumentasikan batas | REF-B |

### 8.2 Open Questions (Perlu Keputusan Sebelum Fase Tertentu)

| # | Pertanyaan | Default sementara | Dibutuhkan |
|---|---|---|---|
| Q1 | Apakah riwayat percakapan perlu dipersistensikan (opt-in)? | Tidak | Fase 3 |
| Q2 | Apakah TTS masuk v0.2 atau lebih lambat? | v0.2 (`espeak-ng`, ±8 MB) | Setelah rilis |
| Q3 | Perlu dukungan `arm64` (Raspberry Pi) di v0.2? | Ya, jika CI mendukung | Fase 4 |
| Q4 | Model default: `deepseek-chat` atau `deepseek-v3`? | `deepseek-chat` | Fase 2 |
| Q5 | Enkripsi secrets default ON atau OFF? | OFF (dengan peringatan UI) | Fase 4 |
| Q6 | Apakah "Tes Koneksi" boleh menghitung biaya token? | Tidak, `max_tokens=1` | Fase 3 |
| Q7 | Bahasa default system prompt: ID, EN, atau auto? | Auto (deteksi pengguna) | Fase 2 |
| Q8 | Apakah installer boleh memasang `firefox-esr`? | Tidak (non-goal) | Sebelum rilis |

### 8.3 Keputusan Arsitektur (ADR Ringkas)

| ADR | Keputusan | Alasan | Konsekuensi |
|---|---|---|---|
| ADR-01 | Debian 13 Trixie `amd64` | Stable terbaru, kernel 6.12 (`openat2`), paket modern | Tidak mendukung 32-bit |
| ADR-02 | IceWM + X11 | ±9 MB, tanpa compositor, tema mudah | Tidak ada Wayland |
| ADR-03 | `fltk-rs` | Binary kecil, tanpa WebView, X11 native | Perlu build FLTK dari source |
| ADR-04 | UDS + JSON-RPC 2.0 | Sederhana, observable (`socat`), cepat | Bukan D-Bus; tidak ada integrasi desktop otomatis |
| ADR-05 | Provider OpenAI-compatible tunggal | Satu adapter, banyak provider | Gemini native butuh shim `/v1beta` (dokumentasikan) |
| ADR-06 | LightDM + autologin | Pengalaman "OS jadi" | Satu pengguna, tanpa lock screen di v0.1 |
| ADR-07 | PipeWire via ALSA (`cpal`) | Default Debian, hemat | Tidak memakai backend PipeWire native |
| ADR-08 | Guardrail di `kupu-core` (pure) | Mudah diuji & diaudit | Duplikasi validasi schema (serde + JSON Schema) disengaja |
| ADR-09 | Helper root terpisah untuk apt | `kupud` tetap user-level | Perlu sudoers sempit + validasi ganda |
| ADR-10 | Tanpa `.iso` di v0.1 | Iterasi cepat | Pengguna harus mulai dari netinst |

---

## Appendix A — Spesifikasi Protokol JSON-RPC

### A.1 Transport

| Aspek | Nilai |
|---|---|
| Socket | `$XDG_RUNTIME_DIR/kupu/kupud.sock` (fallback `/tmp/kupu-$UID/kupud.sock`) |
| Permission | direktori `0700`, socket `0600` |
| Framing | NDJSON (satu objek JSON per baris, `\n`), maks 1 MiB/frame |
| Autentikasi | `SO_PEERCRED` → `uid == daemon_uid`; selain itu tutup |
| Versi | `"jsonrpc":"2.0"`; `kupu.hello` mengembalikan `protocol_version` |
| Concurrency | Maks 8 koneksi; 1 request asisten in-flight per conversation |

### A.2 Methods

| Method | Params | Result / Notifikasi |
|---|---|---|
| `kupu.hello` | `{client:"kupu-ui", version}` | `{daemon_version, protocol_version, tier, provider_configured}` |
| `daemon.status` | `{}` | `{uptime_s, rss_kb, tier, provider_ok, stt_ok, connections}` |
| `assistant.ask` | `{text, conversation_id?, locale?}` | `{request_id}` → stream notifikasi |
| `assistant.cancel` | `{request_id}` | `{cancelled:bool}` |
| `assistant.confirm` | `{request_id, approved:bool}` | `{accepted:bool}` |
| `stt.begin` | `{sample_rate:16000, channels:1, format:"s16le"}` | `{stream_id}` |
| `stt.chunk` | `{stream_id, seq, data_b64}` | `{received:true}` |
| `stt.end` | `{stream_id}` | `{text, duration_ms}` (notifikasi `stt.result` juga dikirim) |
| `settings.get` | `{keys?:[string]}` | objek config (tanpa secret) |
| `settings.set` | `{key, value}` | `{ok:true}`; key `provider.api_key` write-only |
| `provider.test` | `{}` | `{ok, latency_ms, model, error?}` |
| `permission.get` | `{}` | `{tier, max_tier, source}` |
| `permission.set` | `{tier:1|2|3}` | `{tier, clamped:bool}` |
| `audit.tail` | `{limit?:int}` | `{entries:[AuditEntry]}` |
| `ui.ping` | `{}` | `{pong:true}` |

### A.3 Notifications (server → client)

| Notifikasi | Payload |
|---|---|
| `assistant.delta` | `{request_id, text}` |
| `assistant.tool` | `{request_id, tool, phase:"start"|"end", summary, ok?}` |
| `assistant.done` | `{request_id, usage:{prompt_tokens, completion_tokens}, duration_ms}` |
| `assistant.error` | `{request_id, code, message_id, retryable}` |
| `permission.required` | `{request_id, tool, risk, summary, details_redacted, timeout_s:60}` |
| `stt.result` | `{stream_id, text, language, duration_ms}` |
| `daemon.shutdown` | `{reason}` |

### A.4 Contoh (NDJSON)

```jsonl
{"jsonrpc":"2.0","id":1,"method":"assistant.ask","params":{"text":"cek RAM","conversation_id":"c-42"}}
{"jsonrpc":"2.0","method":"assistant.tool","params":{"request_id":"r-7","tool":"system_info","phase":"start","summary":"memory"}}
{"jsonrpc":"2.0","method":"assistant.delta","params":{"request_id":"r-7","text":"RAM terpakai "}}
{"jsonrpc":"2.0","method":"permission.required","params":{"request_id":"r-7","tool":"manage_file","risk":"UserMutation","summary":"Hapus /home/rani/a.zip","details_redacted":{"op":"delete"},"timeout_s":60}}
{"jsonrpc":"2.0","id":9,"method":"assistant.confirm","params":{"request_id":"r-7","approved":false}}
{"jsonrpc":"2.0","method":"assistant.done","params":{"request_id":"r-7","usage":{"prompt_tokens":812,"completion_tokens":96},"duration_ms":1840}}
```

### A.5 Error Code

| Code | Nama | Arti |
|---|---|---|
| `-32700` | ParseError | JSON tidak valid |
| `-32600` | InvalidRequest | Bukan objek JSON-RPC valid |
| `-32601` | MethodNotFound | Method tak dikenal |
| `-32602` | InvalidParams | Schema gagal |
| `-32603` | InternalError | Bug daemon |
| `-32000` | PermissionDenied | Tier/guard menolak |
| `-32001` | GuardrailBlocked | Blacklist/path/argv |
| `-32002` | ProviderUnavailable | Timeout/5xx/offline |
| `-32003` | TierCapExceeded | Melampaui `max_tier` |
| `-32004` | Cancelled | Dibatalkan pengguna |
| `-32005` | TooManyConnections | > 8 koneksi |
| `-32006` | SecretMissing | API key belum diatur |

---

## Appendix B — Konfigurasi, systemd Unit, dan Integrasi Desktop

### B.1 `~/.config/kupu/config.toml`

```toml
[provider]
base_url = "https://api.deepseek.com/v1"
model = "deepseek-chat"
timeout_s = 60
max_tokens = 1024
temperature = 0.2

[stt]
base_url = "https://api.openai.com/v1"
model = "whisper-1"
language = "id"

[ui]
locale = "id_ID"
accent = "win98"
launcher_width = 720
hide_after_idle_s = 600

[permission]
tier = 2            # 1 | 2 | 3 (di-clamp oleh /etc/kupu/policy.toml)

[history]
persist = false
max_messages = 24
max_context_tokens = 6000

[audio]
sample_rate = 16000
max_record_s = 30
vad_silence_ms = 1200
vad_threshold_dbfs = -40

[logging]
level = "info"
redact = true
```

### B.2 `~/.config/kupu/secrets.toml` (`0600`)

```toml
# JANGAN di-commit. Ditulis oleh kupu-ui / `kupu auth login`.
provider_api_key = "sk-..."
stt_api_key = ""            # opsional; fallback ke provider_api_key
```

### B.3 `/etc/kupu/policy.toml` (root, `0644`)

```toml
# Batas atas tier yang boleh dipilih pengguna.
max_tier = 3

[guard]
allow_network_tools = false      # run_safe_command tidak boleh curl/wget
allow_privileged_tools = false   # sudo/su hanya lewat ConsentGate (tetap confirm)
audit_hash_chain = true

[limits]
max_tool_iterations = 6
max_output_bytes = 4096
max_file_read_bytes = 262144
command_timeout_ms = 5000
confirm_timeout_s = 60
```

### B.4 `~/.config/systemd/user/kupud.service`

```ini
[Unit]
Description=Kupu AI Daemon
Documentation=https://github.com/<org>/kupu-os
After=pipewire.service graphical-session.target
Wants=pipewire.service
PartOf=graphical-session.target

[Service]
Type=notify
ExecStart=/usr/bin/kupud --socket %t/kupu/kupud.sock
Restart=on-failure
RestartSec=2
TimeoutStopSec=5
MemoryHigh=40M
MemoryMax=64M
TasksMax=64
NoNewPrivileges=yes
PrivateTmp=yes
ProtectSystem=strict
ProtectHome=no
ReadWritePaths=%h %t/kupu
ProtectKernelTunables=yes
ProtectKernelModules=yes
ProtectControlGroups=yes
RestrictAddressFamilies=AF_UNIX AF_INET AF_INET6
RestrictNamespaces=yes
LockPersonality=yes
Environment=RUST_LOG=info

[Install]
WantedBy=default.target
```

> `ReadWritePaths=%h` sengaja diberikan karena `manage_file` beroperasi di home pengguna. `ProtectSystem=strict` membuat `/usr`, `/boot`, `/etc` read-only di dalam namespace daemon — lapisan kedua setelah `PathGuard`.

### B.5 `~/.icewm/keys`

```text
key "Super+space" kupu-hotkey
key "Super+Alt+v" kupu-hotkey --ptt
```

### B.6 `~/.icewm/preferences` (potongan relevan)

```text
Theme="Kupu98"
FontNameXft="W95FA:size=11"
TaskBarAtTop=0
TaskBarShowClock=1
TaskBarShowCPUStatus=0
TaskBarShowMEMStatus=0
TaskBarShowNetStatus=0
TaskBarShowMailboxStatus=0
TaskBarShowWindowListMenu=1
ShowMenuButtonIcon="kupu-16.png"
ShowTaskBar=1
AutoHideTaskBar=0
FocusMode=1
OpaqueMove=1
OpaqueResize=1
```

### B.7 `~/.icewm/menu`

```text
prog "Kupu Assistant    Super+Space" kupu-16.png kupu-hotkey
prog "Terminal" xterm xterm
prog "File Manager" folder mc
prog "Pengaturan Kupu" kupu-16.png kupu-ui --settings
separator
prog "Logout" logout kupu-logout
```

### B.8 `scripts/kupu-hotkey`

```sh
#!/bin/sh
# Wrapper tipis agar IceWM tidak perlu tahu argumen internal.
exec kupu-ui "$@" --toggle
```

### B.9 `/etc/polkit-1/rules.d/49-kupu-nm.rules`

```js
// Izinkan pengguna lokal aktif di grup netdev mengelola Wi-Fi tanpa agent polkit.
polkit.addRule(function (action, subject) {
  if (action.id.indexOf("org.freedesktop.NetworkManager.") === 0 &&
      subject.isInGroup("netdev") && subject.local && subject.active) {
    return polkit.Result.YES;
  }
});
```

### B.10 `/etc/sudoers.d/kupu-helper`

```text
# Hanya helper tunggal ini; tanpa argumen (payload lewat stdin).
ALL ALL=(root) NOPASSWD: /usr/libexec/kupu/kupu-helper
```

> Ditulis oleh `install.sh` dengan `visudo -cf` sebelum dipasang. `kupu-helper` memvalidasi ulang JSON, nama paket, dan origin repo Debian; log ke journal dengan tag `kupu-helper`.

---

## Appendix C — Daftar Paket & Tuning Sistem

### C.1 Paket Runtime

```text
xserver-xorg xserver-xorg-core xserver-xorg-video-modesetting
xserver-xorg-input-libinput xinit x11-xserver-utils
icewm lightdm lightdm-gtk-greeter
xterm mc feh scrot
fonts-dejavu-core
pipewire pipewire-alsa wireplumber alsa-utils
network-manager wpasupplicant rfkill
policykit-1
ca-certificates jq xz-utils curl
```

> Tidak memasang: `task-*` desktop, `gnome-*`, `kde-*`, `firefox-esr`, `libreoffice`, `cups`, `avahi-daemon`, `bluetooth`, `snapd`, `flatpak`, `tracker`, `packagekit`.

### C.2 Build Dependencies (hanya `install.sh --build`)

```text
build-essential cmake ninja-build pkg-config git
libx11-dev libxext-dev libxft-dev libxinerama-dev libxcursor-dev
libxrender-dev libxfixes-dev libpango1.0-dev libgl1-mesa-dev libglu1-mesa-dev
libasound2-dev
```

### C.3 Service yang Dinonaktifkan

```sh
systemctl disable --now ModemManager.service 2>/dev/null || true
systemctl disable --now avahi-daemon.service 2>/dev/null || true
systemctl disable --now cups.service cups-browsed.service 2>/dev/null || true
systemctl disable --now bluetooth.service 2>/dev/null || true
systemctl disable --now packagekit.service 2>/dev/null || true
```

### C.4 Tuning

```ini
# /etc/systemd/journald.conf.d/kupu.conf
[Journal]
Storage=volatile
RuntimeMaxUse=8M
SystemMaxUse=16M
```

```ini
# /etc/sysctl.d/90-kupu.conf
vm.swappiness=10
vm.vfs_cache_pressure=50
```

Opsional (REF-B): `zram-tools` dengan `PERCENT=50`, `ALGO=zstd` — menambah CPU, tetapi menjaga sistem tetap responsif saat RAM 2 GB.

---

## Appendix D — Format Audit Log

```json
{
  "ts": "2026-12-14T09:41:22.118Z",
  "seq": 1042,
  "event": "tool_result",
  "request_id": "r-7",
  "tool": "system_info",
  "args_hash": "9f2c...e1",
  "verdict": "allow",
  "exit_code": 0,
  "duration_ms": 12,
  "ok": true,
  "prev_hash": "3ab1...90",
  "hash": "c07d...4f"
}
```

Aturan:
- `hash = SHA256(prev_hash || canonical_json(obj_without_hash))`, `canonical_json` = key terurut, tanpa spasi.
- `seq` monoton; gap → indikasi penghapusan.
- `args_hash` = SHA-256 dari JSON argumen setelah redaksi (bukan isi mentah).
- `kupu audit --verify` membaca seluruh rantai dan melaporkan baris pertama yang rusak.

---

## Appendix E — Glosarium

| Istilah | Arti |
|---|---|
| **BYOK** | Bring Your Own Key — pengguna menyediakan API key sendiri |
| **Guardrail** | Aturan keamanan yang diimplementasikan di kode Rust, bukan di prompt |
| **Tier** | Tingkat izin asisten (1 Terbatas, 2 Standar, 3 Autonomous) |
| **Tool call** | Permintaan terstruktur dari LLM untuk menjalankan fungsi di OS |
| **UDS** | Unix Domain Socket |
| **NDJSON** | Newline-Delimited JSON — satu objek per baris |
| **PSS** | Proportional Set Size — ukuran memori terbagi secara proporsional |
| **RSS** | Resident Set Size |
| **TOCTOU** | Time-of-check to time-of-use — race condition yang dicegah `openat2` |
| **VAD** | Voice Activity Detection |
| **PTT** | Push-to-Talk |
| **SSE** | Server-Sent Events — format streaming HTTP |
| **Clamp** | Pembatasan nilai agar tidak melampaui batas admin |
| **Fail closed** | Menolak akses saat kondisi tidak pasti |

---

**Akhir dokumen.** Perubahan terhadap PRD ini harus melalui PR yang menyertakan alasan, dampak pada KPI §1.5, dan pembaruan matriks keamanan §5.11 bila relevan.
