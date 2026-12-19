# Teacher & Lab Technician Guide

This guide explains how to adopt **FlowgoCraft** in a school computer lab, Chromebook cart, or university introductory programming course in under 5 minutes — without rewriting your existing teaching materials.

> Looking for the Italian version? See [`GUIDA_DOCENTI.md`](GUIDA_DOCENTI.md).

---

## 1. Migrating from Original Flowgorithm in 2 Minutes

- **100% `.fprg` compatibility**: Every existing Flowgorithm v3 exercise opens, edits, runs, and saves immediately with zero conversion. Flowcharts using scalar variables and 1D arrays save byte-compatible `.fprg` XML with no extra attributes, so files still round-trip cleanly with the original Flowgorithm.
- **No student left behind at home**: FlowgoCraft runs natively on **Windows, macOS (Apple Silicon M1–M4 & Intel), Linux**, and directly in any modern **Web Browser / Chromebook** via WebAssembly (WASM).
- **Live bilingual interface & CLI**: Switch between **English** and **Italian** at any time from the menu/status bar (persisted automatically), pass `--lang en` / `--lang it` on the command line, or use `?lang=en` / `?lang=it` in the Web App URL.
- **Classroom-ready exports**: Canvas rendering, `.svg` vector exports, and printable `.html` hand-in sheets (with built-in **Print / Save PDF** and **2× HD PNG** download buttons) are completely watermark-free and ready for Google Classroom, Moodle, or Canvas.

---

## 2. Desktop Lab Installation (Zero Admin Privileges)

FlowgoCraft ships as a **single native executable** with no external runtime dependencies (no .NET Framework, Java, or Python required).

Download packages from **[GitHub Releases](https://github.com/nicsolas/FlowgoCraft/releases/latest)**:

- **Windows (`x86_64` & `aarch64`)**: Extract `flowgocraft-windows-x86_64.zip` (Intel/AMD) or `flowgocraft-windows-aarch64.zip` (Windows on ARM) and double-click `install.bat` (installs into `%LOCALAPPDATA%\FlowgoCraft` with Desktop/Start Menu shortcuts and `.fprg` file association — no UAC/admin rights needed), or run `flowgocraft.exe` directly in **portable mode** from a USB stick or shared network folder.
- **macOS (`aarch64` & `x86_64`)**: Extract the Apple Silicon or Intel `.tar.gz` archive and run `./install.sh` (creates `~/Applications/FlowgoCraft.app` without `sudo`), or launch `./flowgocraft` portably.
- **Linux (`x86_64` & `aarch64`)**: Extract `flowgocraft-linux-x86_64.tar.gz` (Intel/AMD) or `flowgocraft-linux-aarch64.tar.gz` (ARM64 / Raspberry Pi) and run `./install.sh` (installs into `~/.local/bin` with desktop launcher and `.fprg` MIME association), or run `./flowgocraft` directly.

---

## 3. WebAssembly & Offline Chromebook / Tablet Deployment (PWA)

For Chromebooks, tablets, or locked-down school machines where installing executables is impractical, students can use the **WebAssembly Edition** directly in Chrome, Edge, Firefox, or Safari:

- **Standard (English)**: `https://nicsolas.github.io/FlowgoCraft/?lang=en`
- **Standard (Italian)**: `https://nicsolas.github.io/FlowgoCraft/?lang=it`
- **Locked Exam Mode**: `https://nicsolas.github.io/FlowgoCraft/?exam=1&lang=en`

### Installable PWA & Offline Support
FlowgoCraft Web Edition is a **Progressive Web App (PWA)** backed by a Web App Manifest (`manifest.webmanifest`) and an offline Service Worker (`sw.js`):

1. **First visit (online)**: When a Chromebook or tablet opens FlowgoCraft once while connected, the Service Worker caches the app shell (`index.html`, `manifest.webmanifest`, `icon.png`) and the versioned WebAssembly/JavaScript bundle.
2. **Offline launch**: Subsequent launches — including `?exam=1` and `?lang=en` bookmarks — fall back cleanly to the cached app shell and run **100% locally in the browser** with no internet connection required.
3. **Always up to date when online**: Navigation requests use a **network-first** strategy so new releases arrive automatically whenever devices reconnect, while versioned `.wasm`/`.js`/`.png` assets load **cache-first** for near-instant startup.
4. **Standalone app window**: Students (or ChromeOS IT admins via Google Admin Console managed bookmarks/PWAs) can install FlowgoCraft via the browser's **Install App / Add to Home Screen** prompt to launch it in a distraction-free standalone window.
5. **Local persistence & file I/O**: Preferences, language, and session autosave are stored in browser `localStorage`; opening and saving `.fprg`, `.svg`, `.html`, `.csv`, and `.fctest.json` files work through native browser file pickers and downloads.

---

## 4. Shareable Exercise Links (`#share=...`)

You can distribute starter flowcharts, debugging puzzles, or exam templates as a **single clickable URL** — no `.fprg` file attachments to download or unzip on Google Classroom, Moodle, or Teams.

### URL Format
- **Normal exercise**:
  ```text
  https://nicsolas.github.io/FlowgoCraft/?lang=en#share=<payload>
  ```
- **Locked exam template** (opens the starter flowchart directly inside Exam Mode):
  ```text
  https://nicsolas.github.io/FlowgoCraft/?exam=1&lang=en#share=<payload>
  ```

### How It Works
- The `.fprg` flowchart XML is compressed with Deflate and encoded as URL-safe Base64 directly inside the `#share=...` URL fragment.
- Because the `#fragment` is never transmitted to any web server, exercises and student work remain **100% client-side and privacy-friendly** — and shared links continue working even offline once the PWA is cached.
- **Classroom workflow**: Prepare your starter template (e.g., variable declarations + comments describing the task), generate its share link from FlowgoCraft, and paste the link straight into your LMS assignment. Combine with `?exam=1` for graded labs.

---

## 5. Exam Mode (`--exam` Desktop & `?exam=1` Web)

During in-class assessments on flowcharts, launch FlowgoCraft in **Exam Mode**:

### Desktop CLI
```bash
# Windows
flowgocraft.exe --exam --lang en

# Linux / macOS
flowgocraft --exam --lang en

# Open directly with a starter template
flowgocraft --exam starter_exam.fprg
```

### Web / Chromebook
Open or pin the URL:
```text
https://nicsolas.github.io/FlowgoCraft/?exam=1&lang=en
```

### What Exam Mode Locks
1. **Code Generation window disabled**: Students cannot view or copy automatic translations into Python, C, C++, Java, JavaScript, C#, Rust, Go, or Pseudocode.
2. **Source code import blocked**: Importing `.cpp` (or `.py`) source files to auto-generate a flowchart is disabled.
3. **Built-in examples hidden**: The *Examples* menu is unavailable.
4. **AI / MCP server integration blocked**: Disabled from both the *Help* menu and the `Ctrl+Shift+M` shortcut.
5. **No background network checks**: Automatic update checks are silenced during the test.
6. **Tamper-resistant lock**: When launched via `--exam` (or `?exam=1`), the `Tools → Exam Mode` toggle is **locked** and cannot be disabled from the UI.
7. **Instant visual proctoring cue**: The window title displays `[EXAM MODE]` and a high-contrast red **`EXAM MODE`** badge appears in the top bar so teachers can verify compliance while walking the room.

> **Lab technician tip**: On Windows lab PCs, create a second Desktop shortcut named `FlowgoCraft (Exam)` pointing to `"%LOCALAPPDATA%\FlowgoCraft\flowgocraft.exe" --exam`. On managed Chromebooks, push a pinned bookmark to `https://nicsolas.github.io/FlowgoCraft/?exam=1&lang=en`.

---

## 6. Batch Checking & Auto-Grader v2 (`--check`, `--cli`, `--grade`)

Once you have collected student `.fprg` submissions in a folder (e.g., `submissions/`), you can validate and grade an entire class in seconds from the terminal — or directly inside the GUI.

### Syntax & Block-Count Check (`--check`)
Verify that every `.fprg` file is well-formed XML and inspect each submission's statement count:

```bash
flowgocraft --lang en --check submissions/*.fprg
```

Example output:
```text
OK  ( 14 stmt) submissions/alice_smith.fprg
OK  ( 18 stmt) submissions/bob_jones.fprg
ERR submissions/charlie_lee.fprg: ...
Total: 2 OK, 1 errors
```

### Scripted Execution with Standard Input (`--cli`)
Run any flowchart non-interactively by piping test inputs:

```bash
printf "5\n" | flowgocraft --lang en --cli submissions/alice_smith.fprg
```

Batch-run across an entire folder (Linux / macOS / Git Bash):
```bash
for f in submissions/*.fprg; do
  echo "=== $f ==="
  printf "4\n10\n25\n3\n18\n" | flowgocraft --lang en --cli "$f"
done
```

### Auto-Grader v2 (`--grade`, Weights, Tolerance, CSV & HTML Class Reports)
Build a test suite `.fctest.json` either visually inside FlowgoCraft (`Program → Automated Tests (Auto-Grader)…`) or as a JSON file (see starter suites in [`examples/`](../examples/)).

#### `.fctest.json` Features (Auto-Grader v2)
Each case inside `"cases"` supports:
- `name`: Display name for the test case.
- `inputs`: Ordered list of strings fed to `Input` blocks.
- `expected_contains`: Substrings that must appear in the program output (case-insensitive).
- `expected_last_line` *(optional)*: Exact match for the final trimmed output line (case-insensitive).
- `weight` *(optional, default `1.0`)*: Point weight for weighted grading (`earned_points / max_points` and weighted `%`).
- `numeric_tolerance` *(optional)*: Floating-point tolerance (`|actual - expected| <= tol`) for `Real` numeric results (e.g. `0.01`).
- `expected_exact` *(optional)*: Exact match against the normalized, trimmed multiline output.
- `expected_pattern` *(optional)*: Glob/wildcard & anchored pattern match (e.g. `"*5050$"`).

Example `average_exam.fctest.json`:
```json
{
  "title": "Lab Exam — Weighted Average & Sum",
  "cases": [
    {
      "name": "Single value (n = 1)",
      "inputs": ["1", "10"],
      "expected_contains": ["10"],
      "weight": 1.0
    },
    {
      "name": "Real average with tolerance",
      "inputs": ["3", "7", "8", "9"],
      "expected_contains": ["8.0"],
      "numeric_tolerance": 0.01,
      "weight": 2.5
    },
    {
      "name": "Boundary pattern check",
      "inputs": ["2", "5", "6"],
      "expected_contains": ["5.5"],
      "expected_pattern": "*5.5*",
      "numeric_tolerance": 0.001,
      "weight": 1.5
    }
  ]
}
```

#### Grading an Entire Class from the CLI
Export a spreadsheet-ready **CSV** and/or a standalone printable **HTML Class Report** in one command:

```bash
flowgocraft --lang en --grade average_exam.fctest.json submissions/*.fprg \
  --csv class_results.csv \
  --html class_report.html
```

- **`--csv class_results.csv`**: Opens directly in Excel, LibreOffice Calc, or Google Sheets with pass counts, weighted points, percentage, status, and failure details.
- **`--html class_report.html`**: Generates a self-contained, styled, printable HTML summary table covering the entire class (with per-student weighted scores and per-case breakdowns).
- **GUI & Web support**: Teachers who prefer the graphical interface can open `Program → Automated Tests (Auto-Grader)…`, load a `.fctest.json` suite, select multiple student `.fprg` files, and export the same weighted **HTML Class Report** in one click — on both Desktop and the WebAssembly browser edition.

---

## 7. Built-in Classroom Examples

Outside of Exam Mode, `File → Examples` includes 6 ready-to-project starter algorithms for interactive whiteboards and labs:

1. **Even or Odd** (`If / Else` branching and modulo operator `%`)
2. **Sum of the First N Numbers** (`For` loop + accumulator pattern)
3. **Maximum of N Numbers** (`For` loop + nested `If` comparison)
4. **Grade Average with 1D Array** (dynamic 1D array declaration, loading loop, average)
5. **2D Matrix (3×3 Diagonal)** (`Integer mat[3][3]`, nested loops using `Rows(mat)` / `Cols(mat)`, and the live 2D Variables grid with last-modified cell highlighting)
6. **Turtle Graphics Star** (computational thinking, angles, and geometry)
