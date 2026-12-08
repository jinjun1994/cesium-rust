# Cesium Rust (`cesium-rs`)

**语言 / Language**: [English](README.md) | **中文**

基于 **Rust + WebGPU (`wgpu 30.0.1` / WGSL) + WebAssembly (`wasm-bindgen`)** 实现的跨平台三维地球与空间数据渲染引擎，目标对标 **CesiumJS（基准版本 `1.146`）**，同时支持浏览器 WebGPU 与原生桌面端（Metal / Vulkan / DirectX 12）。

---

## 在线体验（GitHub Pages）

- **Sandcastle 309 案例测试台**：[https://jinjun1994.github.io/cesium-rust/bindings/web/sandcastle.html](https://jinjun1994.github.io/cesium-rust/bindings/web/sandcastle.html)（支持 `?id=<case-id>` 直达指定案例）
- **Sandcastle 视觉差异对比看板**：[https://jinjun1994.github.io/cesium-rust/bindings/web/sandcastle-compare.html](https://jinjun1994.github.io/cesium-rust/bindings/web/sandcastle-compare.html)（展示全部 309 个案例与 CesiumJS 1.146 原版渲染的差异率分布、分类筛选与三联对比图）
- **3D Tiles / 全球地形工作台**：[https://jinjun1994.github.io/cesium-rust/bindings/web/index.html](https://jinjun1994.github.io/cesium-rust/bindings/web/index.html)

---

## 一、项目简介

**Cesium-Rust** 将 CesiumJS 从 JavaScript + WebGL 架构重构为 **Rust + WebGPU (`wgpu`)** 现代图形底座，采用单一核心代码库同时驱动双端：

- **原生桌面端**：通过 `winit` + `wgpu` 直接运行于 **Vulkan / Metal / DirectX 12** 后端，提供 `desktop-viewer` 可执行程序；
- **浏览器 WebGPU 端**：通过 `wasm-bindgen` 编译为 WebAssembly（`bindings/web/pkg`），结合 JavaScript SDK（`bindings/web/sdk.js`）在支持 WebGPU 的现代浏览器中运行，实现原生与 Web 端渲染管线、场景状态与拾取逻辑的完全共享。

截至目前，项目累计完成 **890+ 次提交**，核心 Rust 代码量达 **357,700+ 行**（含 `cesium-renderer` 346 个源码模块、`cesium-math` 266 个源码模块等），并在 **309 个 CesiumJS Sandcastle 官方案例** 的真实浏览器 WebGPU 像素级视觉对照中实现 **100% 达标（差异像素率全部 ≤ 10%，全库平均差异率 2.77%）**。

---

## 二、仓库结构与模块划分

项目采用 Cargo Workspace 多 Crate 分层架构（`Cargo.toml`），职责边界清晰：

| 模块 / 路径 | 核心职责 |
| :--- | :--- |
| [`crates/cesium-math`](crates/cesium-math) | 地理空间数学库：WGS84 椭球体、ECEF/ENU 坐标转换、四元数与旋转矩阵、Frustum 视锥体与包围球剔除、样条插值（Linear/Stepped/Hermite）、S2 Cell、Web Mercator / Geographic 投影、`Tipsify` 缓存优化与 `earcutr` 三角剖分。 |
| [`crates/cesium-formats`](crates/cesium-formats) | 空间与三维数据解码：`glTF 2.0 / GLB`、`.b3dm` / `.i3dm` / `.pnts`（含 Draco 解码）、`.vctr` 矢量瓦片、`.geom` 几何瓦片、CZML、GeoJSON/TopoJSON、KML/GPX、`KHR_mesh_primitive_restart`、Meshopt 解压及 `KHR_gaussian_splatting`（SPZ v2）高斯泼溅解码。 |
| [`crates/cesium-tiles`](crates/cesium-tiles) | 3D Tiles 1.0 / 1.1 瓦片调度树：包围体解析、SSE（屏幕空间误差）遍历、外部 tileset 引用与循环检测、3D Tiles 1.1 隐式分块（`.subtree` 递归 BFS 展开）。 |
| [`crates/cesium-streaming`](crates/cesium-streaming) | 流式资源驻留与优先级调度：GPU 显存/内存预算管理、基于 SSE 的地形与影像瓦片优先级队列、有限并发下载与 epoch 过期请求丢弃。 |
| [`crates/cesium-renderer`](crates/cesium-renderer) | **WebGPU 核心渲染层（346 个模块）**：`wgpu` 设备与上下文管理、`PipelineCache`、`PagedObjectUniforms`、WGSL 着色器、GLSL-to-WGSL 运行时转译、`R32Uint` GPU 拾取、分类体通道、阴影、后处理及 `egui-wgpu` 叠加层。 |
| [`crates/cesium-viewer`](crates/cesium-viewer) | 引擎 SDK 与应用层（Native + WASM 双端）：相机控制（Orbit / `flyTo` / `setView` / `lookAt`）、地球与地形、渐进影像、Entity/CZML/Primitive、GeoJSON/TopoJSON、I3S 1.6、体素/体积云/粒子系统与桌面端入口。 |
| [`tools/asset-inspector`](tools/asset-inspector) | 3D Tiles / 资产离线清单检查工具。 |
| [`bindings/web`](bindings/web) | WebAssembly 绑定、`sdk.js` 及 Sandcastle / 地形 / 差异对比前端页面。 |
| [`tests/sandcastle`](tests/sandcastle) | Cesium 1.146 全部 309 个 Sandcastle 元数据、参考源码与移植配方（[full-recipes.json](tests/sandcastle/full-recipes.json)）。 |
| [`tests/e2e`](tests/e2e) | Playwright WebGPU 视觉回归与原版 CesiumJS 对照测试套件。 |

---

## 三、核心技术实现

### 1. 核心渲染层与 WebGPU 架构
- **WebGPU 上下文与管线缓存（`pipelines.rs`）**：基于 `wgpu = "30.0.1"` 构建渲染上下文（`context.rs`、`device.rs`），封装交换链重建、设备丢失恢复与帧性能遥测；通过 `PipelineKey`（`pick`、`blend`、`line`、`point`、`variant`、`overlay`、`no_depth_write`）预编译并缓存 `wgpu::RenderPipeline`，消除动态状态切换开销。
- **分页动态 UBO（`uniforms.rs`）**：实现严格 16 字节对齐的 `GlobalUniform`（912 B）、`ObjectUniform`（144 B）与 `MaterialUniform`（128 B），通过 `PagedObjectUniforms`（每页 2048 槽位按硬件对齐动态扩容 + CPU `staging` 零分配批量打包）突破对象数量硬上限。
- **RTC 相对相机坐标校正**：使用 `glam::DMat4` / `DVec3` 在 CPU 端以 `f64` 完成 ECEF 大坐标变换并转换为相对相机中心（`model_view_relative`）的 `f32` 矩阵上传 GPU，彻底消除地球尺度近景浮点抖动。
- **原生 WGSL 着色器与运行时 GLSL-to-WGSL 转译**：核心管线由 `mesh.wgsl`（550 行）、`sky.wgsl`（89 行）与 `post_process.wgsl`（173 行）共 812 行原生 WGSL 编写；针对用户自定义 `CustomShader` 与 `Material` 提供轻量级运行时 GLSL-to-WGSL 转译器（`custom_shader.rs`）。
- **GPU 离屏拾取与高级空间裁剪**：使用 `R32Uint` 离屏纹理支持不透明、Alpha Mask 与半透明混合图元拾取（`picking.rs`）；实现基于 `B - F` 深度差的 `CESIUM_3D_TILE` GPU 分类体积通道（`classification_pipeline_stage.rs`），以及 32 个 `ClippingPlanes`、`ClippingPolygons` 和 `SplitDirection` 对比裁剪。

### 2. 功能模块与数据管线
- **全球地球、地形与渐进影像**：默认内置 NASA Blue Marble 与 Natural Earth II（0–2 级），支持 Cesium Ion / Bing Maps、XYZ/TMS、WMTS（含拾取）与多层 Alpha 混合叠加；支持 Web Mercator 与 Geographic 投影、地平线/视锥剔除、SSE 细化与 Skirt 裙边缝合；支持 Terrarium、Cesium World Terrain（Quantized-Mesh）与程序化地形，具备垂直夸张、避地碰撞及 `CLAMP_TO_GROUND` 贴地采样。
- **3D Tiles 1.0/1.1、I3S 与 glTF PBR**：支持 `.b3dm`、`.pnts`（含 EDL）、`.vctr`、`.geom`、外部 tileset 嵌套引用、3D Tiles 1.1 隐式分块（`.subtree`）、I3S 1.6 `nodes/root` 与 `BuildingSceneLayer`（`loadI3S`）、`Cesium3DTileStyle` 表达式着色；完整支持 glTF 五大核心 PBR 纹理、双 UV 集、Mipmap 链、`KHR_materials_clearcoat`、IBL 与 `KHR_gaussian_splatting`（SPZ v2）。
- **Entity / CZML / Primitive / GeoJSON**：支持 Box、Plane、Cylinder/Cone、Sphere、Ellipsoid、Wall、Rectangle、Circle/Ellipse、带孔洞 Polygon、测地线/恒向线 Polyline（像素线宽、虚线/发光/箭头材质）、Corridor、Billboard、中英文 Label、CZML 动态时间轴与 GeoJSON/TopoJSON 跨日界线展开。
- **大气、光影与 UI 叠加层**：实时 3×3 PCF 阴影贴图、90 km 大气瑞利散射光晕、Bloom / Fog / FXAA / HDR / EDL 后处理、球面体素网格（Voxels）、FBM 体积云（`CloudCollection`）、粒子系统、ColumbusView 2.5D、Cardboard 双目分屏及 `egui-wgpu`（0.37.0）Stratakit 交互叠加层。

---

## 四、端到端视觉一致性验证（309 / 309 Sandcastle 案例）

项目构建了基于 Playwright + 真实 Chromium WebGPU 的自动化像素级对比流水线（`tests/e2e/sandcastle-compare.spec.cjs`），在 `960×540` 视口、固定时钟 `2023-12-25T14:00:00Z`、单通道容差 `threshold = 0.25` 下与原版 CesiumJS 1.146 逐帧比对，详见 [视觉对照总结](docs/sandcastle-visual-compare-summary.md) 与 [逐案例对照报告](docs/sandcastle-visual-compare.md)：

| 核心验证指标 | 首轮全量基准（2026-11-13） | Stage D.117 达成状态 | 提升幅度 |
| :--- | :---: | :---: | :---: |
| **差异像素率 ≤ 10% 案例数** | 62 / 309（20.06%） | **309 / 309（100.00%）** | **+247 例（全量达标）** |
| **全库平均差异像素率** | 45.34% | **2.77%** | **-42.57%** |
| **高差异（> 50%）案例数** | 44 / 309 | **0 / 309** | **彻底清零** |
| **渲染稳定性（无崩溃非空）** | 309 / 309 | **309 / 309** | **100% 稳定** |

在线查看所有案例与对比图：
- 案例测试台：[https://jinjun1994.github.io/cesium-rust/bindings/web/sandcastle.html](https://jinjun1994.github.io/cesium-rust/bindings/web/sandcastle.html)
- 视觉对比看板：[https://jinjun1994.github.io/cesium-rust/bindings/web/sandcastle-compare.html](https://jinjun1994.github.io/cesium-rust/bindings/web/sandcastle-compare.html)

---

## 五、架构与性能优化演进路线

### （一）当前主渲染循环的 6 个核心改进方向

结合当前 `crates/cesium-renderer/src/lib.rs` 主渲染循环的实现现状，仍有以下 6 个核心演进方向：

1. **启用 GPU-Driven Rendering（GPU 剔除与间接绘制）**
   - **现状**：目前主渲染循环中 `draws` 仍在 CPU 端执行全量 `ordered.sort_by(...)` 排序，且所有网格均通过 `pass.draw_indexed(0..m.count, 0, 0..1)` 逐个提交（尚未使用 `@compute` 剔除着色器与 `draw_indexed_indirect` / `multi_draw_indexed_indirect`）。
   - **改进方向**：将百万级瓦片/实体的视锥剔除、背面/遮挡剔除与 LOD 选择下沉至 WGSL `@compute` 管线，结合 `IndirectBuffer` 由 GPU 直接生成绘制指令，大幅压低大场景下 CPU 主线程的剔除与 Draw Call 提交耗时。
2. **绘制合批（Instancing）与冗余状态绑定去重**
   - **现状**：渲染循环中大量同材质/同管线图元仍以 `instanceCount = 1`（`0..1`）逐个绘制，且每次绘制都会调用 `pass.set_pipeline(...)` 和 `pass.set_bind_group(1/2, ...)`，未对连续相同状态的绘制跳过冗余绑定。
   - **改进方向**：增加 **Last-Bound State 追踪**，在排序时将 `PipelineKey` 与材质 `BindGroup` 纳入排序键（非透明 Pass 先按管线/材质排序再按前到后深度排序以利用 Early-Z），跳过重复的 `set_pipeline` 与 `set_bind_group(2)`；对重复几何体（如城市建筑实例、植被、点云/公告牌批次）启用硬件实例化（`0..instance_count`）。
3. **Bindless / Texture Array 降低材质绑定开销**
   - **现状**：目前每个材质拥有独立的 `BindGroup`（`set_bind_group(2, &m.material, &[])`），在包含海量异构纹理的 3D Tiles 场景下会带来高频的描述符切换。
   - **改进方向**：在支持的后端启用 `wgpu::Features::TEXTURE_BINDING_ARRAY`（Bindless）或将同类纹理打包为 `Texture2DArray` / 纹理图集，配合 `StorageBuffer` 材质表，实现单次绑定绘制多材质图元。
4. **Render Graph（显式渲染图）重构主循环**
   - **现状**：`cesium-renderer/src/lib.rs` 超过 4,600 行，Shadow Pass、Classification Pass、Main Pass、Picking Pass、Post-Process Pass 与 `egui` Pass 以命令式硬编码串联。
   - **改进方向**：引入轻量级 **Render Graph**，显式声明各 Pass 的读写纹理/缓冲依赖，实现**临时渲染目标内存复用（Transient Resource Aliasing）**以降低高分辨率显存峰值，并支持无阴影/无分类体/无后处理时的**按需 Pass 裁剪**。
5. **消除每帧 CPU 临时堆分配并释放多线程能力**
   - **现状**：`render_with_ui` 每帧存在 `draws.to_vec()`、`overlays.collect::<Vec<_>>()`、`raw_planes: Vec` 等临时 `Vec` 分配；Web 端资源解码（glTF/Draco/SPZ）与几何三角剖分仍在主线程执行。
   - **改进方向**：复用帧级 Scratch Buffer（`clear()` 后复用容量）消除热路径堆分配；原生桌面端利用 `rayon` 并行化场景遍历、矩阵更新与 Uniform 打包；Web 端结合 Web Worker 分担格式解码与地形/GeoJSON 网格细分。
6. **接入 GPU 硬件时间戳（Timestamp Query）与动态降级**
   - **现状**：当前 `StageTimer` 仅测量 CPU 端准备/编码耗时，无法精确观测各 GPU Pass 的真实执行时间。
   - **改进方向**：接入 `wgpu::Features::TIMESTAMP_QUERY`，将 GPU Pass 耗时纳入性能遥测闭环，驱动动态分辨率缩放与 3D Tiles SSE 自动调节，保障复杂场景下稳定满帧。

### （二）借鉴 Three.js / Babylon.js / Cesium.js 的进阶优化路线

1. **WebGPU `RenderBundle` 快照录制**（借鉴 Babylon.js Snapshot Rendering）：当场景集合未增删且透明队列稳定时，利用 `wgpu::RenderBundleEncoder` 预录制不透明主 Pass 的绑定与绘制指令，后续仅相机变化帧直接 `pass.execute_bundles(...)` 提交，将主线程 CPU 录制耗时降至微秒级。
2. **透明度与反走样升级：WBOIT 与 Alpha-to-Coverage**（借鉴 Cesium.js `OIT.js` & Three.js/Babylon.js A2C）：
   - 增加 `Rgba16Float`（Accumulation）+ `R16Float`（Revealage）双 MRT WBOIT 通道，在 `mesh.wgsl` 按 `czm_alphaWeight` 加权累加并在 `post_process.wgsl` 合成，省去 CPU 透明排序并根治交叉穿帮；
   - 在 `PipelineKey` 中增加 `alpha_to_coverage` 标志，配合 MSAA 启用 `MultisampleState::alpha_to_coverage_enabled`，使镂空植被既享 Early-Z 深度写入又具备硬件抗锯齿边缘。
3. **4 级 CSM 级联阴影与 Reverse-Z 深度**（借鉴 Babylon.js / Cesium.js）：将单一 `shadow_matrix` 升级为 4 级 CSM（`Texture2DArray` + 边界羽化），兼顾近景锐利与远景覆盖；引入 `Depth32Float` Reverse-Z（Near=1.0, Far=0.0, `GreaterEqual`），大幅缓解地球大景深 Z-Fighting。
4. **前沿 PBR 物理着色对齐**（借鉴 Three.js / Babylon.js OpenPBR）：在 `mesh.wgsl` 引入 Fdez-Aguera 多次散射能量补偿消除高粗糙度金属掠射暗边，扩展 OpenPBR F82 导体边缘着色与 EON（2025）能量守恒粗糙漫反射，同时保持 `fresnelSchlick2` 连乘展开（`x² * x² * x`）替代 `pow(x, 5.0)`。
5. **`PbrNeutral` 色调映射与半分辨率 SSAO2**（借鉴 Cesium.js / Babylon.js）：在 `post_process.wgsl` 提供 `PbrNeutral` / `ACESFilmic` / `AgX` 切换以保护测绘/倾斜摄影真彩色；增加半分辨率双边滤波 SSAO2 Pass 增强城市峡谷与 BIM 室内立体遮挡感。
6. **顶点压缩与 Transform 脏标记缓存**（借鉴 Babylon.js `_isSynchronized` & Cesium.js `GeometryPipeline`）：将 `cesium_formats::Vertex` 法线压缩为八面体编码（`Snorm8x2` / `Uint32`，节省 83% 法线带宽）并在所有加载路径激活 `Tipsify` 缓存重排；在 `cesium-viewer` 实体层引入 `dirty` / `frozen` 标志位，静止建筑跳过每帧 `DMat4` 矩阵乘法。

### （三）基于 WebGPU 原生特性的深度专项优化

1. **Compute Shader（`@compute`）全链路计算下沉**：
   - **GPU 视锥 / Hi-Z 遮挡剔除 + 间接绘制**：基于上一帧 Hi-Z 深度金字塔与视锥面求交，通过 `atomicAdd` 写入 `DrawIndexedIndirectArgs`，主 Pass 调用 `draw_indexed_indirect` / `multi_draw_indexed_indirect`；
   - **GPU 影像重投影与 Mipmap 实时生成**：使用 `wgpu::StorageTexture` 在 GPU 并行完成 Web Mercator ↔ Geographic 重投影及 GLB/影像 Linear-light Mipmap 链生成；
   - **高斯泼溅（SPZ v2）与粒子系统 GPU 基数排序**：利用 `var<workgroup>` 共享内存实现 GPU 并行 Radix Sort 与粒子物理更新，实现百万级 Splat 零 CPU 阻塞排序。
2. **Storage Buffer（`var<storage, read>`）突破 Uniform 64 KB 限制**：将只读实例矩阵、材质参数表、3D Tiles Batch Table 属性表及海量裁剪多边形顶点放入 `BufferUsages::STORAGE`，着色器通过 `@builtin(instance_index)` / `feature_id` 直接索引，单次绑定支撑数万异构实例零偏移绘制。
3. **BindGroup 按更新频率分层与 Bindless 纹理数组**：严格拆分为 `@group(0)` Frame 级、`@group(1)` Pass 级、`@group(2)` Material/Bindless 级（`TEXTURE_BINDING_ARRAY` / `Texture2DArray`）与 `@group(3)` Object/Instance 级，大幅削减 per-draw 描述符切换。
4. **零拷贝纹理直传与异步流式管线**：`wasm32` 端利用 `queue.copy_external_image_to_texture` 直接将浏览器异步解码的 `ImageBitmap` / 视频帧零拷贝导入 `GPUTexture`；配合 `wgpu::util::StagingBelt` / 环形缓冲合并流式上传，并对转译后的 `CustomShader` 启用异步管线编译消除首帧卡顿。
5. **`RenderBundle` 录制与原生多线程 `CommandEncoder`**：静态帧直接 `execute_bundles` 零循环回放；原生桌面端结合 `rayon` + 多 `CommandEncoder` 并行录制 Shadow / Classification / Main 等 Pass 命令并统一 `queue.submit`。
6. **Subgroups 子群原语与 Timestamp Query 硬件闭环**：在支持的 GPU 上开启 `wgpu::Features::SUBGROUP`（`subgroupAdd` / `subgroupShuffle`）加速 Hi-Z、EDL 与剔除前缀和归约；结合 `TIMESTAMP_QUERY` 精确采集 GPU Pass 耗时，形成自适应 SSE 与动态分辨率调节闭环。

---

## 六、快速开始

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

启动后访问（对应线上 GitHub Pages 地址为 `https://jinjun1994.github.io/cesium-rust/bindings/web/...`）：
- `http://127.0.0.1:8000/bindings/web/sandcastle.html`（Sandcastle 验收台）
- `http://127.0.0.1:8000/bindings/web/sandcastle-compare.html`（视觉差异对比看板）
- `http://127.0.0.1:8000/bindings/web/index.html`（3D Tiles 与地形工作台）

### 2. 运行原生桌面端与测试

```bash
# 运行原生桌面端查看器（Metal / Vulkan / DX12）
cargo run --locked -p cesium-viewer --bin desktop-viewer

# Rust 单元测试与工作区检查
cargo test --workspace

# 安装 Node 测试依赖并运行前端 / 渲染回归测试
npm ci
npm test

# 运行 Sandcastle 视觉对比 E2E（输出三联差异图到 target/e2e-results/sandcastle-diff/）
npm run test:e2e:sandcastle
```

---

## 🖼️ Examples（全量 309 个对比案例）

以下为全部 309 个案例的三联视觉对比图（`CesiumJS 1.146 | Rust WebGPU | 差异热力图`），按像素差异率从低到高排序（也可在 [视觉差异对比看板](https://jinjun1994.github.io/cesium-rust/bindings/web/sandcastle-compare.html) 交互式检索查看）：

1. **Terrain** (`0.00%`)
![Terrain (0.00%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/terrain.webp)

2. **Viewerless Sandcastle** (`0.00%`)
![Viewerless Sandcastle (0.00%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/viewerless.webp)

3. **Cesium World Terrain** (`0.03%`)
![Cesium World Terrain (0.03%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/cesium-world-terrain.webp)

4. **Washington DC 2017** (`0.06%`)
![Washington DC 2017 (0.06%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/washington-dc-2017.webp)

5. **3D Tiles NGA GPM Visualization** (`0.10%`)
![3D Tiles NGA GPM Visualization (0.10%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/3d-tiles-nga-gpm-visualization.webp)

6. **Voxels in 3D Tiles** (`0.11%`)
![Voxels in 3D Tiles (0.11%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/voxels-in-3d-tiles.webp)

7. **Natural Earth II** (`0.16%`)
![Natural Earth II (0.16%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/natural-earth-ii.webp)

8. **Clipping Performance - Dev** (`0.20%`)
![Clipping Performance - Dev (0.20%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/clipping-performance-dev.webp)

9. **iTwin Feature Service** (`0.21%`)
![iTwin Feature Service (0.21%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/itwin-feature-service.webp)

10. **CZML Colors** (`0.22%`)
![CZML Colors (0.22%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/czml-colors.webp)

11. **Camera** (`0.24%`)
![Camera (0.24%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/camera.webp)

12. **Camera Tutorial** (`0.24%`)
![Camera Tutorial (0.24%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/camera-tutorial.webp)

13. **Hello World** (`0.24%`)
![Hello World (0.24%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/hello-world.webp)

14. **HTML Overlays** (`0.24%`)
![HTML Overlays (0.24%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/html-overlays.webp)

15. **Streaming Performance Testing - Dev** (`0.24%`)
![Streaming Performance Testing - Dev (0.24%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/3d-tiles-performance-testing-dev.webp)

16. **Custom Geocoder** (`0.24%`)
![Custom Geocoder (0.24%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/custom-geocoder.webp)

17. **Picking** (`0.24%`)
![Picking (0.24%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/picking.webp)

18. **Terrain Tweaks - Dev** (`0.24%`)
![Terrain Tweaks - Dev (0.24%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/terrain-tweaks-dev.webp)

19. **PointPrimitives - Dev** (`0.24%`)
![PointPrimitives - Dev (0.24%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/pointprimitives-dev.webp)

20. **Points** (`0.24%`)
![Points (0.24%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/points.webp)

21. **Coplanar Polygon Outline - Dev** (`0.24%`)
![Coplanar Polygon Outline - Dev (0.24%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/coplanar-polygon-outline-dev.webp)

22. **Ellipsoid Outline - Dev** (`0.24%`)
![Ellipsoid Outline - Dev (0.24%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/ellipsoid-outline-dev.webp)

23. **Circle Outline - Dev** (`0.24%`)
![Circle Outline - Dev (0.24%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/circle-outline-dev.webp)

24. **Cylinder - Dev** (`0.24%`)
![Cylinder - Dev (0.24%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/cylinder-dev.webp)

25. **Cylinder Outline - Dev** (`0.24%`)
![Cylinder Outline - Dev (0.24%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/cylinder-outline-dev.webp)

26. **Geometry Offset Attribute - Dev** (`0.24%`)
![Geometry Offset Attribute - Dev (0.24%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/geometry-offset-attribute-dev.webp)

27. **Rectangle Outline - Dev** (`0.24%`)
![Rectangle Outline - Dev (0.24%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/rectangle-outline-dev.webp)

28. **Material - Dev** (`0.24%`)
![Material - Dev (0.24%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/material-dev.webp)

29. **Box Outline - Dev** (`0.25%`)
![Box Outline - Dev (0.25%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/box-outline-dev.webp)

30. **Ellipsoid - Dev** (`0.25%`)
![Ellipsoid - Dev (0.25%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/ellipsoid-dev.webp)

31. **Coplanar Polygon - Dev** (`0.25%`)
![Coplanar Polygon - Dev (0.25%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/coplanar-polygon-dev.webp)

32. **Corridor - Dev** (`0.25%`)
![Corridor - Dev (0.25%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/corridor-dev.webp)

33. **CZML Position Definitions** (`0.25%`)
![CZML Position Definitions (0.25%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/czml-position-definitions.webp)

34. **Ellipse Outline - Dev** (`0.25%`)
![Ellipse Outline - Dev (0.25%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/ellipse-outline-dev.webp)

35. **Sphere - Dev** (`0.25%`)
![Sphere - Dev (0.25%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/sphere-dev.webp)

36. **Polygon Texture Coordinates - Dev** (`0.25%`)
![Polygon Texture Coordinates - Dev (0.25%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/polygon-texture-coordinates-dev.webp)

37. **Corridor Outline - Dev** (`0.25%`)
![Corridor Outline - Dev (0.25%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/corridor-outline-dev.webp)

38. **Sphere Outline - Dev** (`0.25%`)
![Sphere Outline - Dev (0.25%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/sphere-outline-dev.webp)

39. **Polyline Volume Outline - Dev** (`0.25%`)
![Polyline Volume Outline - Dev (0.25%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/polyline-volume-outline-dev.webp)

40. **Ellipse - Dev** (`0.26%`)
![Ellipse - Dev (0.26%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/ellipse-dev.webp)

41. **Rectangle - Dev** (`0.26%`)
![Rectangle - Dev (0.26%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/rectangle-dev.webp)

42. **Box - Dev** (`0.26%`)
![Box - Dev (0.26%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/box-dev.webp)

43. **Circle - Dev** (`0.26%`)
![Circle - Dev (0.26%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/circle-dev.webp)

44. **Polyline Volume - Dev** (`0.26%`)
![Polyline Volume - Dev (0.26%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/polyline-volume-dev.webp)

45. **Web Map Tile Service with Time** (`0.26%`)
![Web Map Tile Service with Time (0.26%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/web-map-tile-service-with-time.webp)

46. **Wall - Dev** (`0.27%`)
![Wall - Dev (0.27%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/wall-dev.webp)

47. **Wall Outline - Dev** (`0.27%`)
![Wall Outline - Dev (0.27%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/wall-outline-dev.webp)

48. **Polygon Outline - Dev** (`0.28%`)
![Polygon Outline - Dev (0.28%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/polygon-outline-dev.webp)

49. **DataSource Ordering** (`0.28%`)
![DataSource Ordering (0.28%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/datasource-ordering.webp)

50. **Simple Polyline - Dev** (`0.29%`)
![Simple Polyline - Dev (0.29%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/simple-polyline-dev.webp)

51. **3D Tiles Styling** (`0.30%`)
![3D Tiles Styling (0.30%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/3d-tiles-batch-table-hierarchy.webp)

52. **Ellipsoid Surface - Dev** (`0.31%`)
![Ellipsoid Surface - Dev (0.31%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/ellipsoid-surface-dev.webp)

53. **Polyline - Dev** (`0.31%`)
![Polyline - Dev (0.31%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/polyline-dev.webp)

54. **ArcGIS Tiled Elevation Terrain** (`0.31%`)
![ArcGIS Tiled Elevation Terrain (0.31%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/arcgis-tiled-elevation-terrain.webp)

55. **Imagery Adjustment** (`0.31%`)
![Imagery Adjustment (0.31%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/imagery-adjustment.webp)

56. **Polygon - Dev** (`0.34%`)
![Polygon - Dev (0.34%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/polygon-dev.webp)

57. **Shared Context** (`0.34%`)
![Shared Context (0.34%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/shared-context.webp)

58. **Cartographic Limit Rectangle** (`0.35%`)
![Cartographic Limit Rectangle (0.35%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/cartographic-limit-rectangle.webp)

59. **CZML Polygon - Intervals, Availability** (`0.36%`)
![CZML Polygon - Intervals, Availability (0.36%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/czml-polygon-intervals-availability.webp)

60. **Classification** (`0.36%`)
![Classification (0.36%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/classification.webp)

61. **CZML Billboard and Label** (`0.37%`)
![CZML Billboard and Label (0.37%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/czml-billboard-and-label.webp)

62. **Wall** (`0.37%`)
![Wall (0.37%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/wall.webp)

63. **Terrain Performance - Dev** (`0.39%`)
![Terrain Performance - Dev (0.39%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/terrain-performance-dev.webp)

64. **KML Tours** (`0.39%`)
![KML Tours (0.39%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/kml-tours.webp)

65. **Offline** (`0.39%`)
![Offline (0.39%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/offline.webp)

66. **CZML Point - Time Dynamic** (`0.41%`)
![CZML Point - Time Dynamic (0.41%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/czml-point-time-dynamic.webp)

67. **Cylinders and Cones** (`0.42%`)
![Cylinders and Cones (0.42%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/cylinders-and-cones.webp)

68. **3D Tiles Interior** (`0.43%`)
![3D Tiles Interior (0.43%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/3d-tiles-interior.webp)

69. **Corridor** (`0.43%`)
![Corridor (0.43%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/corridor.webp)

70. **Geometry Offset Attribute box cylinder ellipsoid - Dev** (`0.44%`)
![Geometry Offset Attribute box cylinder ellipsoid - Dev (0.44%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/geometry-offset-attribute-box-cylinder-ellipsoid-dev.webp)

71. **Expand Clustered Billboards** (`0.44%`)
![Expand Clustered Billboards (0.44%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/star-burst.webp)

72. **Earth at Night** (`0.44%`)
![Earth at Night (0.44%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/earth-at-night.webp)

73. **Imagery Assets available from ion** (`0.46%`)
![Imagery Assets available from ion (0.46%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/imagery-assets-available-from-ion.webp)

74. **Polyline Material - Dev** (`0.47%`)
![Polyline Material - Dev (0.47%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/polyline-material-dev.webp)

75. **CZML Corridor** (`0.47%`)
![CZML Corridor (0.47%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/czml-corridor.webp)

76. **Parallels and Meridians** (`0.47%`)
![Parallels and Meridians (0.47%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/parallels-and-meridians.webp)

77. **PAMAP Terrain** (`0.48%`)
![PAMAP Terrain (0.48%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/pamap-terrain.webp)

78. **Google Earth Enterprise** (`0.50%`)
![Google Earth Enterprise (0.50%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/google-earth-enterprise.webp)

79. **Volumes - Dev** (`0.51%`)
![Volumes - Dev (0.51%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/volumes-dev.webp)

80. **Polyline Color - Dev** (`0.53%`)
![Polyline Color - Dev (0.53%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/polyline-color-dev.webp)

81. **Plane** (`0.55%`)
![Plane (0.55%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/plane.webp)

82. **Sentinel-2** (`0.56%`)
![Sentinel-2 (0.56%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/sentinel-2.webp)

83. **Cesium Inspector** (`0.56%`)
![Cesium Inspector (0.56%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/cesium-inspector.webp)

84. **CZML Cones and Cylinders** (`0.56%`)
![CZML Cones and Cylinders (0.56%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/czml-cones-and-cylinders.webp)

85. **ArcGIS MapServer** (`0.58%`)
![ArcGIS MapServer (0.58%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/arcgis-mapserver.webp)

86. **Polylines - Dev** (`0.58%`)
![Polylines - Dev (0.58%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/polylines-dev.webp)

87. **Moon** (`0.59%`)
![Moon (0.59%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/moon.webp)

88. **Globe Translucency** (`0.61%`)
![Globe Translucency (0.61%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/globe-translucency.webp)

89. **Resolution Scaling** (`0.62%`)
![Resolution Scaling (0.62%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/resolution-scaling.webp)

90. **Blue Marble** (`0.62%`)
![Blue Marble (0.62%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/blue-marble.webp)

91. **Labels** (`0.62%`)
![Labels (0.62%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/labels.webp)

92. **BillboardClampToGround - Dev** (`0.62%`)
![BillboardClampToGround - Dev (0.62%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/billboardclamptoground-dev.webp)

93. **Per-Feature Post Processing** (`0.66%`)
![Per-Feature Post Processing (0.66%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/per-feature-post-processing.webp)

94. **Fog Post Process** (`0.68%`)
![Fog Post Process (0.68%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/fog-post-process.webp)

95. **Per Instance Color - Dev** (`0.71%`)
![Per Instance Color - Dev (0.71%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/per-instance-color-dev.webp)

96. **Clock** (`0.72%`)
![Clock (0.72%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/clock.webp)

97. **Billboards Instancing - Dev** (`0.80%`)
![Billboards Instancing - Dev (0.80%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/billboards-instancing-dev.webp)

98. **Billboards - Dev** (`0.83%`)
![Billboards - Dev (0.83%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/billboards-dev.webp)

99. **Labels - Dev** (`0.84%`)
![Labels - Dev (0.84%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/labels-dev.webp)

100. **Time Dynamic Point Cloud** (`0.85%`)
![Time Dynamic Point Cloud (0.85%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/time-dynamic-point-cloud.webp)

101. **CZML Reference Properties** (`0.88%`)
![CZML Reference Properties (0.88%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/czml-reference-properties.webp)

102. **Voxel Rendering** (`0.88%`)
![Voxel Rendering (0.88%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/voxels.webp)

103. **Entity tracking** (`0.88%`)
![Entity tracking (0.88%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/entity-tracking.webp)

104. **BIM Design Model with 3D Tiles** (`0.93%`)
![BIM Design Model with 3D Tiles (0.93%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/3d-tiles-bim.webp)

105. **SplitDirection** (`0.93%`)
![SplitDirection (0.93%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/splitdirection.webp)

106. **Box** (`0.95%`)
![Box (0.95%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/box.webp)

107. **CZML Box** (`0.95%`)
![CZML Box (0.95%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/czml-box.webp)

108. **3D Tiles Edge Visibility** (`0.97%`)
![3D Tiles Edge Visibility (0.97%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/3d-tiles-edge-visibility.webp)

109. **Client-side Snapping - Dev** (`0.97%`)
![Client-side Snapping - Dev (0.97%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/client-side-snapping-dev.webp)

110. **High Dynamic Range** (`1.01%`)
![High Dynamic Range (1.01%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/high-dynamic-range.webp)

111. **Imagery Color To Alpha** (`1.04%`)
![Imagery Color To Alpha (1.04%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/imagery-color-to-alpha.webp)

112. **iTwin Gaussian Splats** (`1.04%`)
![iTwin Gaussian Splats (1.04%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/itwin-gaussian-splats.webp)

113. **Polylines On Terrain - Dev** (`1.06%`)
![Polylines On Terrain - Dev (1.06%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/polylines-on-terrain-dev.webp)

114. **Google Photorealistic 3D Tiles** (`1.08%`)
![Google Photorealistic 3D Tiles (1.08%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/google-photorealistic-3d-tiles.webp)

115. **Volumetric Cloud** (`1.10%`)
![Volumetric Cloud (1.10%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/volumecloud.webp)

116. **Particle System Fireworks** (`1.11%`)
![Particle System Fireworks (1.11%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/particle-system-fireworks.webp)

117. **GeoJSON and TopoJSON** (`1.15%`)
![GeoJSON and TopoJSON (1.15%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/geojson-and-topojson.webp)

118. **Camera Controllers for Asset Inspection** (`1.17%`)
![Camera Controllers for Asset Inspection (1.17%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/camera-controllers.webp)

119. **CZML ZIndex** (`1.22%`)
![CZML ZIndex (1.22%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/czml-zindex.webp)

120. **3D Tiles Clipping Planes** (`1.22%`)
![3D Tiles Clipping Planes (1.22%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/3d-tiles-clipping-planes.webp)

121. **Circles and Ellipses** (`1.23%`)
![Circles and Ellipses (1.23%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/circles-and-ellipses.webp)

122. **Custom Post Process** (`1.27%`)
![Custom Post Process (1.27%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/custom-post-process.webp)

123. **CZML Circles and Ellipses** (`1.27%`)
![CZML Circles and Ellipses (1.27%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/czml-circles-and-ellipses.webp)

124. **Clamp to 3D Model** (`1.30%`)
![Clamp to 3D Model (1.30%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/clamp-to-3d-model.webp)

125. **CZML Custom Properties** (`1.34%`)
![CZML Custom Properties (1.34%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/czml-custom-properties.webp)

126. **3D Tiles Point Cloud Styling** (`1.37%`)
![3D Tiles Point Cloud Styling (1.37%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/3d-tiles-point-cloud-styling.webp)

127. **Azure 2D Tiles** (`1.41%`)
![Azure 2D Tiles (1.41%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/azure-2d-tiles.webp)

128. **CZML Polyline** (`1.43%`)
![CZML Polyline (1.43%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/czml-polyline.webp)

129. **Styled glTF Lines - Dev** (`1.44%`)
![Styled glTF Lines - Dev (1.44%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/styled-gltf-lines-dev.webp)

130. **Display Conditions - Dev** (`1.44%`)
![Display Conditions - Dev (1.44%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/display-conditions-dev.webp)

131. **Distance Display Conditions** (`1.44%`)
![Distance Display Conditions (1.44%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/distance-display-conditions.webp)

132. **Offset 3D Tileset Height** (`1.45%`)
![Offset 3D Tileset Height (1.45%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/3d-tiles-adjust-height.webp)

133. **Rotatable 2D Map** (`1.45%`)
![Rotatable 2D Map (1.45%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/rotatable-2d-map.webp)

134. **CZML Model Data URL** (`1.50%`)
![CZML Model Data URL (1.50%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/czml-model-data-url.webp)

135. **Scene Rendering Performance** (`1.52%`)
![Scene Rendering Performance (1.52%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/scene-rendering-performance.webp)

136. **CZML Spheres and Ellipsoids** (`1.52%`)
![CZML Spheres and Ellipsoids (1.52%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/czml-spheres-and-ellipsoids.webp)

137. **Rectangle** (`1.53%`)
![Rectangle (1.53%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/rectangle.webp)

138. **Terrain Exaggeration** (`1.55%`)
![Terrain Exaggeration (1.55%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/terrain-exaggeration.webp)

139. **Projection** (`1.55%`)
![Projection (1.55%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/projection.webp)

140. **CDB Metadata in 3D Tiles** (`1.56%`)
![CDB Metadata in 3D Tiles (1.56%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/3d-tiles-1.1-cdb-yemen.webp)

141. **Picking - Dev** (`1.56%`)
![Picking - Dev (1.56%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/picking-dev.webp)

142. **Atmosphere** (`1.58%`)
![Atmosphere (1.58%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/atmosphere.webp)

143. **Materials** (`1.58%`)
![Materials (1.58%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/materials.webp)

144. **3D Models Articulations - Dev** (`1.58%`)
![3D Models Articulations - Dev (1.58%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/3d-models-articulations-dev.webp)

145. **Billboards** (`1.59%`)
![Billboards (1.59%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/billboards.webp)

146. **CZML Rectangle** (`1.61%`)
![CZML Rectangle (1.61%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/czml-rectangle.webp)

147. **glTF Models** (`1.62%`)
![glTF Models (1.62%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/3d-models.webp)

148. **Polyline** (`1.62%`)
![Polyline (1.62%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/polyline.webp)

149. **Material with Custom GLSL** (`1.67%`)
![Material with Custom GLSL (1.67%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/material-with-custom-glsl.webp)

150. **Web Map Service (WMS)** (`1.68%`)
![Web Map Service (WMS) (1.68%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/web-map-service-wms.webp)

151. **Spheres and Ellipsoids** (`1.71%`)
![Spheres and Ellipsoids (1.71%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/spheres-and-ellipsoids.webp)

152. **Frustum - Dev** (`1.72%`)
![Frustum - Dev (1.72%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/frustum-dev.webp)

153. **KML** (`1.73%`)
![KML (1.73%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/kml.webp)

154. **Ambient Occlusion** (`1.75%`)
![Ambient Occlusion (1.75%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/ambient-occlusion.webp)

155. **Google Photorealistic 3D Tiles with Building Insert** (`1.77%`)
![Google Photorealistic 3D Tiles with Building Insert (1.77%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/google-photorealistic-3d-tiles-with-building-insert.webp)

156. **Show or Hide Entities** (`1.78%`)
![Show or Hide Entities (1.78%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/show-or-hide-entities.webp)

157. **CZML Wall** (`1.83%`)
![CZML Wall (1.83%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/czml-wall.webp)

158. **Map Pins** (`1.85%`)
![Map Pins (1.85%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/map-pins.webp)

159. **Interpolation** (`1.85%`)
![Interpolation (1.85%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/interpolation.webp)

160. **Ground Primitive Materials - Dev** (`1.86%`)
![Ground Primitive Materials - Dev (1.86%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/ground-primitive-materials-dev.webp)

161. **CZML 3D Tiles** (`1.90%`)
![CZML 3D Tiles (1.90%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/czml-3d-tiles.webp)

162. **Time Dependent Path Graphics** (`1.90%`)
![Time Dependent Path Graphics (1.90%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/time-dependent-path-graphics.webp)

163. **3D Tiles Split - Dev** (`1.91%`)
![3D Tiles Split - Dev (1.91%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/3d-tiles-split-dev.webp)

164. **Cloud Parameters** (`1.94%`)
![Cloud Parameters (1.94%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/cloud-parameters.webp)

165. **Polygon** (`1.97%`)
![Polygon (1.97%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/polygon.webp)

166. **CZML Polygon - Interpolating References** (`2.00%`)
![CZML Polygon - Interpolating References (2.00%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/czml-polygon-interpolating-references.webp)

167. **3D Tiles Picking - Dev** (`2.00%`)
![3D Tiles Picking - Dev (2.00%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/3d-tiles-picking-dev.webp)

168. **Z-Indexing Geometry** (`2.02%`)
![Z-Indexing Geometry (2.02%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/z-indexing-geometry.webp)

169. **CZML Model - Node Transformations** (`2.13%`)
![CZML Model - Node Transformations (2.13%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/czml-model-node-transformations.webp)

170. **3D Tiles Feature Picking** (`2.22%`)
![3D Tiles Feature Picking (2.22%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/3d-tiles-feature-picking.webp)

171. **Geometry and Appearances - Dev** (`2.40%`)
![Geometry and Appearances - Dev (2.40%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/geometry-and-appearances-dev.webp)

172. **Export KML** (`2.43%`)
![Export KML (2.43%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/export-kml.webp)

173. **Globe Materials** (`2.50%`)
![Globe Materials (2.50%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/globe-materials.webp)

174. **Sample Height from 3D Tiles** (`2.53%`)
![Sample Height from 3D Tiles (2.53%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/sample-height-from-3d-tiles.webp)

175. **Fog** (`2.55%`)
![Fog (2.55%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/fog.webp)

176. **Time Dynamic Wheels** (`2.59%`)
![Time Dynamic Wheels (2.59%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/time-dynamic-wheels.webp)

177. **Web Map Tile Service Picking** (`2.60%`)
![Web Map Tile Service Picking (2.60%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/web-map-tile-service-picking.webp)

178. **CZML** (`2.69%`)
![CZML (2.69%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/czml.webp)

179. **Custom Primitive - Dev** (`2.73%`)
![Custom Primitive - Dev (2.73%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/custom-primitive-dev.webp)

180. **Custom Per-Feature Post Process** (`2.76%`)
![Custom Per-Feature Post Process (2.76%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/custom-per-feature-post-process.webp)

181. **glTF Models — Development** (`2.78%`)
![glTF Models — Development (2.78%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/3d-models-dev.webp)

182. **Underground Color** (`2.83%`)
![Underground Color (2.83%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/underground-color.webp)

183. **Coloring and Styling glTF Models** (`2.88%`)
![Coloring and Styling glTF Models (2.88%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/3d-models-coloring.webp)

184. **Terrain Entity Batching - Dev** (`2.89%`)
![Terrain Entity Batching - Dev (2.89%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/terrain-entity-batching-dev.webp)

185. **Lighting** (`2.97%`)
![Lighting (2.97%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/lighting.webp)

186. **S2 Globe with 3D Tiles** (`3.01%`)
![S2 Globe with 3D Tiles (3.01%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/3d-tiles-1.1-s2-globe.webp)

187. **LocalToFixedFrame** (`3.06%`)
![LocalToFixedFrame (3.06%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/localtofixedframe.webp)

188. **I3S Consumption Cesium Demo** (`3.06%`)
![I3S Consumption Cesium Demo (3.06%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/i3s-3d-object-layer.webp)

189. **Drawing on Terrain** (`3.18%`)
![Drawing on Terrain (3.18%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/drawing-on-terrain.webp)

190. **Custom Shaders 3D Tiles** (`3.19%`)
![Custom Shaders 3D Tiles (3.19%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/custom-shaders-3d-tiles.webp)

191. **Design Model – Metadata Styling** (`3.20%`)
![Design Model – Metadata Styling (3.20%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/aec-metadata-styling.webp)

192. **Depth of Field** (`3.28%`)
![Depth of Field (3.28%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/depth-of-field.webp)

193. **MSAA** (`3.34%`)
![MSAA (3.34%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/msaa.webp)

194. **Global Bathymetry** (`3.36%`)
![Global Bathymetry (3.36%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/bathymetry.webp)

195. **Polyline Dash** (`3.43%`)
![Polyline Dash (3.43%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/polyline-dash.webp)

196. **Imagery Layers Texture Filters** (`3.50%`)
![Imagery Layers Texture Filters (3.50%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/imagery-layers-texture-filters.webp)

197. **Callback Property** (`3.54%`)
![Callback Property (3.54%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/callback-property.webp)

198. **HeadingPitchRoll** (`3.80%`)
![HeadingPitchRoll (3.80%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/headingpitchroll.webp)

199. **Globe Interior** (`4.15%`)
![Globe Interior (4.15%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/globe-interior.webp)

200. **Bloom** (`4.16%`)
![Bloom (4.16%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/bloom.webp)

201. **Imagery Layers** (`4.16%`)
![Imagery Layers (4.16%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/imagery-layers.webp)

202. **CZML Model** (`4.19%`)
![CZML Model (4.19%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/czml-model.webp)

203. **Post Processing** (`4.44%`)
![Post Processing (4.44%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/post-processing.webp)

204. **Cesium Widget** (`4.51%`)
![Cesium Widget (4.51%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/cesium-widget.webp)

205. **ArcticDEM** (`4.52%`)
![ArcticDEM (4.52%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/arcticdem.webp)

206. **Globe Materials – Water Mask Elevation Map** (`4.63%`)
![Globe Materials – Water Mask Elevation Map (4.63%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/globe-materials-water-mask-elevation-map.webp)

207. **Edge Visibility - Dev** (`4.73%`)
![Edge Visibility - Dev (4.73%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/edge-visibility-dev.webp)

208. **Globe Materials – 3D Tiles Terrain** (`4.82%`)
![Globe Materials – 3D Tiles Terrain (4.82%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/globe-materials-3d-tiles-terrain.webp)

209. **Imagery Cutout** (`4.97%`)
![Imagery Cutout (4.97%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/imagery-cutout.webp)

210. **Custom DataSource** (`5.04%`)
![Custom DataSource (5.04%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/custom-datasource.webp)

211. **Geometry and Appearances** (`5.06%`)
![Geometry and Appearances (5.06%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/geometry-and-appearances.webp)

212. **3D Tiles Formats** (`5.07%`)
![3D Tiles Formats (5.07%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/3d-tiles-formats.webp)

213. **3D Models Node Explorer - Dev** (`5.20%`)
![3D Models Node Explorer - Dev (5.20%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/3d-models-node-explorer-dev.webp)

214. **Custom Shaders Models** (`5.23%`)
![Custom Shaders Models (5.23%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/custom-shaders-models.webp)

215. **Clustering** (`5.32%`)
![Clustering (5.32%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/clustering.webp)

216. **3D Tiles Gaussian Splats – Multiple LODs** (`5.46%`)
![3D Tiles Gaussian Splats – Multiple LODs (5.46%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/3d-tiles-gaussian-splats-with-lod.webp)

217. **Design Model – Category Filtering** (`5.62%`)
![Design Model – Category Filtering (5.62%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/aec-isolate-by-category.webp)

218. **Particle System Weather** (`5.68%`)
![Particle System Weather (5.68%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/particle-system-weather.webp)

219. **Partial Ellipsoids** (`5.71%`)
![Partial Ellipsoids (5.71%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/partial-ellipsoids.webp)

220. **Ground Polyline Material - Dev** (`5.88%`)
![Ground Polyline Material - Dev (5.88%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/ground-polyline-material-dev.webp)

221. **Multiple Shadows - Dev** (`5.90%`)
![Multiple Shadows - Dev (5.90%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/multiple-shadows-dev.webp)

222. **Terrain Clipping Planes** (`6.03%`)
![Terrain Clipping Planes (6.03%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/terrain-clipping-planes.webp)

223. **Shadows** (`6.55%`)
![Shadows (6.55%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/shadows.webp)

224. **Geometry Height Reference** (`6.56%`)
![Geometry Height Reference (6.56%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/geometry-height-reference.webp)

225. **Image-Based Lighting** (`6.80%`)
![Image-Based Lighting (6.80%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/image-based-lighting.webp)

226. **Polyline Volume** (`7.07%`)
![Polyline Volume (7.07%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/polyline-volume.webp)

227. **Physically-Based Materials** (`7.43%`)
![Physically-Based Materials (7.43%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/physically-based-materials.webp)

228. **glTF Planar Fill - Dev** (`7.78%`)
![glTF Planar Fill - Dev (7.78%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/gltf-planar-fill-dev.webp)

229. **3D Tiles Photogrammetry** (`7.78%`)
![3D Tiles Photogrammetry (7.78%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/3d-tiles-photogrammetry.webp)

230. **Multiple Synced Views** (`7.94%`)
![Multiple Synced Views (7.94%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/multiple-synced-views.webp)

231. **CZML Polygon** (`7.95%`)
![CZML Polygon (7.95%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/czml-polygon.webp)

232. **3D Tiles Gaussian Splats** (`8.00%`)
![3D Tiles Gaussian Splats (8.00%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/3d-tiles-gaussian-splatting.webp)

233. **Shadows - Dev** (`8.05%`)
![Shadows - Dev (8.05%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/shadows-dev.webp)

234. **Cesium OSM Buildings** (`8.08%`)
![Cesium OSM Buildings (8.08%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/cesium-osm-buildings.webp)

235. **Vertical Exaggeration with 3D Tiles** (`8.10%`)
![Vertical Exaggeration with 3D Tiles (8.10%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/3d-tiles-vertical-exaggeration.webp)

236. **3D Tiles Compare** (`8.70%`)
![3D Tiles Compare (8.70%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/3d-tiles-compare.webp)

237. **Timeline Demo** (`8.79%`)
![Timeline Demo (8.79%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/timeline.webp)

238. **3D Tiles Terrain Classification** (`8.84%`)
![3D Tiles Terrain Classification (8.84%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/3d-tiles-terrain-classification.webp)

239. **Multifrustum Snapping - Dev** (`8.85%`)
![Multifrustum Snapping - Dev (8.85%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/multifrustum-snapping-dev.webp)

240. **LensFlare** (`8.91%`)
![LensFlare (8.91%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/lensflare.webp)

241. **CZML Point** (`8.98%`)
![CZML Point (8.98%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/czml-point.webp)

242. **Pick From Ray - Dev** (`8.99%`)
![Pick From Ray - Dev (8.99%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/pick-from-ray-dev.webp)

243. **KHR_mesh_primitive_restart - Dev** (`9.06%`)
![KHR_mesh_primitive_restart - Dev (9.06%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/khr-mesh-primitive-restart-dev.webp)

244. **Design Model – Layer Control and Metadata Picking** (`9.08%`)
![Design Model – Layer Control and Metadata Picking (9.08%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/aec-architectural-design.webp)

245. **Custom Shaders Property Textures** (`9.12%`)
![Custom Shaders Property Textures (9.12%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/custom-shaders-property-textures.webp)

246. **3D Tiles Point Cloud** (`9.28%`)
![3D Tiles Point Cloud (9.28%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/3d-tiles-point-cloud.webp)

247. **PBR Lighting - Dev** (`9.36%`)
![PBR Lighting - Dev (9.36%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/pbr-lighting-dev.webp)

248. **CZML Polyline Volume** (`9.65%`)
![CZML Polyline Volume (9.65%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/czml-polyline-volume.webp)

249. **Classification Types** (`9.76%`)
![Classification Types (9.76%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/classification-types.webp)

250. **GeoJSON simplestyle** (`9.91%`)
![GeoJSON simplestyle (9.91%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/geojson-simplestyle.webp)

251. **Clamp Model to Ground** (`9.96%`)
![Clamp Model to Ground (9.96%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/clamp-model-to-ground.webp)

252. **3D Tiles Point Cloud Shading** (`9.98%`)
![3D Tiles Point Cloud Shading (9.98%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/3d-tiles-point-cloud-shading.webp)

253. **Vector 3D Tiles** (`9.98%`)
![Vector 3D Tiles (9.98%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/vector-3d-tiles.webp)

254. **3D Tiles Photogrammetry Classification** (`11.13%`)
![3D Tiles Photogrammetry Classification (11.13%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/3d-tiles-photogrammetry-classification.webp)

255. **FXAA** (`11.41%`)
![FXAA (11.41%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/fxaa.webp)

256. **Relative Paths** (`11.60%`)
![Relative Paths (11.60%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/relative-paths.webp)

257. **Many Clipping Planes - Dev** (`11.61%`)
![Many Clipping Planes - Dev (11.61%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/many-clipping-planes-dev.webp)

258. **Mars** (`11.85%`)
![Mars (11.85%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/mars.webp)

259. **Ground Primitive - Dev** (`12.04%`)
![Ground Primitive - Dev (12.04%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/ground-primitive-dev.webp)

260. **CZML Path** (`12.47%`)
![CZML Path (12.47%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/czml-path.webp)

261. **glTF PBR Next** (`12.70%`)
![glTF PBR Next (12.70%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/gltf-pbr-extensions.webp)

262. **Japan Buildings** (`12.72%`)
![Japan Buildings (12.72%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/japan-buildings.webp)

263. **3D Tiles Point Cloud Classification** (`13.05%`)
![3D Tiles Point Cloud Classification (13.05%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/3d-tiles-point-cloud-classification.webp)

264. **I3S Building Scene Cesium Demo** (`13.11%`)
![I3S Building Scene Cesium Demo (13.11%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/i3s-building-scene-layer.webp)

265. **Bing Maps Labels Only** (`14.24%`)
![Bing Maps Labels Only (14.24%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/bing-maps-labels-only.webp)

266. **3D Tiles Interactivity** (`15.49%`)
![3D Tiles Interactivity (15.49%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/3d-tiles-interactivity.webp)

267. **CZML Model Articulations** (`15.95%`)
![CZML Model Articulations (15.95%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/czml-model-articulations.webp)

268. **3D Tiles Feature Styling** (`16.14%`)
![3D Tiles Feature Styling (16.14%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/3d-tiles-feature-styling.webp)

269. **Callback Position Property** (`16.16%`)
![Callback Position Property (16.16%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/callback-position-property.webp)

270. **Clouds** (`16.26%`)
![Clouds (16.26%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/clouds.webp)

271. **3D Tiles Gaussian Splats – Mesh Comparison** (`16.46%`)
![3D Tiles Gaussian Splats – Mesh Comparison (16.46%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/3d-tiles-gaussian-splatting-comparison.webp)

272. **3D Tiles Photogrammetry with KTX2** (`16.71%`)
![3D Tiles Photogrammetry with KTX2 (16.71%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/3d-tiles-1.1-photogrammetry.webp)

273. **Montreal Point Cloud** (`16.94%`)
![Montreal Point Cloud (16.94%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/montreal-point-cloud.webp)

274. **Elevation Band Material** (`17.38%`)
![Elevation Band Material (17.38%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/elevation-band-material.webp)

275. **Manually Controlled Animation** (`18.13%`)
![Manually Controlled Animation (18.13%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/manually-controlled-animation.webp)

276. **Imagery Layers Split** (`18.33%`)
![Imagery Layers Split (18.33%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/imagery-layers-split.webp)

277. **Cardboard** (`18.50%`)
![Cardboard (18.50%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/cardboard.webp)

278. **Clamp Entities to Ground** (`19.41%`)
![Clamp Entities to Ground (19.41%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/clamp-entities-to-ground.webp)

279. **Aerometrex San Francisco** (`19.42%`)
![Aerometrex San Francisco (19.42%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/aerometrex-san-francisco.webp)

280. **GPX** (`19.55%`)
![GPX (19.55%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/gpx.webp)

281. **Video** (`19.68%`)
![Video (19.68%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/video.webp)

282. **Imagery Layers Manipulation** (`20.22%`)
![Imagery Layers Manipulation (20.22%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/imagery-layers-manipulation.webp)

283. **Styled glTF Points - Dev** (`20.24%`)
![Styled glTF Points - Dev (20.24%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/styled-gltf-points-dev.webp)

284. **Particle System Tails** (`20.57%`)
![Particle System Tails (20.57%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/particle-system-tails.webp)

285. **Multi-part CZML** (`21.00%`)
![Multi-part CZML (21.00%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/multi-part-czml.webp)

286. **Procedural Terrain** (`21.32%`)
![Procedural Terrain (21.32%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/procedural-terrain.webp)

287. **Clipping Regions** (`23.24%`)
![Clipping Regions (23.24%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/clipping-regions.webp)

288. **3D Tiles Photogrammetry Classification** (`24.06%`)
![3D Tiles Photogrammetry Classification (24.06%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/3d-tiles-1.1-photogrammetry-classification.webp)

289. **3D Tiles Inspector** (`25.78%`)
![3D Tiles Inspector (25.78%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/3d-tiles-inspector.webp)

290. **I3S Consumption Cesium Demo** (`26.24%`)
![I3S Consumption Cesium Demo (26.24%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/i3s-integratedmesh-layer.webp)

291. **Global Rivers Vector Tiles with Property-based LOD** (`26.28%`)
![Global Rivers Vector Tiles with Property-based LOD (26.28%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/3d-tiles-property-lod-river.webp)

292. **Constant LOD - Dev** (`26.45%`)
![Constant LOD - Dev (26.45%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/constant-lod-dev.webp)

293. **3D Native Vector Data** (`26.77%`)
![3D Native Vector Data (26.77%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/3d-tiles-3d-native-vector.webp)

294. **I3S Feature Picking Cesium Demo** (`27.07%`)
![I3S Feature Picking Cesium Demo (27.07%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/i3s-feature-picking.webp)

295. **Design Model – Elements API Query** (`27.83%`)
![Design Model – Elements API Query (27.83%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/aec-elements-api-query.webp)

296. **Voxel Picking** (`28.04%`)
![Voxel Picking (28.04%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/voxel-picking.webp)

297. **Design Model – Tileset Metadata Filtering** (`28.82%`)
![Design Model – Tileset Metadata Filtering (28.82%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/aec-tileset-metadata-filtering.webp)

298. **Google 2D Tiles with Custom Styles** (`29.35%`)
![Google 2D Tiles with Custom Styles (29.35%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/google-2d-tiles-with-custom-styles.webp)

299. **Ion Snapping - Dev** (`30.69%`)
![Ion Snapping - Dev (30.69%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/ion-snapping-dev.webp)

300. **AEC Snapping** (`32.08%`)
![AEC Snapping (32.08%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/aec-snapping.webp)

301. **Hybrid Snapping - Dev** (`32.23%`)
![Hybrid Snapping - Dev (32.23%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/hybrid-snapping-dev.webp)

302. **Overlay Imagery on 3D Tiles** (`32.82%`)
![Overlay Imagery on 3D Tiles (32.82%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/drape-imagery-on-3d-tiles.webp)

303. **Design Model – Terrain Inset** (`39.87%`)
![Design Model – Terrain Inset (39.87%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/aec-clipping.webp)

304. **iModel Mesh Export Service** (`48.14%`)
![iModel Mesh Export Service (48.14%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/imodel-mesh-export-service.webp)

305. **Particle System** (`48.71%`)
![Particle System (48.71%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/particle-system.webp)

306. **Polylines on 3D Tiles** (`54.56%`)
![Polylines on 3D Tiles (54.56%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/polylines-on-3d-tiles.webp)

307. **Google Street View Panorama** (`74.04%`)
![Google Street View Panorama (74.04%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/google-streetview-panorama.webp)

308. **Panorama** (`86.14%`)
![Panorama (86.14%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/panorama.webp)

309. **Google 2D Tiles** (`89.83%`)
![Google 2D Tiles (89.83%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/google-2d-tiles.webp)

---

## 开源协议

本项目采用双协议授权：[MIT](LICENSE-MIT) 或 [Apache-2.0](LICENSE-APACHE)。
