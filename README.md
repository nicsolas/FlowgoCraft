<p align="center">
  <img src="packaging/icon.png" alt="FlowgoCraft Icon" width="128" height="128" />
</p>

<h1 align="center">FlowgoCraft</h1>

<p align="center">
  A <strong>cross-platform, fast, and open-source</strong> editor and runner for structured flowcharts, written in <strong>Rust</strong> (<code>eframe</code> / <code>egui</code>) and <strong>100% compatible with Flowgorithm v3 <code>.fprg</code> files</strong> — available natively on Windows, macOS, Linux, and in the browser via <strong>WebAssembly (WASM)</strong>.
</p>

<p align="center">
  <a href="https://nicsolas.github.io/FlowgoCraft/"><img src="https://img.shields.io/badge/▶_Try_FlowgoCraft_Online-Web_App_(WASM)-2ea44f?style=for-the-badge&logo=webassembly&logoColor=white" alt="Try FlowgoCraft Online" /></a>
  <a href="https://github.com/nicsolas/FlowgoCraft/releases/latest"><img src="https://img.shields.io/github/v/release/nicsolas/FlowgoCraft?style=for-the-badge&label=Download&color=0969da" alt="Latest Release" /></a>
</p>

<p align="center">
  <a href="https://nicsolas.github.io/FlowgoCraft/?lang=en">🌐 Open Web App (English)</a>
  &nbsp;·&nbsp;
  <a href="https://nicsolas.github.io/FlowgoCraft/?lang=it">🇮🇹 Apri Web App (Italiano)</a>
  &nbsp;·&nbsp;
  <a href="https://nicsolas.github.io/FlowgoCraft/?exam=1">🔒 Exam Mode Online</a>
  &nbsp;·&nbsp;
  <a href="https://github.com/nicsolas/FlowgoCraft/actions/workflows/ci.yml"><img src="https://github.com/nicsolas/FlowgoCraft/actions/workflows/ci.yml/badge.svg" alt="CI" valign="middle" /></a>
</p>

---

Designed for **high schools**, universities, and students who want to learn and "craft" algorithms without being locked into Windows or outdated software.

## Preview

### 2D Matrices with real-time Variables table
Native `Integer mat[3][3]` declaration, `mat[i][j]` indexing, `Rows(mat)` / `Cols(mat)` functions, and an **interactive 2D grid** that fills cell by cell during step-by-step execution.

![FlowgoCraft — 2D Matrices and Variables Window](docs/screenshots/matrix-2d.png)

### Synchronized source code generation (Python, C, C++, Java, JS, C#, Rust, Go, Pseudocode)
Real-time translation with synchronized highlighting between the flowchart block and the corresponding line of code.

![FlowgoCraft — Synchronized Code Window](docs/screenshots/codegen.png)

### Exam Mode (`--exam`) for school labs
Locks code generation, C++ import, built-in examples, AI/MCP server, and network access, displaying a red **`EXAM MODE`** badge clearly visible to the teacher.

![FlowgoCraft — Exam Mode](docs/screenshots/exam-mode.png)

---

## Why choose FlowgoCraft over the original Flowgorithm

| Feature | Original Flowgorithm | FlowgoCraft |
| --- | :---: | :---: |
| **Native Windows, macOS (Apple Silicon & Intel), Linux & Web (WASM / Offline PWA)** | Windows only | **All 3 native + Offline PWA** |
| **Bilingual UI & CLI (Italian / English)** | Restart required | **Live IT/EN toggle + `--lang`** |
| **Time-Travel Debugging (`Step Back`, 300-step history)** | No | **Yes (`Shift+F10` / `Alt+←`)** |
| **Live Static Analyzer (diagnostic badges, Problems tab, Find `Ctrl+F`, Safe Rename `F2`)** | No | **Yes** |
| **Shareable `#share=...` Exercise URLs (zero backend)** | No | **Yes (1-click copy & Web auto-load)** |
| **Native 2D Matrices (`mat[i][j]`, `Rows`, `Cols`, Variables grid)** | No | **Yes (100% backward-compatible)** |
| **Flowgorithm v3 File I/O (`Open`, `Read`, `Write`, `Close`, `EOF()`)** | Yes | **Yes (in-memory virtual filesystem)** |
| **Call Stack viewer for functions & recursion** | No | **Yes (inspect any active frame)** |
| **Canvas drag-and-drop, collapsible subtrees, Zoom-to-Fit (`Ctrl+0`) & Minimap** | No | **Yes** |
| **Modified cell highlighting + Trace Table (CSV)** | No | **Yes** |
| **Auto-Grader v2 (weights, Real tolerance, patterns, CSV & HTML class report)** | No | **Yes (GUI + CLI `--grade`)** |
| **Extended `.fclr` theme editor (gradients, opacity, SVG gradient export)** | Limited | **Yes (127+ searchable themes)** |
| **Printable HTML/PDF sheet + 2× HD PNG download for Classroom** | No | **Yes** |
| **No-admin installation / Portable mode** | No | **Yes** |
| **`.fprg` XML file compatibility** | Yes | **100% compatible** |
| **Exam Mode (`--exam` / `?exam=1`) for in-class tests** | No | **Yes (blocks Codegen, C++/Python, Share, AI/MCP)** |
| **Import C++ (`.cpp`) & Python (`.py`) code into flowchart** | No | **Yes (including vectors and 2D matrices)** |
| **Open-source (MIT License) with automatic updates & CI** | No | **Yes** |

> **100% backward compatibility guaranteed**: if a flowchart only uses scalar variables and 1D arrays, the `.fprg` file saved by FlowgoCraft is **identical to the Flowgorithm v3 standard** (no extra XML attributes) and opens seamlessly in the original Flowgorithm.

---

## Download and Quick Install

Download the package for your operating system from the **[GitHub Releases](https://github.com/nicsolas/FlowgoCraft/releases/latest)** page:

### Windows (`x86_64` and `ARM64`)
1. Download **`flowgocraft-windows-x86_64.zip`** (Intel/AMD 64-bit) or **`flowgocraft-windows-aarch64.zip`** (Windows on ARM / Snapdragon) and extract it.
2. **Full installation** *(no administrator privileges required)*: double-click `install.bat` (creates Desktop/Start Menu shortcuts and associates `.fprg` files).
3. **Portable mode** *(ideal for USB drives or locked-down PCs)*: double-click `flowgocraft.exe`.

### macOS (`Apple Silicon ARM64` and `Intel x86_64`)
1. Download **`flowgocraft-macos-aarch64.tar.gz`** (Apple M1/M2/M3/M4 Macs) or **`flowgocraft-macos-x86_64.tar.gz`** (Intel Macs) and extract it.
2. **Install to `~/Applications`** *(without `sudo`)*: open Terminal in the extracted folder and run `./install.sh`.
3. **Portable mode**: `./flowgocraft`.

### Linux (`x86_64` and `ARM64`)
1. Download **`flowgocraft-linux-x86_64.tar.gz`** (Intel/AMD 64-bit) or **`flowgocraft-linux-aarch64.tar.gz`** (ARM64: Raspberry Pi, ARM laptops, Chromebooks) and extract it.
2. **Full installation** *(icon + app menu + Desktop + `.fprg` file association)*: `./install.sh`.
3. **Portable mode**: `./flowgocraft`.

### Android (`ARM64` Native APK)
1. Download **`flowgocraft-android-arm64.apk`** on your Android phone or tablet (Android 8.0+).
2. Tap the downloaded APK to install (enable "Install unknown apps" if prompted).
3. Features a dedicated touch-first mobile interface (bottom navigation for Flowchart, Console, Variables/Trace, Code, Turtle/Problems, contextual block action bar, and built-in project manager).

### iOS / iPadOS (`ARM64` Unsigned IPA)
1. Download **`flowgocraft-ios-arm64.ipa`** (iOS 15.0+, Metal/`wgpu` native backend).
2. Sideload and sign via **AltStore**, **SideStore**, **Sideloadly**, or **TrollStore** (or re-sign with an Apple Developer certificate).
3. Uses the same touch-first mobile interface, with saved `.fprg`/`.svg`/`.html` files visible directly in the iOS **Files** app.

### WebAssembly (Browser / Offline PWA on GitHub Pages)
Run FlowgoCraft directly in any modern browser or Chromebook without installation (deployed automatically via `.github/workflows/pages.yml` using `trunk`, with full **PWA offline support** via `manifest.webmanifest` + `sw.js`).
- Supports URL query parameters (`?lang=en`, `?lang=it`, `?exam=1`) and zero-backend **shareable flowchart links** (`#share=...`).
- Settings, language, and session autosave persist in browser `localStorage`; opening and saving `.fprg`, `.cpp`, `.py`, `.fctest.json`, `.svg`, `.html`, and `.csv` files use native browser upload/download.

---

## Key Features

- **Structured flowcharts (`Start → End`)**: direct insertion by clicking on arrows, **drag-and-drop block reordering**, **collapsible `If`/`While`/`For`/`Do` subtrees**, **Zoom-to-Fit (`Ctrl+0`)**, overlap-free automatic tree layout, **interactive Minimap overlay**, Undo/Redo (`Ctrl+Z`/`Ctrl+Y`), **Find Block (`Ctrl+F`)**, and **Safe Rename Variable (`F2`)**.
- **Bilingual Italian / English interface & CLI**: switch between **IT** and **EN** on the fly from the menu/status bar (persisted automatically) or pass `--lang it|en` on the command line (or `?lang=it|en` in the browser).
- **All Flowgorithm v3 statements + 2D Matrices + File I/O**: `Declare` (`Integer`, `Real`, `String`, `Boolean`, `1D Array`, and **`2D Matrix`**), `Assign`, `Input`, `Output`, `If`, `While`, `Do`, `For`, `Call` and user-defined functions, `Comment`, `Breakpoint` (including conditional), **Turtle Graphics** (`Forward`, `Turn`, `Home`), and **Flowgorithm v3 File I/O** (`Open`, `Read`, `Write`, `Close`, `EOF()` on an in-memory virtual filesystem).
- **Time-Travel Debugging (`Step Back`)**: step backwards (`Shift+F10` / `Alt+←`) across variables, loops, recursion, inputs, turtle paths, and virtual files (up to 300 snapshots).
- **Live Static Analyzer & Linter**: real-time error/warning badges on canvas blocks plus a **Problems** panel with click-to-jump navigation.
- **`.fprg` XML format + C++ (`.cpp`) & Python (`.py`) import + Shareable Links (`#share=...`)**: open and save in the official `.fprg` format, import C++ or Python code directly into structured flowcharts (GUI & CLI), and copy compact `#share=...` URLs with one click.
- **Exam Mode (`--exam` / `?exam=1`)**: built for school computer labs. Disables the code generation window, C++/Python import, share links, built-in examples, MCP server, and network checks, showing a red **`EXAM MODE`** badge visible at a glance to the teacher.
- **Auto-Grader v2 (`.fctest.json`)**: available in both GUI (`Program → Automated Tests (Auto-Grader)…`) and CLI (`--grade`):
  - Per-test **weights** (points) and weighted percentage scoring.
  - **`Real` floating-point tolerance**, **exact output matching**, and **wildcard/pattern matching**.
  - Batch-grade an entire class and export **CSV** (`--csv`) or a standalone weighted **HTML class report** (`--html` and 1-click GUI export).
- **Interactive panels**:
  - **Variables, Call Stack & Virtual Files**: inspect the full **Call Stack** during nested or recursive function calls, color-coded cards by type, 1D arrays, **2D table grids** for matrices, **real-time highlighting of the last modified cell/variable**, and **Virtual Files** for File I/O testing.
  - **Trace Table (`Trace`)**: automatically records the step-by-step evolution of variables and output, with 1-click **CSV** export.
  - **Console**: speech-bubble or plain-text mode with an integrated input bar.
  - **Code Window**: real-time code generation in **Python, C, C++, Java, JavaScript, C#, Rust, Go, and Pseudocode** with block-synchronized highlighting.
  - **Turtle Graphics**: vector rendering of drawn paths.
  - **Problems**: live static diagnostics list with click-to-jump.
- **Google Classroom export**: clean `.svg` vector export (including **multi-stop linear gradients** and custom block styles) + **printable `.html` sheet** with flowchart, Trace Table, Console, and built-in **Print / Save PDF** and **Download PNG (2× HD)** buttons.
- **Extended `.fclr` Theme Editor & 127+ bundled color schemes**: live search and Light/Dark filter, custom Start/End terminator colors, per-block multi-stop gradients, opacity controls, and optional canvas background images (desktop).
- **Built-in educational examples + Teacher Kit (`examples/`)**: *Even or Odd*, *Sum of the first N numbers*, *Maximum of N numbers*, *Grade Average (1D Array)*, *2D Matrix (3×3 Diagonal)*, and *Turtle Star*.
- **Built-in MCP server (`--mcp`)**: optional desktop stdio server to connect external AI assistants while studying at home (automatically disabled in Exam Mode).

---

## Documentation for Schools and Teachers

- **[Teacher's Guide](docs/TEACHERS_GUIDE.md)** *(in English)*: Flowgorithm migration, Chromebook/PWA offline setup, `#share=...` exercise links, Exam Mode, and Auto-Grader v2.
- **[Guida per Docenti e Tecnici di Laboratorio](docs/GUIDA_DOCENTI.md)** *(in Italian)*: migrate from Flowgorithm in 2 minutes, configure Exam Mode (`--exam`), Auto-Grader `--grade`, and automated test grading.
- **[Contributing](CONTRIBUTING.md)**: bug reports, educational proposals, and development.

---

## Command-Line Usage

```bash
# Normal launch (optionally opening a .fprg or .cpp file, or forcing IT/EN language)
flowgocraft [--lang it|en] [example.fprg]

# Launch locked in Exam Mode (ideal for school computer labs)
flowgocraft --exam [exam_template.fprg]

# Run a .fprg flowchart or .cpp source from the terminal
flowgocraft --cli examples/01_somma_n.fprg

# Auto-Grader v2: grade an entire class and export CSV and/or weighted HTML report
flowgocraft --grade examples/01_somma_n.fctest.json submissions/*.fprg --csv grades.csv --html class_report.html

# Batch-validate a folder of .fprg / .cpp submissions
flowgocraft --check submissions/*.fprg

# Start the MCP server over stdio
flowgocraft --mcp
```

---

## Building from Source

Requires the stable Rust toolchain (`rustup`).

### Desktop (Windows / macOS / Linux)
```bash
cargo build --release
./target/release/flowgocraft
```

### WebAssembly (Browser via Trunk)
```bash
rustup target add wasm32-unknown-unknown
cargo install trunk

# Local development server at http://127.0.0.1:8080
trunk serve

# Production bundle (matches GitHub Pages workflow)
trunk build --release --public-url /FlowgoCraft/
```

### Tests, Quality Checks & CI
Every push and pull request runs automated CI (`.github/workflows/ci.yml`) across Ubuntu, Windows, and macOS:

```bash
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test

# Verify WebAssembly target
cargo check --target wasm32-unknown-unknown
cargo clippy --target wasm32-unknown-unknown -- -D warnings
```

---

## License

Distributed under the **[MIT](LICENSE) license** — free and open-source for personal, educational, and institutional use.
