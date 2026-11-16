const fs = require('node:fs');
const path = require('node:path');

const ROOT = path.resolve(__dirname, '../..');
const FULL_RECIPES = JSON.parse(fs.readFileSync(path.join(ROOT, 'tests/sandcastle/full-recipes.json'), 'utf8'));
const RESULTS_DIR = path.join(ROOT, 'target/e2e-results');
const REPORT_JSON = path.join(ROOT, 'docs/sandcastle-visual-compare.json');
const REPORT_MD = path.join(ROOT, 'docs/sandcastle-visual-compare.md');

module.exports = async function globalTeardown() {
  if (!fs.existsSync(RESULTS_DIR)) return;
  const workerFiles = fs.readdirSync(RESULTS_DIR).filter(f => /^sandcastle-worker-\d+\.json$/.test(f));
  if (!workerFiles.length) return;

  const byId = new Map();
  if (fs.existsSync(REPORT_JSON) && (process.env.SANDCASTLE_IDS || process.env.SANDCASTLE_MIN_DIFF || process.env.SANDCASTLE_MAX_DIFF)) {
    try {
      const prev = JSON.parse(fs.readFileSync(REPORT_JSON, 'utf8'));
      if (Array.isArray(prev.cases)) {
        for (const c of prev.cases) byId.set(c.id, c);
      }
    } catch (_) {}
  }

  for (const f of workerFiles) {
    const p = path.join(RESULTS_DIR, f);
    try {
      const arr = JSON.parse(fs.readFileSync(p, 'utf8'));
      for (const r of arr) byId.set(r.id, r);
      fs.unlinkSync(p);
    } catch (_) {}
  }

  const order = new Map(FULL_RECIPES.cases.map((c, i) => [c.id, i]));
  const merged = Array.from(byId.values()).sort((a, b) => (order.get(a.id) ?? 9999) - (order.get(b.id) ?? 9999));

  const summary = {
    generatedAt: new Date().toISOString(),
    totalSelected: merged.length,
    rustRendered: merged.filter(r => r.rustStatus === 'passed').length,
    rustFailed: merged.filter(r => r.rustStatus === 'failed').length,
    withReference: merged.filter(r => r.hasReference).length,
    refMatchedWithin2Pct: merged.filter(r => r.hasReference && r.diffPixelRatio <= 0.02).length,
    refMatchedWithin10Pct: merged.filter(r => r.hasReference && r.diffPixelRatio <= 0.10).length,
    avgDiffPixelRatio: (() => {
      const compared = merged.filter(r => r.hasReference && typeof r.diffPixelRatio === 'number');
      return compared.length ? compared.reduce((s, r) => s + r.diffPixelRatio, 0) / compared.length : null;
    })(),
    avgRmse: (() => {
      const compared = merged.filter(r => r.hasReference && typeof r.rmse === 'number');
      return compared.length ? compared.reduce((s, r) => s + r.rmse, 0) / compared.length : null;
    })(),
    cases: merged,
  };

  fs.writeFileSync(REPORT_JSON, JSON.stringify(summary, null, 2) + '\n');

  const lines = [
    '# Sandcastle 同场景视觉对照报告',
    '',
    `- 生成时间: ${summary.generatedAt}`,
    `- 测试案例数: ${summary.totalSelected}`,
    `- Rust WebGPU 渲染成功: ${summary.rustRendered} / ${summary.totalSelected}`,
    `- 已有原版 CesiumJS 基准图: ${summary.withReference}`,
    `- 原版视觉误差 <= 2%: ${summary.refMatchedWithin2Pct} / ${summary.withReference}`,
    `- 原版视觉误差 <= 10%: ${summary.refMatchedWithin10Pct} / ${summary.withReference}`,
    ...(summary.avgDiffPixelRatio !== null ? [`- 平均像素差异率 (threshold=0.25): ${(summary.avgDiffPixelRatio * 100).toFixed(2)}%`] : []),
    ...(summary.avgRmse !== null ? [`- 平均 RMSE: ${summary.avgRmse.toFixed(4)}`] : []),
    '',
    '| 案例 ID | 格式 | Rust 状态 | 非空像素 | 原版基准 | 差异像素率 | RMSE | 差异图 |',
    '| --- | --- | --- | ---: | --- | ---: | ---: | --- |',
  ];
  for (const r of merged) {
    const diffPct = r.hasReference && typeof r.diffPixelRatio === 'number' ? `${(r.diffPixelRatio * 100).toFixed(2)}%` : '-';
    const rmse = r.hasReference && typeof r.rmse === 'number' ? r.rmse.toFixed(4) : '-';
    const diffImg = r.diffImage ? `[diff](${path.relative(path.join(ROOT, 'docs'), r.diffImage)})` : '-';
    lines.push(`| ${r.id} | ${r.format} | ${r.rustStatus} | ${r.visiblePixels ?? 0} | ${r.hasReference ? 'yes' : 'no'} | ${diffPct} | ${rmse} | ${diffImg} |`);
  }
  fs.writeFileSync(REPORT_MD, lines.join('\n') + '\n');
};
