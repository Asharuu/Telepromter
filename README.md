<div align="center">

# Stealth Teleprompter

### Lightweight native Windows teleprompter written in Rust that stays invisible to OBS, Zoom, Teams, and screen capture.

**Clear on your physical monitor, excluded from screen recordings — single `3.83 MB` standalone binary with zero runtime dependencies.**

[![Platform](https://img.shields.io/badge/Platform-Windows%2010%2F11%20x64-0078D6?style=flat-square)](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-setwindowdisplayaffinity)
[![Rust](https://img.shields.io/badge/Rust-2021%20Edition-DEA584?style=flat-square)](Cargo.toml)
[![UI](https://img.shields.io/badge/UI-egui%20%2F%20eframe%200.31-3B82F6?style=flat-square)](Cargo.toml)
[![Binary](https://img.shields.io/badge/Binary-3.83%20MB%20Standalone-0EA5E9?style=flat-square)](Cargo.toml)
[![Tests](https://img.shields.io/badge/Tests-8%20Passed-22C55E?style=flat-square)](src/scroller.rs)
[![License](https://img.shields.io/badge/License-MIT-22C55E?style=flat-square)](LICENSE)

**[English](#english) · [Bahasa Indonesia](#bahasa-indonesia)**

<code>.\teleprompter.exe</code>

</div>

---

<a id="english"></a>
## English

**[Features](#en-features) · [Tutorial](#en-tutorial) · [Shortcuts](#en-shortcuts) · [Architecture](#en-architecture) · [FAQ](#en-faq)**

<a id="en-features"></a>
### Features

| Category | Technical Details |
| :--- | :--- |
| **Anti-Record / Stealth Mode** | Calls Win32 `SetWindowDisplayAffinity(..., WDA_EXCLUDEFROMCAPTURE)` and verifies the active flag with `GetWindowDisplayAffinity`. Hides the window from OBS Studio, Zoom, Microsoft Teams, Discord, and Snipping Tool while keeping it fully visible on your physical display. |
| **Always-on-Top (`Pin`)** | Floats above PowerPoint, browsers, or video calls with a single `Pin: ON / OFF` toggle. |
| **Grey & Transparent Canvas** | `#2D2D30` base backdrop with an **Opacity (`0%–100%`)** slider and a quick `BG: Transparan / Abu-abu` toggle. When effective background alpha drops below `140`, multi-directional text drop-shadows activate automatically for contrast over bright slides. |
| **4-Way Scrolling** | Supports `↑ Naik` (bottom → top), `↓ Turun` (top → bottom), `← Kiri` (news ticker right → left), and `→ Kanan` (left → right). Horizontal modes automatically join lines with `•` separators. |
| **Speed, Font & Reading Guide** | Scroll speed `5–400 px/s`, font size `14–72 pt`, **Loop** toggle, and a horizontal **Reading Guide** positioned at 30% viewport height near typical laptop webcams. |
| **Built-In Script Editor** | Direct typing/pasting, one-click **Clear**, and `.txt` / `.md` file import via native file dialog (`rfd`). Ships with a starter script on first launch. |
| **Frameless, Draggable & 8-Way Resize** | Borderless window with a draggable top bar and 4-edge + 4-corner resize handles (minimum size `320×140`). |
| **Global Hotkeys** | Control Play/Pause, scroll speed, and Reset while PowerPoint or another presentation window holds focus. |

<a id="en-tutorial"></a>
### Tutorial & Usage

#### 1. Installation

**Option A — Prebuilt Binary (Recommended)**
1. Download `teleprompter.exe` (and `SHA256SUMS.txt` to verify checksums) from [Releases](../../releases).
2. Run `teleprompter.exe` directly — no installer or runtime needed. A starter script is preloaded on first launch.

**Option B — Build from Source**
Requires a Rust toolchain (`cargo`) on Windows:

```powershell
git clone https://github.com/Asharuu/Telepromter.git
cd Telepromter
cargo test
cargo build --release
```

The release executable is built at `target\release\teleprompter.exe`.

#### 2. Basic Scenario: Load a Script & Start Reading

1. Launch `teleprompter.exe`.
2. Click **`Edit Teks`** on the right side of the top bar.
3. Type or paste your script, or click **`Muat .txt`** to import a `.txt` / `.md` file.
4. Click **`Selesai & Buka Prompter`**.
5. Drag the top bar to place the window near the top of your screen right beneath your webcam to maintain natural eye contact.
6. Click **`▶ Play`** (or press `Space` / double-click the viewport) to begin scrolling, then dial in **Speed** (`px/s`) and **Font** (`pt`).

#### 3. Advanced Scenario: PowerPoint Presentation + OBS Screen Recording

1. Confirm the top-bar status chips show **`OBS Hidden: ON`** (green) and **`Pin: ON`**.
2. Open **OBS Studio** (Display Capture or Window Capture) and check the preview — the Stealth Teleprompter window will not appear in the capture output.
3. *(Optional)* Click **`BG: Transparan`** or lower the **Opasitas** slider so slide content remains visible behind the text.
4. Pick a scroll direction on the bottom bar:
   - **`↑ Naik`** for long multi-paragraph speaker notes.
   - **`← Kiri`** for a compact single-line running ticker along the top of the monitor.
5. Switch focus to **PowerPoint Slide Show** and control scrolling hands-free using Global Hotkeys:
   - `Ctrl + Alt + Space` — Play / Pause
   - `Ctrl + Alt + ↑` / `↓` — Speed up / slow down (`±10 px/s`)
   - `Ctrl + Alt + R` — Reset script to the beginning

#### 4. Failsafe & Troubleshooting

| Symptom | Common Cause | Resolution |
| :--- | :--- | :--- |
| **Global hotkeys do not respond** | Another Windows app already registered the same `Ctrl + Alt + ...` combination. | Close the conflicting app, or focus the teleprompter window and use local keys (`Space`, `↑`, `↓`, `R`). |
| **Window still appears in OBS** | Windows version is older than Windows 10 2004 (build 19041), or `OBS Hidden` is toggled `OFF`. | Ensure the **`OBS Hidden: ON`** chip is green on Windows 10 2004+ / Windows 11. Hover the chip to inspect any Win32 error returned by `SetWindowDisplayAffinity`. |
| **Corrupted layout or unwanted saved settings** | Saved JSON state contains unexpected values. | Delete `%APPDATA%\StealthTeleprompter\config.json` and relaunch to restore defaults. |

<a id="en-shortcuts"></a>
### Shortcuts & Configuration

#### Global Hotkeys (Active While Another App Has Focus)

| Shortcut | Scope | Action |
| :--- | :--- | :--- |
| `Ctrl + Alt + Space` | Global | Play / Pause scrolling |
| `Ctrl + Alt + ↑` | Global | Increase speed (`+10 px/s`) |
| `Ctrl + Alt + ↓` | Global | Decrease speed (`-10 px/s`) |
| `Ctrl + Alt + R` | Global | Reset script position to start |

#### Local Controls (When Teleprompter Window Is Focused)

| Input | Scope | Action |
| :--- | :--- | :--- |
| `Space` or **Double-click viewport** | In-App | Play / Pause scrolling |
| `↑` / `↓` | In-App | Adjust speed (`±10 px/s`) |
| `R` | In-App | Reset script position to start |
| **Mouse Scroll Wheel** (over viewport) | In-App | Manually nudge text position |
| **Drag top bar** | Window | Move frameless window |
| **Drag edges / corners** | Window | 8-way window resize (min `320×140`) |

Settings and script text auto-save to `%APPDATA%\StealthTeleprompter\config.json` (falling back to `teleprompter_config.json` if `APPDATA` is unset).

<a id="en-architecture"></a>
### Architecture & Performance

```text
src/
├── main.rs          # NativeOptions setup (transparent, frameless, always-on-top)
├── app.rs           # Main eframe::App loop, hotkey polling, & debounced auto-save
├── config.rs        # AppConfig serde JSON schema, ScrollDirection, & %APPDATA% persistence
├── scroller.rs      # Pure 4-way scroll physics (decoupled from egui for unit testing)
├── hotkeys.rs       # Best-effort per-key GlobalHotKeyManager registration & polling
├── win_stealth.rs   # Win32 SetWindowDisplayAffinity & GetWindowDisplayAffinity verification
└── ui/
    ├── mod.rs       # #2D2D30 backdrop palette, toggle chips, & 8-way resize handler
    ├── top_bar.rs   # Draggable top bar, OBS Hidden, Pin, BG Transparent, Edit/Prompter
    ├── controls.rs  # Transport, 4-way direction, Loop, Guide, Speed, Opacity, & Font controls
    ├── viewport.rs  # Vertical/horizontal text layout, reading guide, & auto drop-shadow
    └── editor.rs    # Multiline script editor & native .txt/.md file picker
```

1. **Verified Capture Exclusion ([src/win_stealth.rs](src/win_stealth.rs)):** After calling `SetWindowDisplayAffinity(hwnd, WDA_EXCLUDEFROMCAPTURE)`, the app reads back `GetWindowDisplayAffinity` to confirm DWM actually applied the exclusion rather than assuming success.
2. **Deterministic Scroll Physics ([src/scroller.rs](src/scroller.rs)):** `ScrollState` is decoupled from `egui` and clamps frame delta (`dt.min(0.1)`) so text never jumps across the screen after OS sleep or window dragging.
3. **Low Idle CPU While Paused ([src/app.rs](src/app.rs)):** Requests continuous frames only while `is_playing == true`; when paused, repainting drops to `100 ms` (`10 Hz`) solely to drain global hotkey events.
4. **Debounced Auto-Save ([src/app.rs](src/app.rs), [src/config.rs](src/config.rs)):** Disk writes are debounced every `600 ms` and flushed on `on_exit` so slider drags do not hammer storage.
5. **Compact Release Profile ([Cargo.toml](Cargo.toml)):** Uses `opt-level = 3`, `lto = true`, `codegen-units = 1`, `strip = true`, `panic = "abort"`, and `#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]` so no console window opens.

<a id="en-faq"></a>
### FAQ

**Does Stealth Teleprompter support macOS or Linux?**
The `egui` UI compiles cross-platform, but capture exclusion (`WDA_EXCLUDEFROMCAPTURE`) is a Windows 10 (2004+) / Windows 11 Win32 API. On other platforms, stealth mode reports unsupported.

**Where are my script and preferences saved?**
Automatically in `%APPDATA%\StealthTeleprompter\config.json` (or `teleprompter_config.json` in the working directory if `APPDATA` is unavailable).

**Does the app require internet access or send telemetry?**
No. Everything runs 100% locally with zero network requests.

**What happens if one global hotkey conflicts with another program?**
[src/hotkeys.rs](src/hotkeys.rs) registers each shortcut independently on a best-effort basis, so a single conflict does not disable the remaining shortcuts.

---

<a id="bahasa-indonesia"></a>
## Bahasa Indonesia

**[Fitur Utama](#id-fitur) · [Tutorial](#id-tutorial) · [Shortcut](#id-shortcut) · [Arsitektur](#id-arsitektur) · [FAQ](#id-faq)**

<a id="id-fitur"></a>
### Fitur Utama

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

<a id="id-tutorial"></a>
### Tutorial & Penggunaan

#### 1. Instalasi

**Opsi A — Unduh Binary Siap Pakai (Disarankan)**
1. Unduh `teleprompter.exe` (dan `SHA256SUMS.txt` untuk verifikasi checksum) dari halaman [Releases](../../releases).
2. Jalankan langsung tanpa instalasi. Saat pertama kali dibuka, aplikasi menampilkan naskah contoh bawaan yang bisa langsung dicoba.

**Opsi B — Build dari Source**
Pastikan toolchain Rust (`cargo`) sudah terpasang di Windows:

```powershell
git clone https://github.com/Asharuu/Telepromter.git
cd Telepromter
cargo test
cargo build --release
```

File executable hasil kompilasi tersimpan di `target\release\teleprompter.exe`.

#### 2. Skenario Dasar: Memasukkan Naskah & Mulai Membaca

1. Jalankan `teleprompter.exe`.
2. Klik tombol **`Edit Teks`** di pojok kanan bar atas.
3. Ketik atau paste naskah presentasi, atau klik **`Muat .txt`** untuk membuka file `.txt` / `.md`.
4. Klik **`Selesai & Buka Prompter`**.
5. Geser jendela ke bagian atas layar (tepat di bawah webcam laptop) agar arah pandang mata tetap natural.
6. Tekan **`▶ Play`** (atau `Space` / double-click kanvas) untuk mulai scrolling, lalu sesuaikan **Speed** (`px/s`) dan **Font** (`pt`) pada panel bawah.

#### 3. Skenario Lanjutan: Presentasi PowerPoint + Rekam Layar OBS

1. Pastikan indikator di bar atas berstatus **`OBS Hidden: ON`** (hijau) dan **`Pin: ON`**.
2. Buka **OBS Studio** (Display Capture atau Window Capture) dan cek preview — jendela Stealth Teleprompter tidak muncul di preview OBS.
3. *(Opsional)* Klik **`BG: Transparan`** atau turunkan slider **Opasitas** agar slide di belakang teks tetap terlihat jelas.
4. Pilih arah gerakan di panel bawah:
   - **`↑ Naik`** untuk membaca naskah paragraf panjang.
   - **`← Kiri`** jika ingin mode *running text* tipis di bagian atas layar.
5. Masuk ke **PowerPoint Slide Show** dan kendalikan teleprompter tanpa memindahkan fokus lewat Global Hotkeys:
   - `Ctrl + Alt + Space` — Play / Pause
   - `Ctrl + Alt + ↑` / `↓` — Percepat atau perlambat scroll (`±10 px/s`)
   - `Ctrl + Alt + R` — Kembalikan naskah ke posisi awal

#### 4. Failsafe & Penanganan Masalah

| Gejala | Penyebab Umum | Solusi |
| :--- | :--- | :--- |
| **Global hotkey tidak merespons** | Kombinasi `Ctrl + Alt + ...` sudah dipakai aplikasi lain di Windows. | Tutup aplikasi yang bentrok, atau klik jendela teleprompter dan gunakan shortcut lokal (`Space`, `↑`, `↓`, `R`). |
| **Jendela masih muncul di OBS** | Versi Windows lebih lama dari Windows 10 2004 (build 19041) atau mode `OBS Hidden` sedang `OFF`. | Pastikan chip **`OBS Hidden: ON`** berwarna hijau pada Windows 10 2004+ / Windows 11. Arahkan kursor ke chip tersebut untuk melihat pesan error Win32 jika gagal. |
| **Teks terpotong atau konfigurasi bermasalah** | File konfigurasi tersimpan dengan nilai yang tidak diinginkan. | Hapus `%APPDATA%\StealthTeleprompter\config.json` lalu jalankan ulang aplikasi untuk kembali ke default. |

<a id="id-shortcut"></a>
### Shortcut & Konfigurasi

#### Global Hotkeys (Aktif Saat PowerPoint / Aplikasi Lain Fokus)

| Shortcut | Cakupan | Aksi |
| :--- | :--- | :--- |
| `Ctrl + Alt + Space` | Global | Play / Pause scrolling |
| `Ctrl + Alt + ↑` | Global | Percepat scroll (`+10 px/s`) |
| `Ctrl + Alt + ↓` | Global | Perlambat scroll (`-10 px/s`) |
| `Ctrl + Alt + R` | Global | Reset posisi naskah ke awal |

#### Kontrol Lokal (Saat Jendela Teleprompter Fokus)

| Input | Cakupan | Aksi |
| :--- | :--- | :--- |
| `Space` atau **Double-click kanvas** | In-App | Play / Pause scrolling |
| `↑` / `↓` | In-App | Tambah / kurangi kecepatan (`±10 px/s`) |
| `R` | In-App | Reset posisi naskah ke awal |
| **Scroll Wheel Mouse** (di atas kanvas) | In-App | Geser posisi teks secara manual (nudge) |
| **Drag bar atas** | Jendela | Pindahkan posisi jendela |
| **Drag tepi / sudut jendela** | Jendela | Ubah ukuran jendela (8 arah, min `320×140`) |

Naskah dan pengaturan disimpan otomatis ke `%APPDATA%\StealthTeleprompter\config.json` (atau `teleprompter_config.json` di folder kerja jika `APPDATA` tidak tersedia).

<a id="id-arsitektur"></a>
### Arsitektur & Performa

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

1. **Verifikasi Stealth Capture ([src/win_stealth.rs](src/win_stealth.rs)):** Setelah memanggil `SetWindowDisplayAffinity(hwnd, WDA_EXCLUDEFROMCAPTURE)`, aplikasi membaca ulang status lewat `GetWindowDisplayAffinity` untuk memastikan flag benar-benar diterapkan oleh DWM Windows.
2. **Fisika Scroll Deterministik ([src/scroller.rs](src/scroller.rs)):** `ScrollState` dipisahkan sepenuhnya dari `egui` dan membatasi delta waktu (`dt.min(0.1)`) agar teks tidak melompat jauh setelah OS sleep atau saat jendela di-drag.
3. **Penggunaan CPU Rendah Saat Pause ([src/app.rs](src/app.rs)):** Aplikasi hanya meminta repaint penuh saat `is_playing == true`. Saat dijeda, loop turun ke interval `100 ms` (`10 Hz`) hanya untuk memeriksa event global hotkey.
4. **Debounced Auto-Save ([src/app.rs](src/app.rs), [src/config.rs](src/config.rs)):** Perubahan slider atau teks tidak langsung ditulis ke disk di setiap frame, melainkan di-debounce setiap `600 ms` dan disimpan ulang saat keluar (`on_exit`).
5. **Profil Rilis Minimalis ([Cargo.toml](Cargo.toml)):** Dikonfigurasi dengan `opt-level = 3`, `lto = true`, `codegen-units = 1`, `strip = true`, `panic = "abort"`, serta `#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]` sehingga tidak memunculkan jendela konsol.

<a id="id-faq"></a>
### FAQ

**Apakah aplikasi ini bisa berjalan di macOS atau Linux?**
Kode UI berbasis `egui` bersifat lintas platform, tetapi fitur utama anti-record (`WDA_EXCLUDEFROMCAPTURE`) bergantung pada Win32 API di Windows 10 (versi 2004+) dan Windows 11. Di platform lain, mode stealth akan mengembalikan pesan tidak didukung.

**Di mana naskah dan pengaturan saya disimpan?**
Secara otomatis di `%APPDATA%\StealthTeleprompter\config.json` (atau `teleprompter_config.json` di folder kerja jika variabel `APPDATA` tidak tersedia).

**Apakah aplikasi ini membutuhkan koneksi internet atau mengirim data keluar?**
Tidak. Seluruh proses berjalan 100% lokal di perangkat tanpa telemetri maupun permintaan jaringan.

**Bagaimana jika satu global hotkey bentrok dengan aplikasi lain?**
Pendaftaran hotkey di [src/hotkeys.rs](src/hotkeys.rs) dilakukan secara *best-effort* per tombol, sehingga konflik pada satu shortcut tidak mematikan shortcut lainnya.

---

<p align="center"><em>“Built to keep your focus on the presentation — not on the teleprompter window.”</em></p>

## License

MIT — see [LICENSE](LICENSE).
