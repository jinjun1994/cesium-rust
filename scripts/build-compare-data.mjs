#!/usr/bin/env node
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const ROOT = path.resolve(__dirname, '..');

function parseArgs(argv) {
  const args = {
    imgDir: null,
    out: path.join(ROOT, 'bindings/web/sandcastle-compare-data.json'),
  };
  for (let i = 0; i < argv.length; i++) {
    if (argv[i] === '--img-dir' && argv[i + 1]) {
      args.imgDir = path.resolve(argv[++i]);
    } else if (argv[i] === '--out' && argv[i + 1]) {
      args.out = path.resolve(argv[++i]);
    }
  }
  return args;
}

const args = parseArgs(process.argv.slice(2));
const catalog = JSON.parse(fs.readFileSync(path.join(ROOT, 'tests/sandcastle/catalog.json'), 'utf8'));
const compare = JSON.parse(fs.readFileSync(path.join(ROOT, 'docs/sandcastle-visual-compare.json'), 'utf8'));

const compareById = new Map((compare.cases || []).map((c) => [c.id, c]));

const imageSet = new Set();
if (args.imgDir && fs.existsSync(args.imgDir)) {
  for (const f of fs.readdirSync(args.imgDir)) {
    if (f.endsWith('.webp')) imageSet.add(f.slice(0, -5));
  }
}

const cases = catalog.cases.map((cat) => {
  const cmp = compareById.get(cat.id) || {};
  const labels = [...new Set((cat.labels || []).map((l) => l.trim()).filter(Boolean))];
  const diffRatio = typeof cmp.diffPixelRatio === 'number' ? cmp.diffPixelRatio : null;
  const rmse = typeof cmp.rmse === 'number' ? cmp.rmse : null;
  return {
    id: cat.id,
    title: cat.title,
    labels,
    format: cmp.format || null,
    referenceUrl: cat.referenceUrl || `https://sandcastle.cesium.com/?id=${encodeURIComponent(cat.id)}`,
    rustStatus: cmp.rustStatus || 'unknown',
    hasReference: Boolean(cmp.hasReference),
    diffPixelRatio: diffRatio,
    rmse,
    mae: typeof cmp.mae === 'number' ? cmp.mae : null,
    visiblePixels: cmp.visiblePixels ?? null,
    hasImage: imageSet.has(cat.id),
  };
});

const compared = cases.filter((c) => c.hasReference && c.diffPixelRatio !== null);
const sortedRatios = compared.map((c) => c.diffPixelRatio).sort((a, b) => a - b);
const mid = Math.floor(sortedRatios.length / 2);
const medianDiff = sortedRatios.length
  ? sortedRatios.length % 2 === 1
    ? sortedRatios[mid]
    : (sortedRatios[mid - 1] + sortedRatios[mid]) / 2
  : null;

const distribution = {
  le2: compared.filter((c) => c.diffPixelRatio <= 0.02).length,
  bt2_5: compared.filter((c) => c.diffPixelRatio > 0.02 && c.diffPixelRatio <= 0.05).length,
  bt5_10: compared.filter((c) => c.diffPixelRatio > 0.05 && c.diffPixelRatio <= 0.10).length,
  bt10_25: compared.filter((c) => c.diffPixelRatio > 0.10 && c.diffPixelRatio <= 0.25).length,
  gt25: compared.filter((c) => c.diffPixelRatio > 0.25).length,
  noRef: cases.length - compared.length,
};

const labelCounts = new Map();
for (const c of cases) {
  for (const l of c.labels) {
    labelCounts.set(l, (labelCounts.get(l) || 0) + 1);
  }
}
const categories = [...labelCounts.entries()]
  .sort((a, b) => b[1] - a[1] || a[0].localeCompare(b[0]))
  .map(([name, count]) => ({ name, count }));

const output = {
  generatedAt: compare.generatedAt || new Date().toISOString(),
  release: catalog.release,
  totalCases: cases.length,
  comparedCount: compared.length,
  withImageCount: cases.filter((c) => c.hasImage).length,
  avgDiffPixelRatio: compared.length
    ? compared.reduce((s, c) => s + c.diffPixelRatio, 0) / compared.length
    : null,
  medianDiffPixelRatio: medianDiff,
  avgRmse: compared.length
    ? compared.reduce((s, c) => s + (c.rmse ?? 0), 0) / compared.length
    : null,
  distribution,
  categories,
  cases,
};

fs.mkdirSync(path.dirname(args.out), { recursive: true });
fs.writeFileSync(args.out, JSON.stringify(output));
console.log(
  `Wrote ${args.out}: ${output.totalCases} cases, ${output.comparedCount} compared, ${output.withImageCount} with WebP images`
);
