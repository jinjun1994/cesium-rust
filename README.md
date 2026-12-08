# Cesium Rust (`cesium-rs`)

**Language / 语言**: **English** | [中文](README.zh-CN.md)

A cross-platform 3D globe and geospatial rendering engine built with **Rust + WebGPU (`wgpu 30.0.1` / WGSL) + WebAssembly (`wasm-bindgen`)**, targeting parity with **CesiumJS (baseline `1.146`)** across both browser WebGPU and native desktop backends (Metal / Vulkan / DirectX 12).

---

## Live Demos (GitHub Pages)

- **Sandcastle 309-Case Test Bench**: [https://jinjun1994.github.io/cesium-rust/bindings/web/sandcastle.html](https://jinjun1994.github.io/cesium-rust/bindings/web/sandcastle.html) (supports `?id=<case-id>` to jump directly to any case)
- **Sandcastle Visual Diff Dashboard**: [https://jinjun1994.github.io/cesium-rust/bindings/web/sandcastle-compare.html](https://jinjun1994.github.io/cesium-rust/bindings/web/sandcastle-compare.html) (pixel diff distribution, category filtering, and side-by-side triple comparison against CesiumJS 1.146)
- **3D Tiles / Global Terrain Workbench**: [https://jinjun1994.github.io/cesium-rust/bindings/web/index.html](https://jinjun1994.github.io/cesium-rust/bindings/web/index.html)

---

## 1. Project Overview

**Cesium-Rust** re-architects CesiumJS from a JavaScript + WebGL stack into a modern **Rust + WebGPU (`wgpu`)** graphics core, driving both platforms from a single shared codebase:

- **Native Desktop**: Runs directly on **Vulkan / Metal / DirectX 12** via `winit` + `wgpu`, shipping with the `desktop-viewer` binary.
- **Browser WebGPU**: Compiles to WebAssembly (`bindings/web/pkg`) via `wasm-bindgen` paired with a JavaScript SDK (`bindings/web/sdk.js`), sharing the exact same rendering pipeline, scene state, and picking logic with native desktop.

To date, the project comprises **890+ commits** and **357,700+ lines of Rust code** (including 346 source modules in `cesium-renderer` and 266 in `cesium-math`), achieving **100% pass rate (309 / 309 cases ≤ 10% pixel diff, 2.77% average diff)** in real Chromium WebGPU pixel-level visual comparison against official CesiumJS Sandcastle scenes.

---

## 2. Repository Structure & Crate Architecture

The project is organized as a modular Cargo Workspace (`Cargo.toml`):

| Crate / Path | Core Responsibilities |
| :--- | :--- |
| [`crates/cesium-math`](crates/cesium-math) | Geospatial math: WGS84 ellipsoid, ECEF/ENU transforms, quaternions & matrices, frustum/bounding-sphere culling, splines (Linear/Stepped/Hermite), S2 cells, Web Mercator / Geographic projections, `Tipsify` vertex-cache optimization, and `earcutr` triangulation. |
| [`crates/cesium-formats`](crates/cesium-formats) | Spatial & 3D format decoders: `glTF 2.0 / GLB`, `.b3dm` / `.i3dm` / `.pnts` (with Draco), `.vctr` vector tiles, `.geom` geometry tiles, CZML, GeoJSON/TopoJSON, KML/GPX, `KHR_mesh_primitive_restart`, Meshopt decompression, and `KHR_gaussian_splatting` (SPZ v2). |
| [`crates/cesium-tiles`](crates/cesium-tiles) | 3D Tiles 1.0 / 1.1 traversal: bounding volume parsing, SSE (Screen Space Error) traversal, external tileset references with cycle detection, and 3D Tiles 1.1 implicit tiling (`.subtree` recursive BFS expansion). |
| [`crates/cesium-streaming`](crates/cesium-streaming) | Streaming residency & priority scheduling: GPU/CPU memory budgets, SSE-prioritized terrain and imagery queues, bounded concurrent fetches, and epoch-based stale request cancellation. |
| [`crates/cesium-renderer`](crates/cesium-renderer) | **Core WebGPU Renderer (346 modules)**: `wgpu` device & context management, `PipelineCache`, `PagedObjectUniforms`, WGSL shaders, runtime GLSL-to-WGSL transpiler, `R32Uint` GPU picking, classification volume pass, shadows, post-processing, and `egui-wgpu` overlay. |
| [`crates/cesium-viewer`](crates/cesium-viewer) | Engine SDK & applications (Native + WASM): camera controls (Orbit / `flyTo` / `setView` / `lookAt`), globe & terrain, progressive imagery, Entity/CZML/Primitive, GeoJSON/TopoJSON, I3S 1.6, voxels/clouds/particles, and desktop viewer entrypoints. |
| [`tools/asset-inspector`](tools/asset-inspector) | Offline 3D Tiles and asset manifest inspection CLI tool. |
| [`bindings/web`](bindings/web) | WebAssembly bindings, `sdk.js`, and Sandcastle / terrain / visual-diff web frontends. |
| [`tests/sandcastle`](tests/sandcastle) | All 309 Cesium 1.146 Sandcastle metadata, reference sources, and ported recipes ([full-recipes.json](tests/sandcastle/full-recipes.json)). |
| [`tests/e2e`](tests/e2e) | Playwright WebGPU visual regression and reference CesiumJS comparison suite. |

---

## 3. Core Technical Implementation

### 1. Core Rendering Layer & WebGPU Architecture
- **WebGPU Context & Pipeline Cache (`pipelines.rs`)**: Built on `wgpu = "30.0.1"` (`context.rs`, `device.rs`) with swapchain resize handling, device-loss recovery, and multi-stage frame telemetry. `PipelineKey` (`pick`, `blend`, `line`, `point`, `variant`, `overlay`, `no_depth_write`) pre-compiles and caches immutable `wgpu::RenderPipeline` objects, eliminating WebGL-style dynamic state-switching overhead.
- **Paged Dynamic UBOs (`uniforms.rs`)**: Implements 16-byte-aligned `GlobalUniform` (912 B), `ObjectUniform` (144 B), and `MaterialUniform` (128 B). `PagedObjectUniforms` dynamically allocates pages of 2,048 slots aligned to `min_uniform_buffer_offset_alignment` with zero-allocation CPU `staging` packing, removing hard object-count caps.
- **RTC Eye-Relative Precision Correction**: Computes `f64` ECEF transforms (`glam::DMat4` / `DVec3`) on CPU and uploads `model_view_relative` `f32` matrices relative to the camera eye, eliminating large-world floating-point jitter at meter-level zoom.
- **Native WGSL Shaders & Runtime GLSL-to-WGSL Transpiler**: Core pipelines are authored in 812 lines of native WGSL (`mesh.wgsl` 550 lines, `sky.wgsl` 89 lines, `post_process.wgsl` 173 lines). A lightweight runtime GLSL-to-WGSL transpiler (`custom_shader.rs`) dynamically compiles user `CustomShader` and `Material` snippets.
- **GPU Picking & Spatial Clipping**: `R32Uint` offscreen picking supports opaque, alpha-mask, and alpha-blended primitives (`picking.rs`); `CESIUM_3D_TILE` GPU classification volume pass uses `B - F` depth-difference (`classification_pipeline_stage.rs`); supports 32 `ClippingPlanes`, `ClippingPolygons`, and `SplitDirection` viewport clipping.

### 2. Feature Modules & Data Pipelines
- **Globe, Terrain & Progressive Imagery**: Bundled NASA Blue Marble and Natural Earth II (levels 0–2), with support for Cesium Ion / Bing Maps, XYZ/TMS, WMTS (with picking), multi-layer alpha blending, Web Mercator & Geographic projections, horizon/frustum culling, SSE refinement, and skirt stitching. Terrain supports Terrarium, Cesium World Terrain (Quantized-Mesh), procedural terrain, vertical exaggeration, camera collision avoidance, and `CLAMP_TO_GROUND` draping.
- **3D Tiles 1.0/1.1, I3S & glTF PBR**: Supports `.b3dm`, `.pnts` (with EDL), `.vctr`, `.geom`, external tileset nesting, 3D Tiles 1.1 implicit tiling (`.subtree`), I3S 1.6 `nodes/root` & `BuildingSceneLayer` (`loadI3S`), and `Cesium3DTileStyle` expressions. Full glTF PBR support across 5 core textures, dual UV sets, mipmap chains, `KHR_materials_clearcoat`, IBL, and `KHR_gaussian_splatting` (SPZ v2).
- **Entity / CZML / Primitive / GeoJSON**: Box, Plane, Cylinder/Cone, Sphere, Ellipsoid, Wall, Rectangle, Circle/Ellipse, holed Polygons, geodesic/rhumb Polylines (pixel width, dash/glow/arrow materials), Corridors, Billboards, CJK/Latin Labels, CZML dynamic timelines, and GeoJSON/TopoJSON with antimeridian unwrapping.
- **Atmosphere, Lighting & UI Overlay**: Real-time 3×3 PCF shadow mapping, 90 km Rayleigh limb scattering, Bloom / Fog / FXAA / HDR / EDL post-processing, spherical Voxels, FBM volumetric clouds (`CloudCollection`), ParticleSystems, 2.5D ColumbusView, Cardboard stereo split-screen, and `egui-wgpu` (0.37.0) Stratakit-styled interactive overlays.

---

## 4. End-to-End Visual Comparison (309 / 309 Sandcastle Cases)

An automated Playwright + real Chromium WebGPU pixel-comparison pipeline (`tests/e2e/sandcastle-compare.spec.cjs`) compares every scene against official CesiumJS `1.146` at `960×540` (fixed clock `2023-12-25T14:00:00Z`, channel threshold `0.25`). See [Visual Compare Summary](docs/sandcastle-visual-compare-summary.md) and [Per-Case Report](docs/sandcastle-visual-compare.md):

| Verification Metric | Initial Baseline (2026-11-13) | Stage D.117 Milestone | Improvement |
| :--- | :---: | :---: | :---: |
| **Cases with Pixel Diff ≤ 10%** | 62 / 309 (20.06%) | **309 / 309 (100.00%)** | **+247 cases (100% pass)** |
| **Library-Wide Mean Pixel Diff** | 45.34% | **2.77%** | **-42.57%** |
| **High-Diff Cases (> 50%)** | 44 / 309 | **0 / 309** | **Eliminated** |
| **Render Stability (Non-empty, No Crash)** | 309 / 309 | **309 / 309** | **100% stable** |

Explore all cases and diff visualizations online:
- Sandcastle Test Bench: [https://jinjun1994.github.io/cesium-rust/bindings/web/sandcastle.html](https://jinjun1994.github.io/cesium-rust/bindings/web/sandcastle.html)
- Visual Diff Dashboard: [https://jinjun1994.github.io/cesium-rust/bindings/web/sandcastle-compare.html](https://jinjun1994.github.io/cesium-rust/bindings/web/sandcastle-compare.html)

---

## 5. Architecture & Performance Optimization Roadmap

### A. 6 Core Improvements to the Current Main Render Loop (`cesium-renderer/src/lib.rs`)

1. **GPU-Driven Rendering (GPU Culling & Indirect Draw)**
   - **Current**: `draws` are sorted on CPU via `ordered.sort_by(...)` and submitted individually via `pass.draw_indexed(0..m.count, 0, 0..1)` without `@compute` culling or `draw_indexed_indirect`.
   - **Next Step**: Move frustum, backface/Hi-Z occlusion culling, and LOD selection into WGSL `@compute` shaders writing directly to an `IndirectBuffer` for `draw_indexed_indirect` / `multi_draw_indexed_indirect`.
2. **Hardware Instancing & Redundant State-Binding Deduplication**
   - **Current**: Most primitives draw with `instanceCount = 1` and issue `set_pipeline` / `set_bind_group(1/2)` per draw without skipping identical consecutive states.
   - **Next Step**: Track last-bound pipeline/bind-groups, include `PipelineKey` and material `BindGroup` in opaque sort keys (after front-to-back Early-Z buckets), and batch repeated geometries into hardware instancing (`0..instance_count`).
3. **Bindless / Texture Arrays for Material Binding**
   - **Current**: Each material binds its own `BindGroup` (`set_bind_group(2, &m.material, &[])`), causing frequent descriptor switches in heterogeneous 3D Tiles scenes.
   - **Next Step**: Enable `wgpu::Features::TEXTURE_BINDING_ARRAY` (Bindless) or pack textures into `Texture2DArray` / atlases indexed by a material `StorageBuffer`.
4. **Explicit Render Graph Refactoring**
   - **Current**: `cesium-renderer/src/lib.rs` (4,600+ lines) hardcodes Shadow, Classification, Main, Picking, Post-Process, and `egui` passes imperatively.
   - **Next Step**: Introduce a lightweight Render Graph declaring pass read/write dependencies to enable transient render-target aliasing and automatic culling of unused passes.
5. **Zero-Allocation Frame Hot Path & Multi-Threading**
   - **Current**: `render_with_ui` allocates temporary `Vec`s (`draws.to_vec()`, `overlays.collect()`, `raw_planes`) every frame; Web decoding (glTF/Draco/SPZ) and triangulation run on the main thread.
   - **Next Step**: Reuse persistent frame scratch buffers; use `rayon` on native for scene traversal and uniform packing, and Web Workers on WASM for asset decoding and mesh tessellation.
6. **GPU Timestamp Queries & Dynamic Quality Scaling**
   - **Current**: `StageTimer` only measures CPU-side preparation and encoding time.
   - **Next Step**: Integrate `wgpu::Features::TIMESTAMP_QUERY` to measure per-pass GPU execution time and drive adaptive SSE and dynamic resolution scaling.

### B. Cross-Engine Architecture Upgrades (Inspired by Three.js, Babylon.js & Cesium.js)

1. **`RenderBundle` Snapshot Recording** *(from Babylon.js Snapshot Rendering)*: Pre-record opaque static/camera-only frames into immutable `wgpu::RenderBundle` objects and replay via `pass.execute_bundles(...)`, cutting CPU command-recording overhead from milliseconds to microseconds.
2. **WBOIT & Hardware Alpha-to-Coverage** *(from Cesium.js `OIT.js` & Three.js/Babylon.js A2C)*: Add a constant-2-pass `Rgba16Float` + `R16Float` Weighted Blended OIT MRT pipeline to eliminate CPU transparency sorting artifacts, and add `alpha_to_coverage` to `PipelineKey` for Early-Z-friendly anti-aliased foliage.
3. **4-Cascade CSM & Reverse-Z Depth** *(from Babylon.js / Cesium.js)*: Upgrade single `shadow_matrix` to 4-cascade CSM (`Texture2DArray` + cascade blending) and adopt `Depth32Float` Reverse-Z (`Near=1.0, Far=0.0, GreaterEqual`) to suppress planetary-scale Z-fighting.
4. **Modern PBR Extensions** *(from Three.js / Babylon.js OpenPBR)*: Add Fdez-Aguera multiple-scattering energy compensation in `mesh.wgsl`, OpenPBR F82 conductor edge tint, and EON (2025) energy-preserving rough diffuse while keeping `fresnelSchlick2` polynomial expansion (`x² * x² * x`).
5. **`PbrNeutral` Tone Mapping & Half-Res SSAO2** *(from Cesium.js / Babylon.js)*: Add `PbrNeutral` / `ACESFilmic` / `AgX` tone-mapping options in `post_process.wgsl` (preserving photogrammetry true colors) and a half-resolution bilateral-filtered SSAO2 pass.
6. **Octahedral Normal Compression & Transform Dirty-Flag Caching** *(from Babylon.js `_isSynchronized` & Cesium.js `GeometryPipeline`)*: Compress `cesium_formats::Vertex` normals to octahedral encoding (saving 83% normal bandwidth), activate `Tipsify` vertex-cache reordering across all loaders, and add `dirty` / `frozen` transform flags on entities.

### C. WebGPU-Native Deep Optimizations

1. **Compute Shader (`@compute`) Offloading**:
   - GPU frustum + Hi-Z occlusion culling outputting to `DrawIndexedIndirectArgs`;
   - `wgpu::StorageTexture` GPU imagery reprojection (Web Mercator ↔ Geographic) and single-dispatch Linear-light Mipmap generation;
   - Workgroup-shared GPU Radix Sort for `KHR_gaussian_splatting` (SPZ v2) and particle physics updates.
2. **`StorageBuffer` (`var<storage, read>`) Beyond the 64 KB UBO Limit**: Store instance transforms, material tables, 3D Tiles Batch Table attributes, and clipping polygons in SSBOs indexed directly by `@builtin(instance_index)` or `feature_id`.
3. **Frequency-Tiered BindGroups & Bindless Textures**: Partition `@group(0)` Frame, `@group(1)` Pass, `@group(2)` Material/Bindless (`TEXTURE_BINDING_ARRAY`), and `@group(3)` Object/Instance.
4. **Zero-Copy Texture Uploads & Async Pipeline Streaming**: On `wasm32`, use `queue.copy_external_image_to_texture` for zero-copy `ImageBitmap`/video ingestion; batch streaming uploads via `wgpu::util::StagingBelt` / ring buffers; use async pipeline compilation for transpiled `CustomShader`s.
5. **`RenderBundle` Replay & Native Multi-Threaded `CommandEncoder`**: Parallelize Shadow, Classification, and Main pass command recording across CPU cores via `rayon` on native backends before a single `queue.submit`.
6. **Subgroups & Timestamp Query Closed-Loop**: Use `wgpu::Features::SUBGROUP` (`subgroupAdd` / `subgroupShuffle`) to accelerate Hi-Z downsampling, EDL neighborhood reductions, and culling prefix sums, paired with `TIMESTAMP_QUERY` for closed-loop adaptive SSE.

---

## 6. Quick Start

### 1. Launch the Local Web Workbench

If you need to rebuild WASM (requires Rust `1.99` and `wasm32-unknown-unknown`):

```bash
python3 scripts/build-web.py
```

Start the local static server:

```bash
python3 scripts/start-test-ui.py
# or
npm start
```

Then open (corresponding to live GitHub Pages at `https://jinjun1994.github.io/cesium-rust/bindings/web/...`):
- `http://127.0.0.1:8000/bindings/web/sandcastle.html` (Sandcastle Test Bench)
- `http://127.0.0.1:8000/bindings/web/sandcastle-compare.html` (Visual Diff Dashboard)
- `http://127.0.0.1:8000/bindings/web/index.html` (3D Tiles & Terrain Workbench)

### 2. Run Native Viewer & Tests

```bash
# Run native desktop viewer (Metal / Vulkan / DX12)
cargo run --locked -p cesium-viewer --bin desktop-viewer

# Run Rust unit tests & workspace checks
cargo test --workspace

# Install Node test dependencies and run frontend/render regression tests
npm ci
npm test

# Run Sandcastle visual comparison E2E (outputs triple diff images to target/e2e-results/sandcastle-diff/)
npm run test:e2e:sandcastle
```

---

## 🖼️ Examples (All 309 Cases)

All 309 triple comparison images (`CesiumJS 1.146 | Rust WebGPU | Diff Heatmap`), sorted by pixel diff rate from lowest to highest (interactive view in the [Visual Diff Dashboard](https://jinjun1994.github.io/cesium-rust/bindings/web/sandcastle-compare.html)):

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

## License

Dual-licensed under [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE).
