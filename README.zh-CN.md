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

## 🖼️ Examples

以下为 20 个典型案例的三联视觉对比图（`CesiumJS 1.146 | Rust WebGPU | 差异热力图`），按像素差异率从低到高排序。

👉 **查看全部 309 个完整示例**：[EXAMPLES.md](EXAMPLES.md) | [视觉差异对比看板](https://jinjun1994.github.io/cesium-rust/bindings/web/sandcastle-compare.html)

1. **Terrain** (`0.00%`)
![Terrain (0.00%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/terrain.webp)

2. **Cesium World Terrain** (`0.03%`)
![Cesium World Terrain (0.03%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/cesium-world-terrain.webp)

3. **Washington DC 2017** (`0.06%`)
![Washington DC 2017 (0.06%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/washington-dc-2017.webp)

4. **3D Tiles NGA GPM Visualization** (`0.10%`)
![3D Tiles NGA GPM Visualization (0.10%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/3d-tiles-nga-gpm-visualization.webp)

5. **Voxels in 3D Tiles** (`0.11%`)
![Voxels in 3D Tiles (0.11%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/voxels-in-3d-tiles.webp)

6. **Natural Earth II** (`0.16%`)
![Natural Earth II (0.16%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/natural-earth-ii.webp)

7. **CZML Colors** (`0.22%`)
![CZML Colors (0.22%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/czml-colors.webp)

8. **3D Tiles Styling** (`0.30%`)
![3D Tiles Styling (0.30%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/3d-tiles-batch-table-hierarchy.webp)

9. **Classification** (`0.36%`)
![Classification (0.36%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/classification.webp)

10. **3D Tiles Interior** (`0.43%`)
![3D Tiles Interior (0.43%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/3d-tiles-interior.webp)

11. **BIM Design Model with 3D Tiles** (`0.93%`)
![BIM Design Model with 3D Tiles (0.93%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/3d-tiles-bim.webp)

12. **3D Tiles Edge Visibility** (`0.97%`)
![3D Tiles Edge Visibility (0.97%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/3d-tiles-edge-visibility.webp)

13. **iTwin Gaussian Splats** (`1.04%`)
![iTwin Gaussian Splats (1.04%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/itwin-gaussian-splats.webp)

14. **Google Photorealistic 3D Tiles** (`1.08%`)
![Google Photorealistic 3D Tiles (1.08%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/google-photorealistic-3d-tiles.webp)

15. **Volumetric Cloud** (`1.10%`)
![Volumetric Cloud (1.10%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/volumecloud.webp)

16. **GeoJSON and TopoJSON** (`1.15%`)
![GeoJSON and TopoJSON (1.15%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/geojson-and-topojson.webp)

17. **3D Tiles Clipping Planes** (`1.22%`)
![3D Tiles Clipping Planes (1.22%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/3d-tiles-clipping-planes.webp)

18. **Atmosphere** (`1.58%`)
![Atmosphere (1.58%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/atmosphere.webp)

19. **glTF Models** (`1.62%`)
![glTF Models (1.62%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/3d-models.webp)

20. **I3S Consumption Cesium Demo** (`3.06%`)
![I3S Consumption Cesium Demo (3.06%)](https://jinjun1994.github.io/cesium-rust/bindings/web/diff-images/i3s-3d-object-layer.webp)

---

## 开源协议

本项目采用双协议授权：[MIT](LICENSE-MIT) 或 [Apache-2.0](LICENSE-APACHE)。
