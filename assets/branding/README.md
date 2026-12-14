# Aset visual Kupu OS

Semua berkas di folder ini dibuat untuk proyek ini dan dilepas sebagai CC0-1.0.
Tidak ada aset Microsoft, ikon Windows, atau karya pihak ketiga di sini.

## Logo

| Berkas | Ukuran | Dipakai untuk |
|---|---|---|
| `kupu-logo.svg` | 16×16 grid, skala 256 | dokumentasi, web, markdown |
| `kupu-16.png` | 16×16 | taskbar IceWM, menu |
| `kupu-32.png` | 32×32 | ikon jendela, launcher |
| `kupu-128.png` | 128×128 | about dialog, README |
| `kupu-logo.xpm` | 16×16 | `Icon=` di menu IceWM |
| `kupu-preview.png` | 256×256 | pratinjau, bukan untuk rilis |

Palet:

| Warna | Hex | Peran |
|---|---|---|
| Outline | `#0A0A23` | garis luar dan tubuh |
| Blue | `#000080` | sayap |
| Mid blue | `#1084D0` | bidang sayap |
| Light | `#7EC8E3` | bintik sayap |
| Gold | `#F2C14E` | tubuh dan aksen |

Bentuknya sengaja dibuat pada grid 16×16 supaya tetap terbaca di taskbar lama.
Semua ekspor memakai penskalaan nearest-neighbor, bukan interpolasi.

## Regenerasi

Butuh Python 3 dan Pillow.

```sh
python3 assets/branding/generate.py
```

Skrip menulis ulang SVG, XPM, dan ketiga PNG dari satu sumber grid. Ubah
`generate.py`, bukan berkas hasil ekspor.

## Lisensi

CC0-1.0. Lihat `LICENSE-CC0` di folder ini. Kode generator mengikuti lisensi
proyek (MIT OR Apache-2.0).
