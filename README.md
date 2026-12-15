<p align="center">
  <img src="packaging/icon.png" alt="FlowgoCraft Icon" width="128" height="128" />
</p>

<h1 align="center">FlowgoCraft</h1>

<p align="center">
  A <strong>cross-platform, fast, and open-source</strong> editor and runner for structured flowcharts, written in <strong>Rust</strong> (<code>eframe</code> / <code>egui</code>) and <strong>100% compatible with Flowgorithm v3 <code>.fprg</code> files</strong>.
</p>

---

Designed for **high schools**, universities, and students who want to learn and "craft" algorithms without being locked into Windows or outdated software.

## Preview

### 2D Matrices with real-time Variables table
Native `Integer mat[3][3]` declaration, `mat[i][j]` indexing, `Rows(mat)` / `Cols(mat)` functions, and an **interactive 2D grid** that fills cell by cell during step-by-step execution.

![FlowgoCraft — 2D Matrices and Variables Window](docs/screenshots/matrix-2d.png)

### Synchronized source code generation (Python, C++, Java, JS, C#, Pseudocode)
Real-time translation with synchronized highlighting between the flowchart block and the corresponding line of code.

![FlowgoCraft — Synchronized Code Window](docs/screenshots/codegen.png)

### Exam Mode (`--exam`) for school labs
Locks code generation, C++ import, built-in examples, AI/MCP server, and network access, displaying a red **`EXAM MODE`** badge clearly visible to the teacher.

![FlowgoCraft — Exam Mode](docs/screenshots/exam-mode.png)

---

## Why choose FlowgoCraft over the original Flowgorithm

| Feature | Original Flowgorithm | FlowgoCraft |
| --- | :---: | :---: |
| **Native Windows, macOS (Apple Silicon & Intel), and Linux** | Windows only | **All 3 native** |
| **Native 2D Matrices (`mat[i][j]`, `Rows`, `Cols`, Variables grid)** | No | **Yes (100% backward-compatible)** |
| **Modified cell highlighting + Trace Table (CSV)** | No | **Yes** |
| **Auto-Grader for teachers (GUI + CLI `--grade` with CSV report)** | No | **Yes** |
| **Printable HTML/PDF sheet + 2× HD PNG download for Classroom** | No | **Yes** |
| **No-admin installation / Portable mode** | No | **Yes** |
| **`.fprg` XML file compatibility** | Yes | **100% compatible** |
| **Exam Mode (`--exam`) for in-class tests** | No | **Yes (blocks Codegen, C++, AI/MCP)** |
| **Import C++ code (`.cpp`) into flowchart** | No | **Yes (including vectors and 2D matrices)** |
| **Open-source (MIT License) with automatic updates** | No | **Yes** |

> **100% backward compatibility guaranteed**: if a flowchart only uses scalar variables and 1D arrays, the `.fprg` file saved by FlowgoCraft is **identical to the Flowgorithm v3 standard** (no extra XML attributes) and opens seamlessly in the original Flowgorithm.

---

## Download and Quick Install

Download the package for your operating system from the **[GitHub Releases](https://github.com/nicsolas/FlowgoCraft/releases/latest)** page:

### Windows (`x86_64`)
1. Download **`flowgocraft-windows-x86_64.zip`** and extract it.
2. **Full installation** *(no administrator privileges required)*: double-click `install.bat` (creates Desktop/Start Menu shortcuts and associates `.fprg` files).
3. **Portable mode** *(ideal for USB drives or locked-down PCs)*: double-click `flowgocraft.exe`.

### macOS (`Apple Silicon M1–M4` and `Intel`)
1. Download **`flowgocraft-macos-aarch64.tar.gz`** (Apple M1/M2/M3/M4 Macs) or **`flowgocraft-macos-x86_64.tar.gz`** (Intel Macs) and extract it.
2. **Install to `~/Applications`** *(without `sudo`)*: open Terminal in the extracted folder and run `./install.sh`.
3. **Portable mode**: `./flowgocraft`.

### Linux (`x86_64`)
1. Download **`flowgocraft-linux-x86_64.tar.gz`** and extract it.
2. **Full installation** *(icon + app menu + Desktop + `.fprg` file association)*: `./install.sh`.
3. **Portable mode**: `./flowgocraft`.

---

## Key Features

- **Structured flowcharts (`Start → End`)**: direct insertion by clicking on arrows, overlap-free automatic tree layout, zoom (`50%–200%`), Undo/Redo (`Ctrl+Z`/`Ctrl+Y`), and Cut/Copy/Paste.
- **All Flowgorithm statements + 2D Matrices**: `Declare` (`Integer`, `Real`, `String`, `Boolean`, `1D Array`, and **`2D Matrix`**), `Assign`, `Input`, `Output`, `If`, `While`, `Do`, `For`, `Call` and user-defined functions, `Comment`, `Breakpoint` (including conditional), and **Turtle Graphics** (`Forward`, `Turn`, `Home`).
- **`.fprg` XML format + C++ import (`.cpp`)**: open and save in the official `.fprg` format, direct import of C++ source files (`File → Import C++ code (.cpp)…`, including `int m[r][c]` matrices), and backward compatibility with `.flow`.
- **Exam Mode (`--exam`)**: built for school computer labs. Disables the code generation window, C++ import, built-in examples, MCP server, and network checks, showing a red **`EXAM MODE`** badge visible at a glance to the teacher.
- **Auto-Grader / Automated tests (`.fctest.json`)**: available both in the GUI (`Program → Automated Tests (Auto-Grader)…`) and via CLI (`--grade`), allowing teachers to automatically grade all `.fprg` student submissions in a class and export results to CSV.
- **Interactive panels**:
  - **Variables Window**: color-coded cards by type with 1D array support, **2D table grid** for matrices, and **real-time highlighting of the last modified cell/variable**.
  - **Trace Table (`Trace`)**: automatically records the step-by-step evolution of variables and output, with 1-click **CSV** export.
  - **Console**: speech-bubble or plain-text mode with an integrated input bar.
  - **Code Window**: real-time code generation in **Python, C++, Java, JavaScript, C#, and Pseudocode** with block-synchronized highlighting.
  - **Turtle Graphics**: vector rendering of drawn paths.
- **Google Classroom export**: clean `.svg` vector export + **printable `.html` sheet** with flowchart, Trace Table, Console, and built-in **Print / Save PDF** and **Download PNG (2× HD)** buttons.
- **Built-in educational examples + Teacher Kit (`examples/`)**: *Even or Odd*, *Sum of the first N numbers*, *Maximum of N numbers*, *Grade Average (1D Array)*, *2D Matrix (3×3 Diagonal)*, and *Turtle Star*.
- **127+ `.fclr` color schemes** included (with persistent theme selection).
- **Built-in MCP server (`--mcp`)**: optional, to connect external AI assistants while studying at home (automatically disabled in Exam Mode).

---

## Documentation for Schools and Teachers

- **[Guide for Teachers and Lab Technicians](docs/GUIDA_DOCENTI.md)** *(in Italian)*: migrate from Flowgorithm in 2 minutes, configure Exam Mode (`--exam`), Auto-Grader `--grade`, and automated test grading.
- **[Contributing](CONTRIBUTING.md)**: bug reports, educational proposals, and development.

---

## Command-Line Usage

```bash
# Normal launch (optionally opening a .fprg or .cpp file)
flowgocraft [example.fprg]

# Launch locked in Exam Mode (ideal for school computer labs)
flowgocraft --exam [exam_template.fprg]

# Run a .fprg flowchart or .cpp source from the terminal
flowgocraft --cli examples/01_somma_n.fprg

# Auto-Grader: automatically grade the entire class and export grades.csv
flowgocraft --grade examples/01_somma_n.fctest.json examples/01_somma_n.fprg --csv grades.csv

# Batch-validate a folder of .fprg submissions
flowgocraft --check submissions/*.fprg

# Start the MCP server over stdio
flowgocraft --mcp
```

---

## Building from Source

Requires the stable Rust toolchain (`rustup`).

```bash
cargo build --release
./target/release/flowgocraft
```

Tests and quality checks:

```bash
cargo test
cargo clippy --all-targets -- -D warnings
```

---

## License

Distributed under the **[MIT](LICENSE) license** — free and open-source for personal, educational, and institutional use.
