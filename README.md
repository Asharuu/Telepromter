<div align="center">

# Stealth Teleprompter

### Teleprompter desktop ringan berbasis Rust untuk Windows yang tidak terekam oleh OBS, Zoom, Teams, dan screen capture.

**Tampil jelas di layar presenter, tak terlihat di rekaman layar — binary rilis tunggal ~3,8 MB tanpa runtime tambahan.**

[![Platform](https://img.shields.io/badge/Platform-Windows%2010%2F11-0078D6?style=flat-square)](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-setwindowdisplayaffinity)
[![Rust](https://img.shields.io/badge/Rust-Edition%202021-DEA584?style=flat-square)](Cargo.toml)
[![UI](https://img.shields.io/badge/UI-egui%20%2F%20eframe%200.31-3B82F6?style=flat-square)](Cargo.toml)
[![License](https://img.shields.io/badge/License-MIT-22C55E?style=flat-square)](LICENSE)

**[Fitur Utama](#fitur-utama) · [Tutorial Penggunaan](#tutorial--cara-penggunaan) · [Shortcut](#shortcut--kontrol-cepat) · [Arsitektur](#arsitektur--performa) · [FAQ](#faq)**

<code>cargo build --release</code>

</div>

---

## Fitur Utama

| Kategori | Detail Teknis |
| :--- | :--- |
| **Anti-Record / Stealth Mode** | Memanggil Win32 API `SetWindowDisplayAffinity(..., WDA_EXCLUDEFROMCAPTURE)` dan memverifikasinya lewat `GetWindowDisplayAffinity`. Jendela disembunyikan dari OBS Studio, Zoom, Microsoft Teams, Discord, dan Snipping Tool sambil tetap terlihat normal di monitor fisik. |
| **Always-on-Top (`Pin`)** | Jendela tetap mengambang di atas PowerPoint, browser, atau aplikasi presentasi lain dengan satu klik toggle `Pin: ON / OFF`. |
| **Background Abu-abu & Transparan** | Warna dasar `#2D2D30` dengan slider **Opasitas (`0%–100%`)** dan toggle cepat `BG: Transparan / Abu-abu`. Saat alpha latar di bawah `140`, teks otomatis diberi drop-shadow multi-arah agar tetap terbaca di atas slide terang. |
| **Gerakan 4 Arah** | Mendukung `↑ Naik` (bawah → atas), `↓ Turun` (atas → bawah), `← Kiri` (running text kanan → kiri), dan `→ Kanan` (kiri → kanan). Pada mode horizontal, baris teks otomatis dirangkai dengan pemisah `•`. |
| **Kontrol Teks & Kecepatan** | Kecepatan scroll `5–400 px/s`, ukuran font `14–72 pt`, mode **Loop**, serta **Reading Guide** horizontal di 30% tinggi viewport (dekat posisi webcam laptop). |
| **Editor Naskah Bawaan** | Mendukung ketik/paste langsung, tombol **Bersihkan**, dan impor file `.txt` / `.md` melalui dialog file native (`rfd`). Dilengkapi naskah contoh bawaan saat pertama kali dijalankan. |
| **Frameless, Draggable & 8-Way Resize** | Jendela tanpa titlebar bawaan OS; geser lewat bar atas dan ubah ukuran bebas dari 4 sisi maupun 4 sudut (ukuran minimal `320×140`). |
| **Global Hotkeys** | Kontrol Play/Pause, kecepatan, dan Reset tetap bekerja meskipun fokus jendela sedang berada di PowerPoint atau aplikasi lain. |

---

## Tutorial & Cara Penggunaan

### 1. Instalasi & Membuka Aplikasi

**Opsi A — Unduh Binary Siap Pakai (Disarankan)**
1. Buka halaman [Releases](../../releases) di repositori ini.
2. Unduh `teleprompter.exe` dari rilis terbaru.
3. Jalankan langsung tanpa instalasi. Saat pertama kali dibuka, aplikasi menampilkan naskah contoh bawaan yang bisa langsung dicoba.

**Opsi B — Build dari Source**
Pastikan toolchain Rust (`cargo`) sudah terpasang di Windows, lalu jalankan:

```powershell
git clone https://github.com/Asharuu/Telepromter.git
cd Telepromter
cargo test
cargo build --release
```

File executable hasil kompilasi tersimpan di `target\release\teleprompter.exe`.

---

### 2. Skenario Dasar: Memasukkan Naskah & Mulai Membaca

1. Jalankan `teleprompter.exe`.
2. Klik tombol **Edit Teks** di pojok kanan bar atas.
3. Ketik atau paste naskah presentasi, atau klik **Muat .txt** untuk membuka file `.txt` / `.md`.
4. Klik **Selesai & Buka Prompter**.
5. Geser jendela ke bagian atas layar (tepat di bawah webcam laptop) agar arah pandang mata tetap natural.
6. Tekan **▶ Play** (atau `Space` / double-click kanvas) untuk mulai scrolling.
7. Sesuaikan **Speed** (`px/s`) dan **Font** (`pt`) pada panel bawah sesuai tempo bicaramu.

---

### 3. Skenario Lanjutan: Presentasi PowerPoint + Rekam Layar OBS

1. Pastikan indikator di bar atas berstatus **`OBS Hidden: ON`** dan **`Pin: ON`**.
2. Buka **OBS Studio** (Display Capture atau Window Capture) dan cek preview — jendela Stealth Teleprompter seharusnya tidak muncul di preview OBS.
3. (Opsional) Klik **`BG: Transparan`** atau turunkan slider **Opasitas** agar slide di belakang teks tetap terlihat jelas.
4. Pilih arah gerakan di panel bawah:
   - Gunakan **`↑ Naik`** untuk membaca naskah paragraf panjang.
   - Gunakan **`← Kiri`** jika ingin mode *running text* tipis di bagian atas layar.
5. Klik jendela **PowerPoint** untuk masuk ke mode Slide Show. Karena *Global Hotkeys* aktif, kamu tetap bisa mengendalikan teleprompter tanpa memindahkan fokus dari PowerPoint:
   - `Ctrl + Alt + Space` untuk Play / Pause
   - `Ctrl + Alt + ↑` / `↓` untuk mempercepat atau memperlambat scroll (`±10 px/s`)
   - `Ctrl + Alt + R` untuk mengembalikan naskah ke posisi awal

---

### 4. Failsafe & Penanganan Masalah

| Gejala | Penyebab Umum | Solusi |
| :--- | :--- | :--- |
| **Global hotkey tidak merespons** | Kombinasi `Ctrl + Alt + ...` sudah dipakai aplikasi lain di Windows. | Tutup aplikasi yang bentrok, atau klik jendela teleprompter dan gunakan shortcut lokal (`Space`, `↑`, `↓`, `R`). |
| **Jendela masih muncul di OBS** | Versi Windows lebih lama dari Windows 10 2004 (build 19041) atau mode `OBS Hidden` sedang `OFF`. | Pastikan chip **`OBS Hidden: ON`** berwarna hijau dan OS minimal Windows 10 2004 / Windows 11. Arahkan kursor ke chip tersebut untuk melihat pesan error Win32 jika gagal. |
| **Teks terpotong atau konfigurasi bermasalah** | File konfigurasi tersimpan dengan nilai yang tidak diinginkan. | Hapus file `%APPDATA%\StealthTeleprompter\config.json` lalu jalankan ulang aplikasi untuk kembali ke pengaturan default. |

---

## Shortcut & Kontrol Cepat

### Global Hotkeys (Aktif Saat PowerPoint / Aplikasi Lain Fokus)

| Shortcut | Aksi |
| :--- | :--- |
| `Ctrl + Alt + Space` | Play / Pause scrolling |
| `Ctrl + Alt + ↑` | Percepat scroll (`+10 px/s`) |
| `Ctrl + Alt + ↓` | Perlambat scroll (`-10 px/s`) |
| `Ctrl + Alt + R` | Reset posisi naskah ke awal |

### Kontrol Lokal (Saat Jendela Teleprompter Fokus)

| Input | Aksi |
| :--- | :--- |
| `Space` atau **Double-click kanvas** | Play / Pause scrolling |
| `↑` / `↓` | Tambah / kurangi kecepatan (`±10 px/s`) |
| `R` | Reset posisi naskah ke awal |
| **Scroll Wheel Mouse** (di atas kanvas) | Geser posisi teks secara manual (nudge) |
| **Drag bar atas** | Pindahkan posisi jendela |
| **Drag tepi / sudut jendela** | Ubah ukuran jendela (8 arah) |

---

## Arsitektur & Performa

### Struktur Modul

```text
src/
├── main.rs          # Konfigurasi NativeOptions (transparent, frameless, always-on-top)
├── app.rs           # State utama, loop eframe::App, polling hotkey & debounced auto-save
├── config.rs        # Skema AppConfig (serde JSON), ScrollDirection, load/save %APPDATA%
├── scroller.rs      # Fisika scroll 4 arah (terpisah dari egui agar mudah di-unit test)
├── hotkeys.rs       # Registrasi & polling GlobalHotKeyManager (best-effort per shortcut)
├── win_stealth.rs   # Wrapper Win32 SetWindowDisplayAffinity & verifikasi HWND
└── ui/
    ├── mod.rs       # Warna dasar #2D2D30, chip toggle, & handler resize 8 arah
    ├── top_bar.rs   # Bar draggable, toggle OBS Hidden, Pin, Transparan, Edit/Prompter
    ├── controls.rs  # Panel kontrol transport, arah, Loop, Guide, Speed, Opasitas, Font
    ├── viewport.rs  # Rendering teks vertikal/horizontal, reading guide, auto drop-shadow
    └── editor.rs    # Editor teks multiline & file picker .txt/.md
```

### Keputusan Teknis Utama

1. **Verifikasi Stealth Capture ([src/win_stealth.rs](src/win_stealth.rs)):** Setelah memanggil `SetWindowDisplayAffinity(hwnd, WDA_EXCLUDEFROMCAPTURE)`, aplikasi membaca ulang status lewat `GetWindowDisplayAffinity` untuk memastikan flag benar-benar diterapkan oleh DWM Windows, bukan sekadar mengasumsikan berhasil.
2. **Fisika Scroll Deterministik ([src/scroller.rs](src/scroller.rs)):** `ScrollState` dipisahkan sepenuhnya dari `egui` dan membatasi delta waktu (`dt.min(0.1)`) agar teks tidak melompat jauh setelah OS sleep atau jeda saat jendela di-drag.
3. **Penggunaan CPU Rendah Saat Pause ([src/app.rs](src/app.rs)):** Aplikasi hanya meminta repaint penuh saat `is_playing == true`. Saat dijeda, loop turun ke interval `100 ms` (10 Hz) hanya untuk memeriksa event global hotkey.
4. **Debounced Auto-Save ([src/app.rs](src/app.rs), [src/config.rs](src/config.rs)):** Perubahan slider atau teks tidak langsung ditulis ke disk di setiap frame, melainkan di-debounce setiap `600 ms` dan disimpan ulang saat keluar (`on_exit`) ke `%APPDATA%\StealthTeleprompter\config.json`.
5. **Profil Rilis Minimalis ([Cargo.toml](Cargo.toml)):** Dikonfigurasi dengan `opt-level = 3`, `lto = true`, `codegen-units = 1`, `strip = true`, `panic = "abort"`, serta `#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]` sehingga tidak memunculkan jendela konsol.

Jalankan unit test bawaan untuk memverifikasi konfigurasi dan logika scroll 4 arah:

```powershell
cargo test
```

---

## FAQ

**Apakah aplikasi ini bisa berjalan di macOS atau Linux?**
Kode UI berbasis `egui` bersifat lintas platform, tetapi fitur utama anti-record (`WDA_EXCLUDEFROMCAPTURE`) bergantung pada Win32 API di Windows 10 (versi 2004+) dan Windows 11. Di platform lain, mode stealth akan mengembalikan pesan tidak didukung.

**Di mana naskah dan pengaturan saya disimpan?**
Secara otomatis di `%APPDATA%\StealthTeleprompter\config.json` (atau `teleprompter_config.json` di folder kerja jika variabel `APPDATA` tidak tersedia).

**Apakah aplikasi ini membutuhkan koneksi internet atau mengirim data keluar?**
Tidak. Seluruh proses berjalan 100% lokal di perangkat tanpa telemetri maupun permintaan jaringan.

**Bagaimana jika satu global hotkey bentrok dengan aplikasi lain?**
Pendaftaran hotkey di [src/hotkeys.rs](src/hotkeys.rs) dilakukan secara *best-effort* per tombol, sehingga konflik pada satu shortcut tidak mematikan shortcut lainnya.

---

<p align="center"><em>“Dibuat untuk tetap fokus pada presentasi — bukan pada jendela teleprompter.”</em></p>

<hr>

## License

MIT: [LICENSE](LICENSE)
