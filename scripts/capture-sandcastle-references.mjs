#!/usr/bin/env node
/**
 * Capture original CesiumJS Sandcastle standalone screenshots (960x540)
 * into tests/e2e/sandcastle-reference/<id>.png for same-scene visual comparison.
 *
 * Requires the local CesiumJS dev server running on CESIUM_JS_URL (default http://localhost:8080).
 *
 * Options:
 *   --ids=a,b,c       Comma-separated case IDs (default: all 309 from tests/sandcastle/catalog.json)
 *   --offset=N        Start index in case list (default: 0)
 *   --limit=N         Max number of cases to capture (default: all)
 *   --skip-existing   Skip cases that already have a PNG in tests/e2e/sandcastle-reference/
 *   --keep-ui         Do not hide Cesium viewer widgets / console bar
 */
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import zlib from 'node:zlib';
import { chromium } from 'playwright';

const __dirname = path.dirname(fileURLToPath(import.meta.url));

const ROOT = path.resolve(__dirname, '..');
const OUT_DIR = path.join(ROOT, 'tests/e2e/sandcastle-reference');
const MANIFEST_PATH = path.join(OUT_DIR, 'manifest.json');
const CATALOG_PATH = path.join(ROOT, 'tests/sandcastle/catalog.json');
const BASE_URL = process.env.CESIUM_JS_URL || 'http://localhost:8080';

function parseArgs(argv) {
  const opts = { ids: null, offset: 0, limit: Infinity, skipExisting: false, recheckDark: false, keepUi: false, concurrency: 4 };
  for (const arg of argv) {
    if (arg.startsWith('--ids=')) opts.ids = arg.slice(6).split(',').map(s => s.trim()).filter(Boolean);
    else if (arg.startsWith('--offset=')) opts.offset = Number(arg.slice(9)) || 0;
    else if (arg.startsWith('--limit=')) opts.limit = Number(arg.slice(8)) || Infinity;
    else if (arg.startsWith('--concurrency=')) opts.concurrency = Math.max(1, Number(arg.slice(14)) || 1);
    else if (arg === '--skip-existing') opts.skipExisting = true;
    else if (arg === '--recheck-dark') opts.recheckDark = true;
    else if (arg === '--keep-ui') opts.keepUi = true;
  }
  return opts;
}

function analyzePng(pngBuf) {
  let pos = 8, width = 0, height = 0, bpp = 4;
  const idat = [];
  while (pos + 8 <= pngBuf.length) {
    const len = pngBuf.readUInt32BE(pos);
    const type = pngBuf.toString('ascii', pos + 4, pos + 8);
    const data = pngBuf.subarray(pos + 8, pos + 8 + len);
    if (type === 'IHDR') {
      width = data.readUInt32BE(0);
      height = data.readUInt32BE(4);
      bpp = data[9] === 2 ? 3 : 4;
    } else if (type === 'IDAT') {
      idat.push(data);
    } else if (type === 'IEND') break;
    pos += 12 + len;
  }
  const raw = zlib.inflateSync(Buffer.concat(idat));
  const stride = width * bpp;
  const prev = new Uint8Array(stride);
  const curr = new Uint8Array(stride);
  let bright = 0, grayLoading = 0, total = 0, off = 0;
  for (let y = 0; y < height; y++) {
    const filter = raw[off++];
    for (let x = 0; x < stride; x++) {
      const val = raw[off++];
      const a = x >= bpp ? curr[x - bpp] : 0;
      const b = prev[x];
      const c = x >= bpp ? prev[x - bpp] : 0;
      let recon = val;
      if (filter === 1) recon = (val + a) & 0xff;
      else if (filter === 2) recon = (val + b) & 0xff;
      else if (filter === 3) recon = (val + ((a + b) >> 1)) & 0xff;
      else if (filter === 4) {
        const p = a + b - c, pa = Math.abs(p - a), pb = Math.abs(p - b), pc = Math.abs(p - c);
        recon = (val + (pa <= pb && pa <= pc ? a : pb <= pc ? b : c)) & 0xff;
      }
      curr[x] = recon;
    }
    if ((y & 3) === 0) {
      for (let x = 0; x < stride; x += bpp * 4) {
        const r = curr[x], g = curr[x + 1], b = curr[x + 2];
        if (r + g + b > 45) bright++;
        if (Math.max(r, g, b) - Math.min(r, g, b) <= 10 && r >= 20 && r <= 75) grayLoading++;
        total++;
      }
    }
    prev.set(curr);
  }
  return {
    bright: total ? bright / total : 0,
    grayLoading: total ? grayLoading / total : 0,
  };
}

function brightRatio(pngBuf) {
  return analyzePng(pngBuf).bright;
}

function needsRecapture(pngBuf) {
  const { bright, grayLoading } = analyzePng(pngBuf);
  return bright < 0.04 || grayLoading > 0.85;
}

async function hideUiChrome(page) {
  await page.evaluate(() => {
    const s = document.createElement('style');
    s.textContent = `
      [class*="ConsoleMirror"], button[aria-label*="Console"],
      .console-mirror, footer { display: none !important; }
      iframe {
        position: fixed !important;
        inset: 0 !important;
        width: 960px !important;
        height: 540px !important;
        border: 0 !important;
        z-index: 99999 !important;
      }
    `;
    document.head?.appendChild(s);
  }).catch(() => {});

  for (const frame of page.frames()) {
    const u = frame.url();
    if (!u || u === 'about:blank') continue;
    await frame.evaluate(() => {
      const s = document.createElement('style');
      s.textContent = `
        .cesium-viewer-toolbar,
        .cesium-viewer-animationContainer,
        .cesium-viewer-timelineContainer,
        .cesium-viewer-bottom,
        .cesium-viewer-fullscreenContainer,
        .cesium-navigationHelpButton-wrapper,
        #loadingOverlay { display: none !important; }
      `;
      document.head?.appendChild(s);
    }).catch(() => {});
  }
}

async function main() {
  const opts = parseArgs(process.argv.slice(2));
  fs.mkdirSync(OUT_DIR, { recursive: true });

  const catalog = JSON.parse(fs.readFileSync(CATALOG_PATH, 'utf8'));
  let ids = opts.ids ?? catalog.cases.map(c => c.id);
  ids = ids.slice(opts.offset, Number.isFinite(opts.limit) ? opts.offset + opts.limit : undefined);

  let manifest = { cesiumUrl: BASE_URL, fixedTime: '2023-12-25T14:00:00Z', viewport: { width: 960, height: 540 }, cases: {} };
  if (fs.existsSync(MANIFEST_PATH)) {
    try { manifest = JSON.parse(fs.readFileSync(MANIFEST_PATH, 'utf8')); } catch {}
  }

  const executablePath = process.env.CHROMIUM_PATH || (fs.existsSync('/Applications/Google Chrome.app/Contents/MacOS/Google Chrome') ? '/Applications/Google Chrome.app/Contents/MacOS/Google Chrome' : undefined);
  const browser = await chromium.launch({ executablePath, args: ['--use-angle=gl', '--enable-unsafe-webgpu'] });

  let nextIdx = 0;
  let completed = 0;

  async function worker() {
    while (true) {
      const idx = nextIdx++;
      if (idx >= ids.length) return;
      const id = ids[idx];
      const outPath = path.join(OUT_DIR, `${id}.png`);
      if (opts.skipExisting && fs.existsSync(outPath)) {
        completed++;
        console.log(`[${completed}/${ids.length}] skip ${id}`);
        continue;
      }

      if (opts.recheckDark && fs.existsSync(outPath)) {
        const buf = fs.readFileSync(outPath);
        if (!needsRecapture(buf)) {
          const ratio = brightRatio(buf);
          completed++;
          console.log(`[${completed}/${ids.length}] ok (${(ratio * 100).toFixed(1)}% bright) ${id}`);
          continue;
        }
      }

      const context = await browser.newContext({ viewport: { width: 960, height: 540 }, deviceScaleFactor: 1 });
      if (!opts.keepUi) {
        await context.addInitScript(() => {
          const inject = () => {
            const target = document.head || document.documentElement;
            if (!target || document.getElementById('__capture_hide_ui')) return;
            const s = document.createElement('style');
            s.id = '__capture_hide_ui';
            s.textContent = `
              [class*="ConsoleMirror"], button[aria-label*="Console"],
              .console-mirror, footer,
              .cesium-viewer-toolbar,
              .cesium-viewer-animationContainer,
              .cesium-viewer-timelineContainer,
              .cesium-viewer-bottom,
              .cesium-viewer-fullscreenContainer,
              .cesium-navigationHelpButton-wrapper,
              #toolbar, .toolbar, #loadingOverlay, #slider,
              body > div[style*="position: absolute"],
              .cesium-performanceDisplay-defaultContainer,
              .cesium-viewer-cesium3DTilesInspectorContainer,
              .cesium-viewer-voxelInspectorContainer,
              .cesium-cesium3DTilesInspector,
              .cesium-voxelInspector,
              [class*="Inspector"] { display: none !important; }
              iframe {
                position: fixed !important;
                inset: 0 !important;
                width: 960px !important;
                height: 540px !important;
                border: 0 !important;
                z-index: 99999 !important;
              }
            `;
            target.appendChild(s);
          };
          inject();
          document.addEventListener('DOMContentLoaded', inject, { once: true });
        });
      }
      const page = await context.newPage();
      const consoleErrors = [];
      const pageErrors = [];
      let inFlight = 0;
      page.on('request', () => { inFlight++; });
      page.on('requestfinished', () => { inFlight = Math.max(0, inFlight - 1); });
      page.on('requestfailed', () => { inFlight = Math.max(0, inFlight - 1); });
      page.on('console', m => {
        if (m.type() === 'error') {
          const text = m.text();
          if (!text.includes('about:blank')) consoleErrors.push(text);
        }
      });
      page.on('pageerror', e => pageErrors.push(e.message));

      let status = 'ok';
      try {
        await page.goto(`${BASE_URL}/Apps/Sandcastle2/standalone.html?id=${encodeURIComponent(id)}`, { timeout: 30000 });
        let idleTicks = 0;
        for (let step = 0; step < 60; step++) {
          await page.waitForTimeout(300);
          let loaded = false;
          for (const frame of page.frames()) {
            const u = frame.url();
            if (!u || u === 'about:blank' || frame === page.mainFrame()) continue;
            if (!u.includes('bucket.html') && !u.includes('8081')) continue;
            loaded = await frame.evaluate(() => {
              const text = document.body?.innerText || '';
              const c = document.querySelector('canvas');
              return document.readyState === 'complete' && Boolean(c && c.width > 100) && !text.includes('Loading...');
            }).catch(() => false);
            if (loaded) break;
          }
          if (loaded && inFlight === 0 && step >= 22) {
            idleTicks++;
            if (idleTicks >= 5) break;
          } else {
            idleTicks = 0;
          }
        }
        if (!opts.keepUi) await hideUiChrome(page);
        await page.waitForTimeout(800);
        const takeShot = async () => {
          for (const frame of page.frames()) {
            const u = frame.url();
            if (!u || u === 'about:blank' || frame === page.mainFrame()) continue;
            if (!u.includes('bucket.html') && !u.includes('8081')) continue;
            const canvas = frame.locator('canvas').first();
            if (await canvas.count().catch(() => 0)) {
              const box = await canvas.boundingBox().catch(() => null);
              if (box && box.width >= 900 && box.height >= 500) {
                return await canvas.screenshot();
              }
            }
          }
          return await page.screenshot();
        };
        let buf = await takeShot();
        if (needsRecapture(buf)) {
          for (let extra = 0; extra < 24; extra++) {
            await page.waitForTimeout(300);
            if (!opts.keepUi) await hideUiChrome(page);
            if (inFlight === 0 && extra >= 8) {
              const b2 = await takeShot();
              if (!needsRecapture(b2)) { buf = b2; break; }
            }
          }
          if (needsRecapture(buf)) buf = await takeShot();
        }
        fs.writeFileSync(outPath, buf);
        completed++;
        console.log(`[${completed}/${ids.length}] captured ${id} (bright: ${(brightRatio(buf) * 100).toFixed(1)}%, errors: ${consoleErrors.length + pageErrors.length})`);
      } catch (err) {
        status = 'error';
        consoleErrors.push(err.message);
        completed++;
        console.error(`[${completed}/${ids.length}] FAILED ${id}: ${err.message}`);
      } finally {
        manifest.cases[id] = {
          status,
          consoleErrors,
          pageErrors,
          capturedAt: new Date().toISOString(),
          file: `${id}.png`,
        };
        await context.close();
        if (completed % 20 === 0) {
          fs.writeFileSync(MANIFEST_PATH, JSON.stringify(manifest, null, 2) + '\n');
        }
      }
    }
  }

  try {
    const workerCount = Math.min(opts.concurrency, ids.length || 1);
    await Promise.all(Array.from({ length: workerCount }, () => worker()));
  } finally {
    fs.writeFileSync(MANIFEST_PATH, JSON.stringify(manifest, null, 2) + '\n');
    await browser.close();
  }
}

main().catch(err => {
  console.error(err);
  process.exitCode = 1;
});
