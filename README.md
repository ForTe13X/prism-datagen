# prism-datagen · HYPERION v2.5

[English](README_EN.md) · Parent Repo: [ForTe13X/prism](https://github.com/ForTe13X/prism)

确定性跨源数据包生成器：现在同时提供 **零依赖 Python 标准库核心 (`datagen/`)** 与全新 **4 语言异构原生多平台桌面客户端 + CLI (`hyperion/`: Rust `eframe`/`egui` + 手写 x86-64 `SHA-NI`/`AVX-512F` 汇编 + 同像 `PRISM-LISP` 领域规约 + 真实 GCC Fortran 2018 `ISO_C_BINDING`)**。

---

## HYPERION v2.5 亮点（原生桌面 + 533× 极速扫描 + 7/7 逐位一致）

![PRISM-DATAGEN HYPERION v2.5 动图演示：显眼度悬崖、脏度扫描、真值链三模态跨源联动高亮、PRISM-LISP 零代码换域与 533× 多语言评测](docs/media/prism-datagen-hyperion-showcase.gif)

| 维度 / 实测基准 | 原版 Python `datagen` (`v1`) | `PRISM-DATAGEN HYPERION v2.5` (4 语言原生) | 提升与校验 |
|---|---:|---:|---|
| **单包生成 + 三解法评测 (`d=0.6, L4, ho-0`)** | `3.652 ms` | **`0.043 ms`** | **`86×` 更快** |
| **1,000 包网格扫描 (`5 脏度 × 5 显眼度 × 40 种子`)** | `3,916.39 ms` (`255 pkgs/s`) | **`7.35 ms`** (**`135,984 pkgs/s`**) | **`532.6×` 更快** |
| **1,000 包 `Linked F1` 均值对齐** | `0.6632` | **`0.6632`** | **4 位小数完全一致 (`7/7` 校验通过)** |
| **8 种子脏度鲁棒曲线 (`d=0.0 → 0.9, L4`)** | `0.6671 → 0.6268 → 0.5729 → 0.5537` | **`0.6671 → 0.6268 → 0.5729 → 0.5537`** | **逐位一致（硬件 `SHA-NI`）** |
| **多模态异常检测引擎** | Python 循环 | **真实 Fortran 2018 (`prism_f90_datagen_anomalies`)** | 零警告 `-Werror`，自动纯 Rust 兜底 |
| **领域扩展方式** | JSON spec | **JSON + 同像 `PRISM-LISP` (`grid_incident_datagen.lisp`)** | 零引擎代码改动、主题自动折射 |
| **交互界面** | FastAPI + 浏览器 | **单二进制原生桌面 (`eframe`/`egui` 光学折射美学)** | Windows / macOS / Linux，无 Python/Node 依赖 |

### 视觉证明与桌面图库

![PRISM-DATAGEN HYPERION 4 面板实测基准、5×5 判别力热图、8 种子鲁棒曲线与实机界面](docs/media/datagen_sheet_01_hyperion_benchmark.png)

| Sapphire 光学折射桌面 · `logistics_demo.json`（三模态真值链联动高亮） | Emerald 光学折射桌面 · `grid_incident_datagen.lisp`（原生 Lisp 零代码域） |
|---|---|
| ![Datagen Lab JSON](docs/media/desktop_08_datagen_lab.png) | ![Datagen Lab PRISM-LISP](docs/media/desktop_09_datagen_lisp_spec.png) |

### 原生多平台客户端快速启动（Rust + ASM + Lisp + Fortran 2018）

```bash
cd hyperion
# 1. 启动原生桌面 Datagen Lab（Windows / macOS / Linux）
cargo run --release

# 2. 运行 1,000 包全网格基准 + 7/7 Python 逐位一致红队评测
cargo run --release -- --bench

# 3. 原生极速 CLI：生成数据包并导出 JSON / CSV / SQLite-SQL
cargo run --release -- --datagen-cli -d 0.6 -l 4 -s ho-0 --export-datagen ./out
```

> 若系统安装了 `gfortran`，`build.rs` 会自动编译真实 Fortran 2018 动态库；若未安装，自动无缝降级为逐位一致的纯 Rust 路径。

---

## 工作方式（原版零依赖 Python 核心完全保留）

生成器先写答案，再围绕答案生成观测：

1. 定义 ground truth，例如「台风事件 X 导致运单 A 和 B 延误」。
2. 把证据拆进多种来源：运单表、仓库吞吐量时序、新闻文本。
3. 加入受控噪声：别名、单位变化、缺失值、时间偏移、数值扰动和乱码文本。

答案保持不变，表面数据逐渐变难读。这样可以区分真正的跨来源推理与简单字符串匹配。

两个旋钮控制难度：

| 控制项 | 效果 |
|---|---|
| `dirtiness` 0 到 1 | 增加别名、缺失字段、单位变化、时间偏移、数值噪声和乱码 |
| `link_explicitness` 1 到 5 | 从直接 ID 线索逐步变成隐式语义线索 |

同一个 seed 会生成逐字节一致的数据包，方便跨时间、跨机器比较。

## 原版 Web 演示

![23 秒高光:脏度旋钮、显眼度扫描与判别力、真值链悬停联动](demo/demo-highlights.gif)

[3 分半讲解视频，中文旁白 + 中英字幕](demo/prism-datagen-demo.mp4)

![界面总览:左侧是评分与真值链,右侧是三种数据源](docs/screenshots/01_overview.png)

悬停一条真值链时，界面会同时高亮多个来源中的对应证据：

![悬停真值链,跨源联动高亮](docs/screenshots/08_truthchain_hover.png)

## Python 快速开始

需要 Python 3.10 或更新版本。

```bash
# 生成数据包、打印人读预览、并给内置解法评分
python -m datagen gen -d 0.6 -l 4 -s ho-0 --eval

# 导出 JSON、CSV 与 SQLite
python -m datagen gen -d 0.6 -s ho-0 -o out -f all

# 扫描一个难度旋钮
python -m datagen sweep --over dirtiness
```

可选 Web UI：

```bash
pip install fastapi uvicorn
python server.py
```

然后打开 `http://127.0.0.1:8123`。

Python API：

```python
from datagen import evaluate, generate, preview

pkg = generate("logistics_demo", dirtiness=0.6, link_explicitness=4, seed="ho-0")
print(preview(pkg))
print(evaluate(pkg))
```

## 内置难度检查

项目内置三个参考解法：

- `oracle`：读取内置答案，应始终得到 1.0。
- `naive`：主要做字面匹配和单源证据。
- `linked`：用确定性的实体、地点、时间线索做跨源对齐。

当线索变得不再显眼时，naive 解法会崩掉，而 linked 解法仍然可用：

| 显眼度 | naive F1 | linked F1 |
|---|---:|---:|
| L1，直接 ID | 1.000 | 0.800 |
| L2-L5，逐渐隐式 | 0.000 | 0.800 |

提高脏度会让 linked 的分数按多 seed 趋势下降，从而形成一条简单的鲁棒性曲线。

## 目录

```text
hyperion/         全新 4 语言异构原生多平台桌面客户端 + CLI (Rust + x86-64 ASM + PRISM-LISP + Fortran 2018)
datagen/          原版 Python 生成器核心（仅标准库，100% 向后兼容）
  specs/          领域 spec；新增 spec 即可新增领域
server.py + web/  原版可选本地 Web 可视化界面
tests/            确定性、可恢复性、脏度、判别力、导出与 CLI 测试
docs/             技术文档、测试文档、用户手册、PRD 与 media/ 视觉证明
demo/             讲解视频与复现脚本
examples/         JSON、CSV、SQLite 样例输出
```

## 边界

- 数据分布是手工配置的合成数据，适合做受控评测，不是现实物流数据的证据。
- 内置 `linked` 解法是确定性参考基线，不是真正的语义推理模型。
- 鲁棒性曲线是多 seed 趋势；单个 seed 可能有波动。
- numeric freezing 暂未进入 `corruption_map`；其他污染类型会被记录。
- 当前判别力检查聚焦 `explain_delays`。
- 暂不包含 PDF 与 NoSQL 模态；SQLite 只物化关系表。
- 项目与父仓库 [ForTe13X/prism](https://github.com/ForTe13X/prism) 共享同一确定性内核。
