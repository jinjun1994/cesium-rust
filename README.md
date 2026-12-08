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

## 🖼️ Examples

Below are 20 representative triple comparison images (`CesiumJS 1.146 | Rust WebGPU | Diff Heatmap`) sorted by pixel diff rate.

👉 **See all 309 examples**: [EXAMPLES.md](EXAMPLES.md) | [Visual Diff Dashboard](https://jinjun1994.github.io/cesium-rust/bindings/web/sandcastle-compare.html)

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

## License

Dual-licensed under [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE).
