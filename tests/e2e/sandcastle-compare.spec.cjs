const fs = require('node:fs');
const path = require('node:path');
const { test, expect } = require('playwright/test');
const { comparePngBuffers } = require('./visual-compare.cjs');

const ROOT = path.resolve(__dirname, '../..');
const FULL_RECIPES = JSON.parse(fs.readFileSync(path.join(ROOT, 'tests/sandcastle/full-recipes.json'), 'utf8'));
const REF_DIR = path.join(ROOT, 'tests/e2e/sandcastle-reference');
const DIFF_DIR = path.join(ROOT, 'target/e2e-results/sandcastle-diff');
const REPORT_JSON = path.join(ROOT, 'docs/sandcastle-visual-compare.json');
const REPORT_MD = path.join(ROOT, 'docs/sandcastle-visual-compare.md');

function selectCases() {
  let cases = FULL_RECIPES.cases;
  if (process.env.SANDCASTLE_IDS) {
    const wanted = new Set(process.env.SANDCASTLE_IDS.split(',').map(s => s.trim()).filter(Boolean));
    cases = cases.filter(c => wanted.has(c.id));
  } else if (process.env.SANDCASTLE_MIN_DIFF || process.env.SANDCASTLE_MAX_DIFF) {
    const minDiff = process.env.SANDCASTLE_MIN_DIFF ? Number(process.env.SANDCASTLE_MIN_DIFF) : 0;
    const maxDiff = process.env.SANDCASTLE_MAX_DIFF ? Number(process.env.SANDCASTLE_MAX_DIFF) : 1;
    const prev = fs.existsSync(REPORT_JSON) ? JSON.parse(fs.readFileSync(REPORT_JSON, 'utf8')) : { cases: [] };
    const prevMap = new Map((prev.cases || []).map(c => [c.id, c]));
    cases = cases.filter(c => {
      const r = prevMap.get(c.id);
      if (!r || !r.hasReference || typeof r.diffPixelRatio !== 'number') return true;
      return r.diffPixelRatio > minDiff && r.diffPixelRatio <= maxDiff;
    });
  } else {
    const offset = Number(process.env.SANDCASTLE_OFFSET || 0);
    const limit = process.env.SANDCASTLE_LIMIT ? Number(process.env.SANDCASTLE_LIMIT) : cases.length;
    cases = cases.slice(offset, offset + limit);
  }
  return cases;
}

const SELECTED_CASES = selectCases();

test.describe('Sandcastle same-scene screenshot comparison', () => {
  test.describe.configure({ mode: 'parallel' });
  let page;
  let pageErrors = [];
  const results = [];

  async function ensureHarnessReady() {
    if (page && !page.isClosed()) {
      const hasViewer = await page.evaluate(() => Boolean(window.viewer && window.runSandcastleCase)).catch(() => false);
      if (hasViewer) return;
    }
    if (page && !page.isClosed()) await page.close().catch(() => {});
    page = await test.info()._projectInternal ? page : page;
  }

  test.beforeAll(async ({ browser }) => {
    fs.mkdirSync(DIFF_DIR, { recursive: true });
    const context = await browser.newContext({ viewport: { width: 960, height: 540 }, deviceScaleFactor: 1 });
    page = await context.newPage();
    page.on('pageerror', err => pageErrors.push(err.message));
    await page.route('**/*', route => {
      const url = new URL(route.request().url());
      if ((url.hostname === '127.0.0.1' || url.hostname === 'localhost') && url.pathname.startsWith('/tests/SampleData/')) {
        const localPath = path.join('/Users/jinjun/study/cesium-rust/cesium/Apps/SampleData', url.pathname.slice('/tests/SampleData/'.length));
        if (fs.existsSync(localPath) && fs.statSync(localPath).isFile()) {
          return route.fulfill({ path: localPath });
        }
      }
      if (url.hostname === '127.0.0.1' || url.protocol === 'data:') return route.continue();
      if (process.env.OFFLINE_ONLY === '1') return route.abort();
      return route.continue();
    });
    const harnessUrl = process.env.CESIUM_ION_TOKEN !== undefined
      ? `/tests/e2e/sandcastle-harness.html?ionToken=${encodeURIComponent(process.env.CESIUM_ION_TOKEN)}`
      : '/tests/e2e/sandcastle-harness.html';
    await page.goto(harnessUrl);
    await page.waitForFunction(() => Boolean(window.viewer && window.runSandcastleCase), null, { timeout: 30000 });
  });

  test.afterAll(async () => {
    if (page) await page.context().close().catch(() => {});
    const outDir = path.join(ROOT, 'target/e2e-results');
    fs.mkdirSync(outDir, { recursive: true });
    const workerId = test.info().parallelIndex ?? process.pid;
    const workerFile = path.join(outDir, `sandcastle-worker-${workerId}.json`);
    let prev = [];
    if (fs.existsSync(workerFile)) {
      try { prev = JSON.parse(fs.readFileSync(workerFile, 'utf8')); } catch (_) {}
    }
    const byId = new Map(prev.map(r => [r.id, r]));
    for (const r of results) byId.set(r.id, r);
    fs.writeFileSync(workerFile, JSON.stringify(Array.from(byId.values())));
  });

  for (const entry of SELECTED_CASES) {
    test(`Sandcastle ${entry.id}`, async () => {
      pageErrors = [];
      await page.evaluate(() => { window.testErrors = []; });

      const record = {
        id: entry.id,
        format: entry.format,
        framing: entry.framing,
        rustStatus: 'passed',
        hasReference: false,
        visiblePixels: 0,
        diffPixelRatio: null,
        mae: null,
        rmse: null,
        diffImage: null,
        error: null,
      };

      try {
        await page.evaluate(id => window.runSandcastleCase(id), entry.id);
        if (process.env.DEBUG_DIAG === '1') {
          console.log('DIAG', entry.id, await page.evaluate(() => JSON.stringify({ diag: window.viewer.diagnostics, stats: window.viewer.stats })));
        }
        const testErrors = await page.evaluate(() => window.testErrors);
        expect(testErrors).toEqual([]);
        expect(pageErrors).toEqual([]);

        const visiblePixels = await page.evaluate(() => new Promise(resolve => requestAnimationFrame(() => {
          const canvas = document.getElementById('canvas');
          const copy = document.createElement('canvas');
          copy.width = canvas.width;
          copy.height = canvas.height;
          const ctx = copy.getContext('2d');
          ctx.drawImage(canvas, 0, 0);
          const pixels = ctx.getImageData(0, 0, copy.width, copy.height).data;
          let count = 0;
          for (let i = 0; i < pixels.length; i += 4) {
            if (pixels[i] > 25 || pixels[i + 1] > 25 || pixels[i + 2] > 25) count++;
          }
          resolve(count);
        })));
        record.visiblePixels = visiblePixels;
        expect(visiblePixels).toBeGreaterThan(100);

        const viewport = page.locator('#viewport');
        const rustPng = await viewport.screenshot({ animations: 'disabled' });

        if (process.env.REGRESSION_SNAPSHOTS === '1') {
          await expect(viewport).toHaveScreenshot(`${entry.id}.png`, { timeout: 20000, animations: 'disabled' });
        }

        const refPath = path.join(REF_DIR, `${entry.id}.png`);
        if (fs.existsSync(refPath)) {
          record.hasReference = true;
          const refPng = fs.readFileSync(refPath);
          const cmp = await comparePngBuffers(page, refPng, rustPng, { threshold: 0.25, generateDiffImage: true });
          record.diffPixelRatio = cmp.diffPixelRatio;
          record.mae = cmp.mae;
          record.rmse = cmp.rmse;
          if (cmp.compositeBuffer) {
            const diffPath = path.join(DIFF_DIR, `${entry.id}.png`);
            fs.writeFileSync(diffPath, cmp.compositeBuffer);
            record.diffImage = diffPath;
          }
          if (process.env.STRICT_REF_MATCH === '1') {
            expect(cmp.diffPixelRatio).toBeLessThanOrEqual(0.02);
          }
        }
      } catch (err) {
        record.rustStatus = 'failed';
        record.error = err.message;
        // Reload harness on failure so subsequent tests start clean
        await page.goto('/tests/e2e/sandcastle-harness.html').catch(() => {});
        await page.waitForFunction(() => Boolean(window.viewer && window.runSandcastleCase), null, { timeout: 30000 }).catch(() => {});
        throw err;
      } finally {
        results.push(record);
      }
    });
  }
});
