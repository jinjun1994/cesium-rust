#!/usr/bin/env node
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const ROOT = path.resolve(__dirname, '..');

function parseArgs(argv) {
  const args = {
    input: path.join(ROOT, 'docs/sandcastle-perf-compare.json'),
    out: path.join(ROOT, 'bindings/web/sandcastle-perf-data.json'),
  };
  for (let i = 0; i < argv.length; i++) {
    if (argv[i] === '--input' && argv[i + 1]) args.input = path.resolve(argv[++i]);
    else if (argv[i] === '--out' && argv[i + 1]) args.out = path.resolve(argv[++i]);
  }
  return args;
}

const args = parseArgs(process.argv.slice(2));
const catalog = JSON.parse(fs.readFileSync(path.join(ROOT, 'tests/sandcastle/catalog.json'), 'utf8'));
let perf = { generatedAt: null, cases: [] };
if (fs.existsSync(args.input)) {
  try {
    perf = JSON.parse(fs.readFileSync(args.input, 'utf8'));
  } catch (err) {
    console.warn(`Warning: failed to parse ${args.input}: ${err.message}`);
  }
}

const perfById = new Map((perf.cases || []).map((c) => [c.id, c]));

const numOrNull = (v) => (typeof v === 'number' && Number.isFinite(v) ? v : null);

function normalizeSide(side) {
  if (!side || typeof side !== 'object') {
    return {
      totalVramMB: null,
      textureVramMB: null,
      vertexVramMB: null,
      memoryMB: null,
      cpuMs: null,
      fps: null,
      loadTimeMs: null,
    };
  }
  return {
    totalVramMB: numOrNull(side.totalVramMB),
    textureVramMB: numOrNull(side.textureVramMB),
    vertexVramMB: numOrNull(side.vertexVramMB),
    memoryMB: numOrNull(side.memoryMB),
    cpuMs: numOrNull(side.cpuMs),
    fps: numOrNull(side.fps),
    loadTimeMs: numOrNull(side.loadTimeMs),
  };
}

const cases = catalog.cases.map((cat) => {
  const p = perfById.get(cat.id) || {};
  const labels = [...new Set((cat.labels || []).map((l) => l.trim()).filter(Boolean))];
  const webgl = normalizeSide(p.webgl);
  const rust = normalizeSide(p.rust);
  const hasRust = rust.totalVramMB !== null || rust.fps !== null;
  const hasWebgl = webgl.totalVramMB !== null && webgl.totalVramMB > 0;
  const webglOnlyEmptyGlobe =
    hasWebgl && hasRust && webgl.totalVramMB < 30 && rust.totalVramMB !== null && rust.totalVramMB > 80;
  const incompleteWebgl = hasRust && (!hasWebgl || webglOnlyEmptyGlobe);
  const measured = hasRust && hasWebgl && !incompleteWebgl;
  return {
    id: cat.id,
    title: cat.title,
    labels,
    referenceUrl: cat.referenceUrl || `https://sandcastle.cesium.com/?id=${encodeURIComponent(cat.id)}`,
    measured,
    incompleteWebgl,
    webgl,
    rust,
  };
});

function avgMetric(list, side, key) {
  const vals = list.map((c) => c[side][key]).filter((v) => v !== null);
  return vals.length ? vals.reduce((a, b) => a + b, 0) / vals.length : null;
}

const measuredCases = cases.filter((c) => c.measured);
const incompleteCases = cases.filter((c) => c.incompleteWebgl);
const metrics = ['totalVramMB', 'textureVramMB', 'vertexVramMB', 'memoryMB', 'cpuMs', 'fps', 'loadTimeMs'];
const averages = { webgl: {}, rust: {} };
for (const m of metrics) {
  averages.webgl[m] = avgMetric(measuredCases, 'webgl', m);
  averages.rust[m] = avgMetric(measuredCases, 'rust', m);
}

const summary = {
  lowerVram: measuredCases.filter((c) => c.webgl.totalVramMB !== null && c.rust.totalVramMB !== null && c.rust.totalVramMB <= c.webgl.totalVramMB).length,
  lowerMem: measuredCases.filter((c) => c.webgl.memoryMB !== null && c.rust.memoryMB !== null && c.rust.memoryMB <= c.webgl.memoryMB).length,
  higherFps: measuredCases.filter((c) => c.webgl.fps !== null && c.rust.fps !== null && c.rust.fps >= c.webgl.fps).length,
  fasterLoad: measuredCases.filter((c) => c.webgl.loadTimeMs !== null && c.rust.loadTimeMs !== null && c.rust.loadTimeMs <= c.webgl.loadTimeMs).length,
  incompleteWebgl: incompleteCases.length,
  pending: cases.length - measuredCases.length - incompleteCases.length,
};

const labelCounts = new Map();
for (const c of cases) {
  for (const l of c.labels) labelCounts.set(l, (labelCounts.get(l) || 0) + 1);
}
const categories = [...labelCounts.entries()]
  .sort((a, b) => b[1] - a[1] || a[0].localeCompare(b[0]))
  .map(([name, count]) => ({ name, count }));

const output = {
  generatedAt: perf.generatedAt || null,
  release: catalog.release,
  totalCases: cases.length,
  measuredCount: measuredCases.length,
  incompleteWebglCount: incompleteCases.length,
  averages,
  summary,
  categories,
  cases,
};

fs.mkdirSync(path.dirname(args.out), { recursive: true });
fs.writeFileSync(args.out, JSON.stringify(output));
console.log(`Wrote ${args.out}: ${output.totalCases} cases, ${output.measuredCount} measured`);
