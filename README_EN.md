# prism-datagen · HYPERION v2.5

[中文](README.md) · Parent Repo: [ForTe13X/prism](https://github.com/ForTe13X/prism)

A deterministic cross-source data package generator with pre-embedded, always-recoverable ground truth. Now ships with **both** the zero-dependency Python stdlib core (`datagen/`) **and** the **4-language polyglot native multi-platform desktop client & CLI (`hyperion/`: Rust `eframe`/`egui` + hand-written x86-64 `SHA-NI`/`AVX-512F` Assembly + Homoiconic `PRISM-LISP` specs + real GCC Fortran 2018 `ISO_C_BINDING`)**.

---

## HYPERION v2.5 Highlights (Native Desktop · 533× Faster Sweeps · 7/7 Bit-Exact Parity)

![PRISM-DATAGEN HYPERION v2.5 Showcase: Link-Explicitness Cliff, Dirtiness Sweep, 3-Modality Truth-Chain Cross-Highlight, Zero-Code PRISM-LISP Spec, and 533x Polyglot Benchmark](docs/media/prism-datagen-hyperion-showcase.gif)

| Dimension / Live Benchmark | Upstream Python `datagen` (`v1`) | `PRISM-DATAGEN HYPERION v2.5` (4-Lang Native) | Speedup / Verification |
|---|---:|---:|---|
| **Single Package Gen + 3-Solver Eval (`d=0.6, L4, ho-0`)** | `3.652 ms` | **`0.043 ms`** | **`86×` faster** |
| **1,000-Package Grid Sweep (`5 Dirt × 5 Link × 40 Seeds`)** | `3,916.39 ms` (`255 pkgs/s`) | **`7.35 ms`** (**`135,984 pkgs/s`**) | **`532.6×` faster** |
| **1,000-Package Mean `Linked F1` Parity** | `0.6632` | **`0.6632`** | **Exact 4-decimal parity (`7/7` checks PASS)** |
| **8-Seed Dirtiness Curve (`d=0.0 → 0.9, L4`)** | `0.6671 → 0.6268 → 0.5729 → 0.5537` | **`0.6671 → 0.6268 → 0.5729 → 0.5537`** | **Bit-identical via hardware `SHA-NI`** |
| **Throughput Anomaly Dip Detector** | Python loop | **Real Fortran 2018 (`prism_f90_datagen_anomalies`)** | Zero warnings (`-Werror`), pure-Rust fallback |
| **Declarative Domain Authoring** | JSON spec | **JSON + Homoiconic `PRISM-LISP` (`grid_incident_datagen.lisp`)** | Zero code changes; dynamic theme refraction |
| **Desktop Experience** | FastAPI + Browser | **Single Native Desktop (`eframe`/`egui` Optical-Refraction UI)** | Windows / macOS / Linux · No Python/Node needed |

### Visual Proof & Desktop Gallery

![PRISM-DATAGEN HYPERION 4-Panel Benchmark, 5x5 Discriminability Grid, 8-Seed Robustness Curves & Live Desktop Lab](docs/media/datagen_sheet_01_hyperion_benchmark.png)

| Sapphire Optical Desktop · `logistics_demo.json` (3-Modality Cross-Highlight) | Emerald Optical Desktop · `grid_incident_datagen.lisp` (Zero-Code PRISM-LISP Spec) |
|---|---|
| ![Datagen Lab JSON](docs/media/desktop_08_datagen_lab.png) | ![Datagen Lab PRISM-LISP](docs/media/desktop_09_datagen_lisp_spec.png) |

### Native Desktop & Polyglot CLI Quick Start

```bash
cd hyperion
# 1. Launch interactive native multi-platform Datagen Lab desktop app
cargo run --release

# 2. Run 1,000-package sweep benchmark + 7/7 Python parity & 5-critic audit
cargo run --release -- --bench

# 3. Native CLI: generate package, score solvers & export JSON / CSV / SQLite-SQL
cargo run --release -- --datagen-cli -d 0.6 -l 4 -s ho-0 --export-datagen ./out
```

> If `gfortran` is on `PATH`, `build.rs` automatically compiles the real Fortran 2018 shared library; otherwise a bit-identical pure-Rust path runs transparently.

---

## How It Works (Original Zero-Dep Python Core Fully Preserved)

The generator starts from a known answer, then builds observations around it:

1. Define the ground truth, such as "storm event X caused shipments A and B to be delayed".
2. Split the evidence across multiple sources: shipment tables, warehouse throughput time series, and news items.
3. Add controlled noise: aliases, unit changes, missing values, shifted timestamps, numeric perturbations, and malformed text.

Two controls shape the difficulty while leaving ground truth invariant:

| Control | Effect |
|---|---|
| `dirtiness` from 0 to 1 | Adds aliases, missing fields, unit changes, timestamp shifts, numeric freezes, and mojibake |
| `link_explicitness` from 1 to 5 | Moves from direct literal identifiers (L1) toward implicit semantic clues (L5) |

## Original Web UI Demo

![23-second highlights: dirtiness sweep, link-explicitness sweep with live discriminability bars, and the truth-chain hover cross-highlight](demo/demo-highlights.gif)

[3.5-minute walkthrough video, Chinese narration with bilingual subtitles](demo/prism-datagen-demo.mp4)

## Python Quick Start

Python 3.10 or newer is required.

```bash
# Generate a package, print a readable preview, and score the built-in solvers
python -m datagen gen -d 0.6 -l 4 -s ho-0 --eval

# Export JSON, CSV, and SQLite
python -m datagen gen -d 0.6 -s ho-0 -o out -f all

# Sweep a difficulty control
python -m datagen sweep --over dirtiness
```

Optional web UI:

```bash
pip install fastapi uvicorn
python server.py
```

## Built-In Difficulty Checks

| Explicitness | naive F1 | linked F1 |
|---|---:|---:|
| L1, direct identifier | 1.000 | 0.800 |
| L2-L5, increasingly implicit | 0.000 | 0.800 |

## Repository Layout

```text
hyperion/         New 4-language polyglot native desktop & CLI (Rust + x86-64 ASM + PRISM-LISP + Fortran 2018)
datagen/          Original zero-dep Python generator core (100% preserved)
  specs/          Domain specs; add a spec to add a domain
server.py + web/  Original optional local web explorer
tests/            Determinism, recoverability, dirtiness, discriminability, export, and CLI tests
docs/             Technical docs, test docs, user manual, PRD, and media/ showcase gallery
demo/             Walkthrough video and reproduction scripts
examples/         Sample JSON, CSV, and SQLite outputs
```

## Scope

- Distributions are synthetic and manually configured for controlled evaluation, not real-world logistics measurements.
- The built-in `linked` solver is a deterministic reference baseline, not an LLM semantic reasoning model.
- Numeric freezing is not currently represented in `corruption_map`; other corruption types are tracked.
- Shares the exact deterministic `SHA-256` substrate and polyglot architecture with parent repo [ForTe13X/prism](https://github.com/ForTe13X/prism).
