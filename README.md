# Cesium Rust (`cesium-rs`)

基于 **Rust + WGSL (`wgpu`) + WebAssembly (`wasm-bindgen`)** 实现的跨平台三维地球与空间数据渲染引擎，目标对标 CesiumJS（基准版本 `1.146`），同时支持浏览器 WebGPU 与原生桌面端（Metal / Vulkan / DX12）。

## 在线体验（GitHub Pages）

- **Sandcastle 309 案例测试台**：`bindings/web/sandcastle.html`（支持 `?id=<case-id>` 直达指定案例）
- **Sandcastle 视觉差异对比看板**：`bindings/web/sandcastle-compare.html`（展示全部 309 个案例与 CesiumJS 1.146 原版渲染的差异率分布、分类筛选与三联对比图）
- **3D Tiles / 全球地形工作台**：`bindings/web/index.html`

> 仓库 GitHub Pages 地址：`https://jinjun1994.github.io/cesium-rust/`

---

## 最新项目进展

- **309 / 309 Sandcastle 全量案例覆盖**：以 CesiumJS `1.146` 的 309 个 Sandcastle 案例（覆盖 `entities`、`czml`、`primitives`、`groups`、`scene`、`variants` 六类格式）为基准完成移植与接入，详见 [tests/sandcastle/full-recipes.json](tests/sandcastle/full-recipes.json)。
- **视觉对齐与 E2E 基准体系**：
  - 建立基于 Playwright + Chromium WebGPU 的自动化同场景像素对比流程（`960×540`，固定时钟 `2023-12-25T14:00:00Z`，容差 `threshold = 0.25`），输出三联差异图（原版 | Rust | 差异热力图）。
  - 持续推进光照、PBR、大气散射、EDL、3D Tiles、高斯泼溅（Gaussian Splatting）、体素（Voxel）、裁剪平面（Clipping Planes）与后处理管线对齐；详见 [视觉对照总结](docs/sandcastle-visual-compare-summary.md) 与 [逐案例对照报告](docs/sandcastle-visual-compare.md)。
- **多端共享核心渲染架构**：浏览器端（WebAssembly + WebGPU）与原生桌面端（`cesium-viewer`）共享同一套 Rust 场景状态与 `wgpu` 渲染管线。

---

## 仓库结构

| 模块 | 说明 |
| --- | --- |
| `crates/cesium-math` | 椭球体、WGS84 坐标转换、矩阵与几何数学基础 |
| `crates/cesium-formats` | glTF/GLB、B3DM/I3DM/PNTS/CMPT、CZML、GeoJSON、KML/GPX、SPZ 等格式解析 |
| `crates/cesium-tiles` | 3D Tiles 1.0/1.1 遍历、LOD 调度与瓦片树管理 |
| `crates/cesium-streaming` | 影像瓦片、量化网格地形（Quantized Mesh）与 Cesium Ion 资产流式加载 |
| `crates/cesium-renderer` | 基于 `wgpu` 的核心渲染器（地球、大气、实体几何、折线、模型、点云、粒子、阴影、后处理） |
| `crates/cesium-viewer` | 原生桌面端查看器与离线渲染校验工具 |
| `tools/asset-inspector` | 3D Tiles / 资产清单检查工具 |
| `bindings/web` | WebAssembly 绑定、`sdk.js` 及 Sandcastle / 地形 / 差异对比前端页面 |
| `tests/sandcastle` | Cesium 1.146 全部 309 个 Sandcastle 元数据、参考源码与移植配方 |
| `tests/e2e` | Playwright WebGPU 视觉回归与原版 CesiumJS 对照测试套件 |

---

## 快速开始

### 1. 启动本地 Web 工作台

仓库包含 Web 前端入口，若需重新编译 WASM（需 Rust `1.99` 与 `wasm32-unknown-unknown` 目标）：

```bash
python3 scripts/build-web.py
```

启动本地静态服务：

```bash
python3 scripts/start-test-ui.py
# 或
npm start
```

启动后访问：
- `http://127.0.0.1:8000/bindings/web/sandcastle.html`（Sandcastle 验收台）
- `http://127.0.0.1:8000/bindings/web/sandcastle-compare.html`（视觉差异对比看板）
- `http://127.0.0.1:8000/bindings/web/index.html`（3D Tiles 与地形工作台）

### 2. 运行测试与视觉对比

```bash
# Rust 单元测试与工作区检查
cargo test --workspace

# 安装 Node 测试依赖并运行前端 / 渲染回归测试
npm ci
npm test

# 运行 Sandcastle 视觉对比 E2E（输出三联差异图到 target/e2e-results/sandcastle-diff/）
npm run test:e2e:sandcastle
```

---

## 开源协议

本项目采用双协议授权：[MIT](LICENSE-MIT) 或 [Apache-2.0](LICENSE-APACHE)。
