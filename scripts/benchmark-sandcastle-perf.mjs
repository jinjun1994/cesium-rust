#!/usr/bin/env node
/**
 * Benchmark all 309 Sandcastle cases comparing Official CesiumJS (WebGL) vs Rust (WebGPU):
 *   - Total VRAM (MB), Texture VRAM (MB), Vertex VRAM (MB)
 *   - JS/WASM Memory (MB)
 *   - CPU frame/task time (ms)
 *   - Steady-state FPS
 *   - Scene load time (ms)
 *
 * Prerequisites:
 *   1. Local CesiumJS server running on CESIUM_JS_URL (default http://localhost:8080)
 *   2. Local cesium-rust static server or auto-started via scripts/start-test-ui.py
 *
 * Options:
 *   --ids=a,b,c     Comma-separated case IDs (default: all 309)
 *   --offset=N      Start index (default: 0)
 *   --limit=N       Max cases (default: all)
 *   --rust-url=URL  Rust harness base URL (default: http://127.0.0.1:8000)
 */
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { chromium } from 'playwright';

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const ROOT = path.resolve(__dirname, '..');
const CATALOG_PATH = path.join(ROOT, 'tests/sandcastle/catalog.json');
const OUT_PATH = path.join(ROOT, 'docs/sandcastle-perf-compare.json');
const CESIUM_JS_URL = process.env.CESIUM_JS_URL || 'http://localhost:8080';
const DEFAULT_RUST_URL = process.env.RUST_URL || 'http://127.0.0.1:8000';

function parseArgs(argv) {
  const opts = { ids: null, offset: 0, limit: Infinity, rustUrl: DEFAULT_RUST_URL, out: OUT_PATH, rustOnly: false };
  for (const arg of argv) {
    if (arg.startsWith('--ids=')) opts.ids = arg.slice(6).split(',').map((s) => s.trim()).filter(Boolean);
    else if (arg.startsWith('--offset=')) opts.offset = Number(arg.slice(9)) || 0;
    else if (arg.startsWith('--limit=')) opts.limit = Number(arg.slice(8)) || Infinity;
    else if (arg.startsWith('--rust-url=')) opts.rustUrl = arg.slice(11);
    else if (arg.startsWith('--out=')) opts.out = path.resolve(ROOT, arg.slice(6));
    else if (arg === '--rust-only') opts.rustOnly = true;
  }
  return opts;
}

const WEBGL_VRAM_HOOK = () => {
  if (window.__vramHooked) return;
  window.__vramHooked = true;
  const buffers = new Map();
  const textures = new Map();
  let lastGlUpload = Date.now();
  window.__getLocalWebglVram = () => {
    let vertex = 0;
    let texture = 0;
    for (const v of buffers.values()) vertex += v;
    for (const v of textures.values()) texture += v;
    return { vertexBytes: vertex, textureBytes: texture, totalBytes: vertex + texture, lastGlUpload };
  };
  window.__getWebglVram = () => {
    let vertex = 0;
    let texture = 0;
    const visit = (win) => {
      try {
        if (win.__getLocalWebglVram) {
          const v = win.__getLocalWebglVram();
          vertex += v.vertexBytes;
          texture += v.textureBytes;
        }
        for (let i = 0; i < win.frames.length; i++) visit(win.frames[i]);
      } catch {}
    };
    visit(window);
    return { vertexBytes: vertex, textureBytes: texture, totalBytes: vertex + texture };
  };

  function bppFor(format, type) {
    const channels = format === 6406 || format === 6409 || format === 6403 ? 1 : format === 6410 || format === 33319 ? 2 : format === 6407 ? 3 : 4;
    const bytesPerComp = type === 5126 ? 4 : type === 5131 ? 2 : 1;
    return channels * bytesPerComp;
  }

  for (const Ctor of [window.WebGLRenderingContext, window.WebGL2RenderingContext].filter(Boolean)) {
    const proto = Ctor.prototype;
    const origBufData = proto.bufferData;
    proto.bufferData = function (target, sizeOrData, usage, ...rest) {
      lastGlUpload = Date.now();
      const bound = this.getParameter(target === this.ELEMENT_ARRAY_BUFFER ? this.ELEMENT_ARRAY_BUFFER_BINDING : this.ARRAY_BUFFER_BINDING);
      const bytes = typeof sizeOrData === 'number' ? sizeOrData : (sizeOrData?.byteLength || 0);
      if (bound) buffers.set(bound, bytes);
      return origBufData.call(this, target, sizeOrData, usage, ...rest);
    };
    const origDelBuf = proto.deleteBuffer;
    proto.deleteBuffer = function (buf) {
      if (buf) buffers.delete(buf);
      return origDelBuf.call(this, buf);
    };
    const origTexImage2D = proto.texImage2D;
    proto.texImage2D = function (...args) {
      lastGlUpload = Date.now();
      const bound = this.getParameter(this.TEXTURE_BINDING_2D);
      let bytes = 0;
      if (args.length >= 9) {
        const [, level, , w, h, , format, type] = args;
        if (level === 0) bytes = w * h * bppFor(format, type);
      } else if (args.length === 6) {
        const [, level, , format, type, src] = args;
        if (level === 0 && src) bytes = (src.videoWidth || src.width || 0) * (src.videoHeight || src.height || 0) * bppFor(format, type);
      }
      if (bound && bytes > 0) textures.set(bound, bytes);
      return origTexImage2D.apply(this, args);
    };
  if (proto.texStorage2D) {
      const origTexStorage2D = proto.texStorage2D;
      proto.texStorage2D = function (target, levels, internalformat, w, h) {
        const bound = this.getParameter(this.TEXTURE_BINDING_2D);
        if (bound) textures.set(bound, Math.round(w * h * 4 * (levels > 1 ? 1.333 : 1)));
        return origTexStorage2D.call(this, target, levels, internalformat, w, h);
      };
    }
    if (proto.compressedTexImage2D) {
      const origCompTex = proto.compressedTexImage2D;
      proto.compressedTexImage2D = function (target, level, internalformat, width, height, border, data, ...rest) {
        const bound = this.getParameter(this.TEXTURE_BINDING_2D);
        const bytes = data?.byteLength || (typeof data === 'number' ? data : 0);
        if (bound && bytes > 0) {
          textures.set(bound, level === 0 ? bytes : (textures.get(bound) || 0) + bytes);
        }
        return origCompTex.call(this, target, level, internalformat, width, height, border, data, ...rest);
      };
    }
    const origDelTex = proto.deleteTexture;
    proto.deleteTexture = function (tex) {
      if (tex) textures.delete(tex);
      return origDelTex.call(this, tex);
    };
  }
  let activeNet = 0;
  const origFetch = window.fetch;
  if (origFetch) {
    window.fetch = function (...args) {
      activeNet++;
      return origFetch.apply(this, args).finally(() => { activeNet = Math.max(0, activeNet - 1); });
    };
  }
  const origSend = XMLHttpRequest.prototype.send;
  XMLHttpRequest.prototype.send = function (...args) {
    activeNet++;
    this.addEventListener('loadend', () => { activeNet = Math.max(0, activeNet - 1); }, { once: true });
    return origSend.apply(this, args);
  };
  window.__getActiveNet = () => activeNet;
};

async function measureSteadyFps(page, durationMs = 1000) {
  return page.evaluate((ms) => new Promise((resolve) => {
    const start = performance.now();
    let frames = 0;
    let totalFrameMs = 0;
    let last = start;
    function step(now) {
      frames++;
      totalFrameMs += now - last;
      last = now;
      if (now - start >= ms) {
        const elapsed = now - start;
        resolve({ fps: (frames * 1000) / elapsed, avgFrameMs: totalFrameMs / frames });
      } else {
        requestAnimationFrame(step);
      }
    }
    requestAnimationFrame(step);
  }), durationMs);
}

async function getMemoryAndCpu(page, cdp) {
  const heapMB = await page.evaluate(() => (performance.memory ? performance.memory.usedJSHeapSize / (1024 * 1024) : null));
  let taskDuration = null;
  try {
    const { metrics } = await cdp.send('Performance.getMetrics');
    const t = metrics.find((m) => m.name === 'TaskDuration');
    if (t) taskDuration = t.value * 1000;
  } catch {}
  return { heapMB, taskDuration };
}

const opts = parseArgs(process.argv.slice(2));
const catalog = JSON.parse(fs.readFileSync(CATALOG_PATH, 'utf8'));
let cases = catalog.cases;
if (opts.ids) {
  const wanted = new Set(opts.ids);
  cases = cases.filter((c) => wanted.has(c.id));
} else {
  cases = cases.slice(opts.offset, opts.offset + opts.limit);
}

const prevById = new Map();
if (fs.existsSync(opts.out)) {
  try {
    const prev = JSON.parse(fs.readFileSync(opts.out, 'utf8'));
    for (const c of prev.cases || []) prevById.set(c.id, c);
  } catch {}
}

const executablePath = process.env.CHROMIUM_PATH || (fs.existsSync('/Applications/Google Chrome.app/Contents/MacOS/Google Chrome') ? '/Applications/Google Chrome.app/Contents/MacOS/Google Chrome' : undefined);
const browser = await chromium.launch({
  executablePath,
  headless: true,
  args: ['--enable-unsafe-webgpu', '--use-gl=angle', '--use-angle=metal', '--enable-precise-memory-info'],
});

const toMB = (bytes) => (typeof bytes === 'number' ? Number((bytes / (1024 * 1024)).toFixed(3)) : null);

try {
  const webglCtx = await browser.newContext({ viewport: { width: 960, height: 540 }, deviceScaleFactor: 1 });
  await webglCtx.addInitScript(WEBGL_VRAM_HOOK);
  const webglPage = await webglCtx.newPage();
  const webglCdp = await webglCtx.newCDPSession(webglPage);
  await webglCdp.send('Performance.enable');

  const rustCtx = await browser.newContext({ viewport: { width: 960, height: 540 }, deviceScaleFactor: 1 });
  const rustPage = await rustCtx.newPage();
  const rustCdp = await rustCtx.newCDPSession(rustPage);
  await rustCdp.send('Performance.enable');
  await rustPage.goto(`${opts.rustUrl}/tests/e2e/sandcastle-harness.html?hideUi=1`, { waitUntil: 'domcontentloaded' });
  await rustPage.waitForFunction(() => Boolean(window.viewer && window.runSandcastleCase), { timeout: 30000 });

  for (let i = 0; i < cases.length; i++) {
    const c = cases[i];
    console.log(`[${i + 1}/${cases.length}] Benchmarking ${c.id}...`);

    // 1. Official WebGL
    let webglMetrics = prevById.get(c.id)?.webgl ?? null;
    if (!opts.rustOnly) {
    webglMetrics = null;
    try {
      const t0 = Date.now();
      await webglPage.goto(`${CESIUM_JS_URL}/Apps/Sandcastle2/standalone.html?id=${encodeURIComponent(c.id)}`, { waitUntil: 'domcontentloaded', timeout: 30000 });
      const deadline = Date.now() + 25000;
      let hasCanvas = false;
      while (Date.now() < deadline) {
        for (const f of webglPage.frames()) {
          if (await f.evaluate(() => Boolean(document.querySelector('canvas'))).catch(() => false)) {
            hasCanvas = true;
            break;
          }
        }
        if (hasCanvas) break;
        await webglPage.waitForTimeout(150);
      }
      // Wait for WebGL scene requests & GPU uploads to settle
      await webglPage.waitForTimeout(2000);
      let quietSince = 0;
      while (Date.now() < deadline) {
        let activeTotal = 0;
        let maxUpload = 0;
        for (const f of webglPage.frames()) {
          activeTotal += await f.evaluate(() => window.__getActiveNet?.() || 0).catch(() => 0);
          const fv = await f.evaluate(() => window.__getLocalWebglVram?.()).catch(() => null);
          if (fv && fv.lastGlUpload > maxUpload) maxUpload = fv.lastGlUpload;
        }
        const glIdle = maxUpload === 0 || (Date.now() - maxUpload >= 1500);
        if (activeTotal === 0 && glIdle) {
          if (!quietSince) quietSince = Date.now();
          if (Date.now() - quietSince >= 800) break;
        } else {
          quietSince = 0;
        }
        await webglPage.waitForTimeout(200);
      }
      const loadTimeMs = Date.now() - t0;
      const before = await getMemoryAndCpu(webglPage, webglCdp);
      const fpsStats = await measureSteadyFps(webglPage, 1000);
      const after = await getMemoryAndCpu(webglPage, webglCdp);
      const vram = { vertexBytes: 0, textureBytes: 0, totalBytes: 0 };
      for (const f of webglPage.frames()) {
        const fv = await f.evaluate(() => window.__getLocalWebglVram?.()).catch(() => null);
        if (fv) {
          vram.vertexBytes += fv.vertexBytes;
          vram.textureBytes += fv.textureBytes;
          vram.totalBytes += fv.totalBytes;
        }
      }
      const frames = Math.max(1, fpsStats.fps);
      const cpuMs = (before.taskDuration !== null && after.taskDuration !== null)
        ? Math.max(0, (after.taskDuration - before.taskDuration) / frames)
        : fpsStats.avgFrameMs;
      webglMetrics = {
        totalVramMB: toMB(vram.totalBytes),
        textureVramMB: toMB(vram.textureBytes),
        vertexVramMB: toMB(vram.vertexBytes),
        memoryMB: after.heapMB ? Number(after.heapMB.toFixed(2)) : null,
        cpuMs: Number(cpuMs.toFixed(2)),
        fps: Number(fpsStats.fps.toFixed(1)),
        loadTimeMs,
      };
    } catch (err) {
      console.warn(`  WebGL failed for ${c.id}: ${err.message}`);
    }
    }

    // 2. Rust WebGPU
    let rustMetrics = null;
    try {
      const t0 = Date.now();
      await rustPage.evaluate((id) => window.runSandcastleCase(id), c.id);
      const loadTimeMs = Date.now() - t0;
      const fpsStats = await measureSteadyFps(rustPage, 1000);
      const fsData = await rustPage.evaluate(() => window.viewer?.frameStats || null);
      const after = await getMemoryAndCpu(rustPage, rustCdp);
      rustMetrics = {
        totalVramMB: fsData ? toMB(fsData.totalVramBytes) : null,
        textureVramMB: fsData ? toMB(fsData.textureVramBytes) : null,
        vertexVramMB: fsData ? toMB(fsData.vertexVramBytes) : null,
        memoryMB: after.heapMB ? Number(after.heapMB.toFixed(2)) : null,
        cpuMs: fsData && typeof fsData.cpuFrameMs === 'number' ? Number(fsData.cpuFrameMs.toFixed(2)) : Number(fpsStats.avgFrameMs.toFixed(2)),
        fps: Number(fpsStats.fps.toFixed(1)),
        loadTimeMs,
      };
    } catch (err) {
      console.warn(`  Rust failed for ${c.id}: ${err.message}`);
    }

    prevById.set(c.id, { id: c.id, webgl: webglMetrics, rust: rustMetrics });
  }

  const ordered = catalog.cases.map((c) => prevById.get(c.id)).filter(Boolean);
  fs.mkdirSync(path.dirname(opts.out), { recursive: true });
  fs.writeFileSync(opts.out, JSON.stringify({ generatedAt: new Date().toISOString(), cases: ordered }, null, 2) + '\n');
  console.log(`Saved ${ordered.length} benchmark records to ${opts.out}`);
} finally {
  await browser.close();
}
