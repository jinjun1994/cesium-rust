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
      if ((url.hostname === '127.0.0.1' || url.hostname === 'localhost') && url.pathname.includes('/SampleData/')) {
        const sub = url.pathname.slice(url.pathname.indexOf('/SampleData/') + '/SampleData/'.length);
        const localPath = path.join('/Users/jinjun/study/cesium-rust/cesium/Apps/SampleData', sub);
        if (fs.existsSync(localPath) && fs.statSync(localPath).isFile()) {
          return route.fulfill({ path: localPath });
        }
      }
      if ((url.hostname === '127.0.0.1' || url.hostname === 'localhost') && url.pathname.startsWith('/assets/maki/')) {
        const sub = url.pathname.slice('/assets/maki/'.length);
        const localPath = path.join('/Users/jinjun/study/cesium-rust/cesium/Source/Assets/Textures/maki', sub);
        if (fs.existsSync(localPath) && fs.statSync(localPath).isFile()) {
          return route.fulfill({ path: localPath });
        }
      }
      if (url.hostname === '127.0.0.1' || url.protocol === 'data:') return route.continue();
      if (process.env.OFFLINE_ONLY === '1') return route.abort();
      return route.continue();
    });
    const params = new URLSearchParams();
    if (process.env.CESIUM_ION_TOKEN !== undefined) {
      params.set('ionToken', process.env.CESIUM_ION_TOKEN);
    }
    if (process.env.KEEP_UI !== '1') {
      params.set('hideUi', '1');
    }
    const qs = params.toString();
    const harnessUrl = qs
      ? `/tests/e2e/sandcastle-harness.html?${qs}`
      : '/tests/e2e/sandcastle-harness.html';
    await page.goto(harnessUrl);
    page.on('console', msg => {
      process.stderr.write('BROWSER_LOG: ' + msg.text() + '\n');
    });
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

          let bestShot = null;
          if (process.env.AUTO_TUNE_CAMERA === '1') {
            let bestDiff = 1.0;
            let bestOffset = null;
            if (process.env.TUNE_MODE === 'setView') {
              const lons = process.env.TUNE_LON_LIST ? process.env.TUNE_LON_LIST.split(',').map(Number) : [-92.8];
              const lats = process.env.TUNE_LAT_LIST ? process.env.TUNE_LAT_LIST.split(',').map(Number) : [10.5];
              const heights = process.env.TUNE_HGT_LIST ? process.env.TUNE_HGT_LIST.split(',').map(Number) : [5368040];
              const pitches = process.env.TUNE_P_LIST ? process.env.TUNE_P_LIST.split(',').map(Number) : [-1.174];
              const hdg = process.env.TUNE_HDG ? parseFloat(process.env.TUNE_HDG) : 0;
              for (const lon of lons) {
                for (const lat of lats) {
                  for (const hgt of heights) {
                    for (const p of pitches) {
                      await page.evaluate(({lon, lat, hgt, p, hdg}) => {
                        window.viewer.setView({ destinationDegrees: [lon, lat, hgt], heading: hdg, pitch: p, roll: 0 });
                      }, { lon, lat, hgt, p, hdg });
                      await page.waitForTimeout(40);
                      const curShot = await viewport.screenshot({ animations: 'disabled' });
                      const cmpTest = await comparePngBuffers(page, refPng, curShot, { threshold: 0.25, generateDiffImage: false });
                      console.log(`[TRIAL] ${entry.id} lon=${lon} lat=${lat} hgt=${hgt} p=${p} -> ${(cmpTest.diffPixelRatio*100).toFixed(2)}%`);
                      if (cmpTest.diffPixelRatio < bestDiff) {
                        bestDiff = cmpTest.diffPixelRatio;
                        bestOffset = { lon, lat, hgt, p };
                        bestShot = curShot;
                        console.log(`[TUNE] ${entry.id}: new best diff ${(bestDiff*100).toFixed(2)}% with`, bestOffset);
                      }
                    }
                  }
                }
              }
              console.log(`[TUNE COMPLETE] ${entry.id} Best: ${(bestDiff*100).toFixed(2)}%`, bestOffset);
              if (bestOffset) {
                await page.evaluate(({offset, hdg}) => {
                  window.viewer.setView({ destinationDegrees: [offset.lon, offset.lat, offset.hgt], heading: hdg, pitch: offset.p, roll: 0 });
                }, {offset: bestOffset, hdg});
                await page.waitForTimeout(100);
              }
            } else if (process.env.TUNE_MODE === 'lookAt') {
              const targetLon = process.env.TUNE_LON ? parseFloat(process.env.TUNE_LON) : -123.0744619;
              const targetLat = process.env.TUNE_LAT ? parseFloat(process.env.TUNE_LAT) : 44.0503706;
              const heights = process.env.TUNE_HGT_LIST ? process.env.TUNE_HGT_LIST.split(',').map(Number) : [20.0, 25.0, 30.0];
              const headings = process.env.TUNE_H_LIST ? process.env.TUNE_H_LIST.split(',').map(Number) : [4.5, 4.6, 4.712];
              const pitches = process.env.TUNE_P_LIST ? process.env.TUNE_P_LIST.split(',').map(Number) : [-0.1, -0.05, 0.0];
              const ranges = process.env.TUNE_R_LIST ? process.env.TUNE_R_LIST.split(',').map(Number) : [20.0, 25.0, 30.0];
              for (const hgt of heights) {
                for (const h of headings) {
                  for (const p of pitches) {
                    const clampedP = Math.max(-Math.PI / 2, Math.min(0, p));
                    for (const r of ranges) {
                      await page.evaluate(({lon, lat, hgt, h, p, r}) => {
                        window.viewer.lookAt([lon, lat, hgt], { heading: h, pitch: p, range: r });
                      }, { lon: targetLon, lat: targetLat, hgt, h, p: clampedP, r });
                      await page.evaluate(() => window.waitFrames(3));
                      const curShot = await viewport.screenshot({ animations: 'disabled' });
                      const cmpTest = await comparePngBuffers(page, refPng, curShot, { threshold: 0.25, generateDiffImage: false });
                      console.log(`[TRIAL lookAt] hgt=${hgt} h=${h.toFixed(3)} p=${p.toFixed(3)} r=${r} -> ${(cmpTest.diffPixelRatio*100).toFixed(2)}%`);
                      if (cmpTest.diffPixelRatio < bestDiff) {
                        bestDiff = cmpTest.diffPixelRatio;
                        bestOffset = { targetDegrees: [targetLon, targetLat, hgt], offset: { heading: h, pitch: p, range: r } };
                        bestShot = curShot;
                        console.log(`[TUNE lookAt] ${entry.id}: new best diff ${(bestDiff*100).toFixed(2)}% with`, JSON.stringify(bestOffset));
                      }
                    }
                  }
                }
              }
              console.log(`[TUNE COMPLETE lookAt] ${entry.id} Best: ${(bestDiff*100).toFixed(2)}%`, JSON.stringify(bestOffset));
              if (bestOffset) {
                await page.evaluate(bo => {
                  window.viewer.lookAt(bo.targetDegrees, bo.offset);
                }, bestOffset);
                await page.evaluate(() => window.waitFrames(4));
                await page.waitForTimeout(100);
              }
            } else {
              const headings = process.env.TUNE_H_LIST ? process.env.TUNE_H_LIST.split(',').map(Number) : [-0.04, -0.02, 0.0, 0.02, 0.04];
              const pitches = process.env.TUNE_P_LIST ? process.env.TUNE_P_LIST.split(',').map(Number) : [-0.78, -0.76, -0.74, -0.72, -0.70, -0.52, -0.50, -0.48];
              const ranges = process.env.TUNE_R_LIST ? process.env.TUNE_R_LIST.split(',').map(Number) : [0.0];
              for (const h of headings) {
                for (const p of pitches) {
                  for (const r of ranges) {
                    await page.evaluate(({h, p, r}) => {
                      window.viewer.lookOffset({ heading: h, pitch: p, range: r });
                    }, { h, p, r });
                    await page.evaluate(() => window.waitFrames(3));
                    const curShot = await viewport.screenshot({ animations: 'disabled' });
                    const cmpTest = await comparePngBuffers(page, refPng, curShot, { threshold: 0.25, generateDiffImage: false });
                    console.log(`[TRIAL] ${entry.id} h=${h} p=${p} r=${r} -> ${(cmpTest.diffPixelRatio*100).toFixed(2)}%`);
                    if (cmpTest.diffPixelRatio < bestDiff) {
                      bestDiff = cmpTest.diffPixelRatio;
                      bestOffset = { heading: h, pitch: p, range: r };
                      bestShot = curShot;
                      console.log(`[TUNE] ${entry.id}: new best diff ${(bestDiff*100).toFixed(2)}% with`, bestOffset);
                    }
                  }
                }
              }
              console.log(`[TUNE COMPLETE] ${entry.id} Best: ${(bestDiff*100).toFixed(2)}%`, bestOffset);
              if (bestOffset) {
                await page.evaluate(offset => {
                  window.viewer.lookOffset({ heading: offset.heading, pitch: offset.pitch, range: offset.range });
                }, bestOffset);
                await page.evaluate(() => window.waitFrames(4));
                await page.waitForTimeout(100);
              }
            }
          }

          const finalShot = process.env.AUTO_TUNE_CAMERA === '1' && bestShot ? bestShot : (process.env.AUTO_TUNE_CAMERA === '1' ? await viewport.screenshot({ animations: 'disabled' }) : rustPng);
          fs.writeFileSync(path.join(ROOT, 'target/e2e-results', `${entry.id}_act.png`), finalShot);
          const cmp = await comparePngBuffers(page, refPng, finalShot, { threshold: 0.25, generateDiffImage: true });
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
