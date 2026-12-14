<div align="center">

# prism-datagen · HYPERION v2.5

**Deterministic Cross-Source Data Package Generator — Answer-First Ground Truth with Controlled Noise**  
<sub>Zero-dependency Python stdlib core (<code>datagen/</code>) &amp; 4-language native desktop/CLI (Rust · x86-64 SHA-NI/AVX-512F · PRISM-LISP · Fortran 2018), bit-exact across runtimes.</sub>

<p>
  <a href="#benchmark--discriminability-matrix">Benchmark &amp; Grid</a> ·
  <a href="#link-cliff--dirtiness-curves">Difficulty Curves</a> ·
  <a href="#generation-pipeline">Pipeline</a> ·
  <a href="#native-desktop-lab">Desktop Lab</a> ·
  <a href="#quick-start">Quick Start</a> ·
  <a href="https://github.com/ForTe13X/prism">Parent: Prism</a> ·
  <strong><a href="README.md">中文</a></strong>
</p>

</div>

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/charts/kpi-strip-dark.svg" />
    <source media="(prefers-color-scheme: light)" srcset="docs/charts/kpi-strip-light.svg" />
    <img src="docs/charts/kpi-strip-dark.svg" alt="Headline metrics: 532.6x 1,000-package sweep speedup, 0.043 ms single package gen+eval, 0.6632 bit-exact F1 parity, 4-language polyglot runtime" width="960" />
  </picture>
</p>

<p align="center">
  <img src="docs/media/prism-datagen-hyperion-showcase.gif" alt="PRISM-DATAGEN HYPERION v2.5 showcase: link-explicitness cliff, dirtiness sweep, 3-modality truth-chain cross-highlight, zero-code PRISM-LISP domain switch" width="900" />
  <br />
  <sub>HYPERION v2.5 Optical-Refraction Native Desktop · Zero Python/Node runtime · Windows / macOS / Linux</sub>
</p>

---

## Benchmark & Discriminability Matrix

`hyperion/` combines hardware `SHA-NI`, real `Fortran 2018` anomaly detection (`prism_f90_datagen_anomalies`, `-Werror = 0`, transparent pure-Rust fallback), and multi-threaded Rust to compress the **1,000-package grid sweep (5 dirtiness × 5 link × 40 seeds)** from `3,916 ms` down to **`7.35 ms` (`135,984 pkgs/s`, `532.6×`)** with **`7/7` bit-exact Python parity** (`Grand Mean Linked F1 = 0.6632`).

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/charts/benchmark-heatmap-dark.svg" />
    <source media="(prefers-color-scheme: light)" srcset="docs/charts/benchmark-heatmap-light.svg" />
    <img src="docs/charts/benchmark-heatmap-dark.svg" alt="Python v1 to HYPERION v2.5 speedup comparison and 5x5 dirtiness by link-explicitness discriminability grid" width="960" />
  </picture>
</p>

---

## Link Cliff & Dirtiness Curves

Ground truth stays invariant while two independent controls degrade surface observations: `link_explicitness` (`L1` literal ID → `L5` implicit semantic clues) drives literal `naive` matching off a cliff at `L2` (`0.000`) while `linked` cross-source reasoning holds; `dirtiness` (`0.0 → 0.9`) stacks aliases, unit swaps, missing fields, time shifts, and mojibake into a reproducible robustness curve.

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/charts/curves-discriminability-dark.svg" />
    <source media="(prefers-color-scheme: light)" srcset="docs/charts/curves-discriminability-light.svg" />
    <img src="docs/charts/curves-discriminability-dark.svg" alt="8-seed link-explicitness cliff (L1 to L5) and L4 dirtiness robustness curve (d=0.0 to 0.9)" width="960" />
  </picture>
</p>

---

## Generation Pipeline

Causal truth chains are embedded first from a declarative spec (JSON or homoiconic `PRISM-LISP`), split across three heterogeneous stores, and perturbed via deterministic `SHA-256` seeds with full `corruption_map` tracking. Adding a new spec unlocks a new domain with zero engine changes.

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/charts/architecture-dark.svg" />
    <source media="(prefers-color-scheme: light)" srcset="docs/charts/architecture-light.svg" />
    <img src="docs/charts/architecture-dark.svg" alt="Four-stage answer-first cross-source data package generation pipeline" width="960" />
  </picture>
</p>

---

## Native Desktop Lab

<table>
  <tr>
    <td width="50%" align="center">
      <a href="docs/media/desktop_08_datagen_lab.png"><img src="docs/media/desktop_08_datagen_lab.png" alt="Sapphire optical desktop — logistics_demo.json 3-modality truth-chain cross-highlight" width="100%" /></a><br />
      <sub><strong>Sapphire · <code>logistics_demo.json</code></strong> — 3-Modality Truth-Chain Cross-Highlight + Fortran Anomaly</sub>
    </td>
    <td width="50%" align="center">
      <a href="docs/media/desktop_09_datagen_lisp_spec.png"><img src="docs/media/desktop_09_datagen_lisp_spec.png" alt="Emerald optical desktop — grid_incident_datagen.lisp zero-code PRISM-LISP spec" width="100%" /></a><br />
      <sub><strong>Emerald · <code>grid_incident_datagen.lisp</code></strong> — Zero-Code Homoiconic PRISM-LISP Domain</sub>
    </td>
  </tr>
</table>

---

## Quick Start

### 4-Language Native Desktop & CLI (`hyperion/`)

```bash
cd hyperion
cargo run --release                                                             # Launch native Datagen Lab desktop app
cargo run --release -- --bench                                                  # 1,000-pkg grid sweep + 7/7 parity audit
cargo run --release -- --datagen-cli -d 0.6 -l 4 -s ho-0 --export-datagen ./out # Export JSON / CSV / SQLite-SQL
```

### Zero-Dependency Python Core (Python 3.10+)

```bash
python -m datagen gen -d 0.6 -l 4 -s ho-0 --eval        # Generate package, readable preview & 3-solver eval
python -m datagen gen -d 0.6 -s ho-0 -o out -f all      # Export JSON / CSV / SQLite
python -m datagen sweep --over dirtiness                # Sweep a difficulty knob for robustness curves
```

---

<details>
<summary><strong>Python API, Optional Web Explorer, Original Demo &amp; Scope</strong></summary>

<br />

```python
from datagen import evaluate, generate, preview

pkg = generate("logistics_demo", dirtiness=0.6, link_explicitness=4, seed="ho-0")
print(preview(pkg))
print(evaluate(pkg))
```

- **Optional Web UI:** `pip install fastapi uvicorn && python server.py` → `http://127.0.0.1:8123` (3.5-min walkthrough: [demo/prism-datagen-demo.mp4](demo/prism-datagen-demo.mp4) · [highlights GIF](demo/demo-highlights.gif)).
- **Docs & Artifacts:** [PRD](docs/PRD.md) · [Technical Docs (ZH)](docs/技术文档.md) · [Test Docs (ZH)](docs/测试文档.md) · [User Manual (ZH)](docs/用户手册.md) · [Sample Exports](examples/) · [Chart Generator](scripts/generate_readme_charts.py).
- **Scope:** Distributions are manually configured synthetic benchmarks (not real logistics measurements); `linked` is a deterministic reference baseline rather than an LLM reasoner; numeric freezing is not yet tracked in `corruption_map`; PDF/NoSQL modalities are out of scope; shares the exact `SHA-256` substrate with parent repo [ForTe13X/prism](https://github.com/ForTe13X/prism).

</details>

---

<sub>MIT License © 2026 ForTe13X · <a href="LICENSE">LICENSE</a></sub>
