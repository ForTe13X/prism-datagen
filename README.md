<div align="center">

# prism-datagen · HYPERION v2.5

**确定性跨源数据包生成器 — 先写答案、再围绕答案制造可控噪声**  
<sub>零依赖 Python 标准库核心（<code>datagen/</code>）与 4 语言原生多平台桌面客户端（Rust · x86-64 SHA-NI/AVX-512F · PRISM-LISP · Fortran 2018），逐位等价。</sub>

<p>
  <a href="#基准与判别力矩阵">基准与热图</a> ·
  <a href="#显眼度悬崖与脏度鲁棒曲线">难度曲线</a> ·
  <a href="#生成流水线">生成架构</a> ·
  <a href="#原生桌面实验室">桌面图库</a> ·
  <a href="#快速开始">快速开始</a> ·
  <a href="https://github.com/ForTe13X/prism">父仓库 Prism</a> ·
  <strong><a href="README_EN.md">English</a></strong>
</p>

</div>

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/charts/kpi-strip-dark.svg" />
    <source media="(prefers-color-scheme: light)" srcset="docs/charts/kpi-strip-light.svg" />
    <img src="docs/charts/kpi-strip-dark.svg" alt="核心实测指标：532.6× 1,000 包网格扫描加速、0.043 ms 单包生成与评测、0.6632 逐位一致 F1、4 语言原生引擎" width="960" />
  </picture>
</p>

<p align="center">
  <img src="docs/media/prism-datagen-hyperion-showcase.gif" alt="PRISM-DATAGEN HYPERION v2.5 动图演示：显眼度悬崖、脏度扫描、三模态真值链联动高亮、PRISM-LISP 零代码换域" width="900" />
  <br />
  <sub>HYPERION v2.5 光学折射原生桌面实录 · 零 Python/Node 依赖，支持 Windows / macOS / Linux</sub>
</p>

---

## 基准与判别力矩阵

`hyperion/` 以硬件 `SHA-NI` + `Fortran 2018`（`prism_f90_datagen_anomalies`，`-Werror = 0`，无 `gfortran` 时自动无缝降级纯 Rust）+ 多线程 Rust 将 **1,000 包网格扫描（5 脏度 × 5 显眼度 × 40 种子）** 从 `3,916 ms` 压至 **`7.35 ms`（`135,984 pkgs/s`，`532.6×`）**，并与原版 Python 达成 **`7/7` 逐位一致**（`Grand Mean Linked F1 = 0.6632`）。

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/charts/benchmark-heatmap-dark.svg" />
    <source media="(prefers-color-scheme: light)" srcset="docs/charts/benchmark-heatmap-light.svg" />
    <img src="docs/charts/benchmark-heatmap-dark.svg" alt="Python v1 至 HYPERION v2.5 实测加速对比与 5x5 脏度乘显眼度判别力热图" width="960" />
  </picture>
</p>

---

## 显眼度悬崖与脏度鲁棒曲线

答案始终不变，仅通过两个旋钮调节表面观测难度：`link_explicitness`（`L1` 字面 ID → `L5` 隐式语义）让仅靠字面匹配的 `naive` 解法在 `L2` 断崖归零，而跨源对齐的 `linked` 保持可用；`dirtiness`（`0.0 → 0.9`）叠加别名、单位换算、缺失字段、时间偏移与乱码，形成可复现的鲁棒性曲线。

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/charts/curves-discriminability-dark.svg" />
    <source media="(prefers-color-scheme: light)" srcset="docs/charts/curves-discriminability-light.svg" />
    <img src="docs/charts/curves-discriminability-dark.svg" alt="8 种子显眼度悬崖曲线（L1 至 L5）与 L4 脏度鲁棒曲线（d=0.0 至 0.9）" width="960" />
  </picture>
</p>

---

## 生成流水线

先在声明式规约（JSON 或同像 `PRISM-LISP`）中嵌入因果真值链，再拆分到三类异构数据源并按确定性 `SHA-256` 种子注入可追踪污染；任意新增规约即刻解锁新领域，无需改动引擎代码。

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/charts/architecture-dark.svg" />
    <source media="(prefers-color-scheme: light)" srcset="docs/charts/architecture-light.svg" />
    <img src="docs/charts/architecture-dark.svg" alt="先答案后观测的四阶段跨源数据包生成流水线" width="960" />
  </picture>
</p>

---

## 原生桌面实验室

<table>
  <tr>
    <td width="50%" align="center">
      <a href="docs/media/desktop_08_datagen_lab.png"><img src="docs/media/desktop_08_datagen_lab.png" alt="Sapphire 光学折射桌面 — logistics_demo.json 三模态真值链联动高亮" width="100%" /></a><br />
      <sub><strong>Sapphire 折射 · <code>logistics_demo.json</code></strong> — 三模态真值链联动 + Fortran 异常检测</sub>
    </td>
    <td width="50%" align="center">
      <a href="docs/media/desktop_09_datagen_lisp_spec.png"><img src="docs/media/desktop_09_datagen_lisp_spec.png" alt="Emerald 光学折射桌面 — grid_incident_datagen.lisp 零代码 PRISM-LISP 领域" width="100%" /></a><br />
      <sub><strong>Emerald 折射 · <code>grid_incident_datagen.lisp</code></strong> — 同像 PRISM-LISP 零代码换域</sub>
    </td>
  </tr>
</table>

---

## 快速开始

### 4 语言原生桌面与极速 CLI（`hyperion/`）

```bash
cd hyperion
cargo run --release                                                             # 启动原生桌面 Datagen Lab
cargo run --release -- --bench                                                  # 1,000 包网格基准 + 7/7 逐位一致性校验
cargo run --release -- --datagen-cli -d 0.6 -l 4 -s ho-0 --export-datagen ./out # 导出 JSON / CSV / SQLite-SQL
```

### 零依赖 Python 核心（Python 3.10+）

```bash
python -m datagen gen -d 0.6 -l 4 -s ho-0 --eval        # 生成数据包、人读预览与三解法评分
python -m datagen gen -d 0.6 -s ho-0 -o out -f all      # 导出 JSON / CSV / SQLite
python -m datagen sweep --over dirtiness                # 扫描难度旋钮生成鲁棒性曲线
```

---

<details>
<summary><strong>Python API、可选 Web 界面、原版演示与边界说明</strong></summary>

<br />

```python
from datagen import evaluate, generate, preview

pkg = generate("logistics_demo", dirtiness=0.6, link_explicitness=4, seed="ho-0")
print(preview(pkg))
print(evaluate(pkg))
```

- **可选 Web UI**：`pip install fastapi uvicorn && python server.py` → `http://127.0.0.1:8123`（原版 3.5 分钟配音演示见 [demo/prism-datagen-demo.mp4](demo/prism-datagen-demo.mp4) · [高光 GIF](demo/demo-highlights.gif)）。
- **文档与索引**：[PRD](docs/PRD.md) · [技术文档](docs/技术文档.md) · [测试文档](docs/测试文档.md) · [用户手册](docs/用户手册.md) · [样例输出](examples/) · [图表生成脚本](scripts/generate_readme_charts.py)。
- **诚实边界**：数据分布为受控合成基准（非真实物流数据）；内置 `linked` 为确定性参考基线而非 LLM 语义模型；`numeric freezing` 暂未记入 `corruption_map`；暂不含 PDF/NoSQL 模态；与父仓库 [ForTe13X/prism](https://github.com/ForTe13X/prism) 共享同一确定性 `SHA-256` 内核。

</details>

---

<sub>MIT License © 2026 ForTe13X · <a href="LICENSE">LICENSE</a></sub>
