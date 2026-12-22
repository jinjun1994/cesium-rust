const $ = (id) => document.getElementById(id);

const I18N = {
  en: {
    pageTitle: 'Cesium Rust · Sandcastle 309 VRAM & Performance Benchmark',
    brandSub: 'Sandcastle VRAM & Performance Comparison (WebGL vs Rust WebGPU)',
    navWorkbench: 'Sandcastle Workbench',
    navVisual: 'Visual Diff Dashboard',
    navTerrain: '3D Tiles / Terrain Workbench',
    summaryTitle: 'Overall VRAM, Memory, CPU, FPS & Load Time Comparison',
    winTitle: 'Rust vs Official WebGL Advantage Summary (click to filter)',
    sideWebgl: 'Official WebGL (CesiumJS 1.146)',
    sideRust: 'Rust WebGPU (cesium-rs + wgpu)',
    perfFormula: 'Metrics (960×540 Chromium): Total VRAM = Texture VRAM + Vertex VRAM (+ Uniforms); WebGL VRAM is tracked via WebGL buffer/texture hooks, Rust VRAM via wgpu FrameStats; Memory = JS/WASM heap (MB); CPU = per-frame main-thread CPU time (ms); FPS = steady-state rAF frame rate; Load Time = scene ready duration (ms).',
    searchPlaceholder: 'Search case ID, title, or category…',
    allCategories: (n) => `All Categories (${n})`,
    statuses: {
      '': 'All Cases',
      lowerVram: 'Rust Lower Total VRAM',
      lowerMem: 'Rust Lower Memory',
      higherFps: 'Rust Higher FPS',
      fasterLoad: 'Rust Faster Load',
      incompleteWebgl: 'WebGL Incomplete (Excluded)',
      pending: 'Pending Benchmark',
    },
    sortOptions: {
      default: 'Default Order',
      vramRatioAsc: 'Total VRAM Ratio (Rust/WebGL): Low to High',
      rustVramDesc: 'Rust Total VRAM: High to Low',
      rustFpsDesc: 'Rust FPS: High to Low',
      rustLoadAsc: 'Rust Load Time: Fast to Slow',
      titleAsc: 'Title: A – Z',
    },
    resetBtn: 'Reset Filters',
    metaInfo: (d) => d.generatedAt
      ? `Benchmark: ${d.generatedAt} · Valid Compared: ${d.measuredCount} / ${d.totalCases} (Excluded WebGL Incomplete: ${d.incompleteWebglCount || 0})`
      : `Catalog Loaded (${d.totalCases} cases) · Pending benchmark run (run scripts/benchmark-sandcastle-perf.mjs)`,
    loadFail: (msg) => `Failed to load benchmark data: ${msg}`,
    resultCount: (shown, total) => `Showing ${shown} / ${total} cases`,
    badgeMeasured: 'Measured',
    badgeIncomplete: 'WebGL Incomplete',
    badgePending: 'Pending',
    colMetric: 'Metric',
    colWebgl: 'WebGL',
    colRust: 'Rust',
    colDelta: 'Δ / Ratio',
    metrics: {
      totalVramMB: { label: 'Total VRAM', unit: 'MB', lowerBetter: true },
      textureVramMB: { label: 'Texture VRAM', unit: 'MB', lowerBetter: true },
      vertexVramMB: { label: 'Vertex VRAM', unit: 'MB', lowerBetter: true },
      memoryMB: { label: 'Memory', unit: 'MB', lowerBetter: true },
      cpuMs: { label: 'CPU Frame', unit: 'ms', lowerBetter: true },
      fps: { label: 'FPS', unit: 'fps', lowerBetter: false },
      loadTimeMs: { label: 'Load Time', unit: 'ms', lowerBetter: true },
    },
    winLabels: {
      lowerVram: 'Lower Total VRAM',
      lowerMem: 'Lower Memory',
      higherFps: 'Higher FPS',
      fasterLoad: 'Faster Load',
      incompleteWebgl: 'WebGL Incomplete',
      pending: 'Pending',
    },
    linkOfficial: 'Official Sandcastle',
    linkProject: 'Project Sandcastle',
  },
  zh: {
    pageTitle: 'Cesium Rust · Sandcastle 309 显存与渲染性能对比',
    brandSub: 'Sandcastle 显存与渲染性能对比看板（WebGL 官方 vs Rust WebGPU）',
    navWorkbench: 'Sandcastle 验收台',
    navVisual: '视觉差异对比看板',
    navTerrain: '3D Tiles / 全球地形工作台',
    summaryTitle: '总体显存、内存、CPU、FPS 与加载时间对比',
    winTitle: 'Rust 相比官方 WebGL 优势分布（点击快速筛选）',
    sideWebgl: '第一栏：官方 WebGL 版本（CesiumJS 1.146）',
    sideRust: '第二栏：Rust WebGPU 版本（cesium-rs + wgpu）',
    perfFormula: '指标口径（960×540 Chromium）：总显存 = 纹理显存 + 顶点显存（+ Uniform）；WebGL 显存通过 WebGL 纹理/缓冲 Hook 统计，Rust 显存由 wgpu FrameStats 统计；内存 = JS/WASM 堆内存（MB）；CPU = 单帧主线程 CPU 耗时（ms）；FPS = 稳态 rAF 帧率；加载时间 = 场景就绪耗时（ms）。',
    searchPlaceholder: '搜索案例 ID、名称或分类…',
    allCategories: (n) => `全部分类 (${n})`,
    statuses: {
      '': '全部案例',
      lowerVram: 'Rust 总显存更低',
      lowerMem: 'Rust 内存更低',
      higherFps: 'Rust FPS 更高',
      fasterLoad: 'Rust 加载更快',
      incompleteWebgl: 'WebGL 未完整加载（已剔除）',
      pending: '待采集基准',
    },
    sortOptions: {
      default: '默认顺序',
      vramRatioAsc: '总显存比值 (Rust/WebGL)：从低到高',
      rustVramDesc: 'Rust 总显存：从高到低',
      rustFpsDesc: 'Rust FPS：从高到低',
      rustLoadAsc: 'Rust 加载时间：从快到慢',
      titleAsc: '名称：A – Z',
    },
    resetBtn: '重置筛选',
    metaInfo: (d) => d.generatedAt
      ? `采集时间：${d.generatedAt} · 有效对比案例：${d.measuredCount} / ${d.totalCases}（已剔除 WebGL 未完整加载：${d.incompleteWebglCount || 0}）`
      : `目录已加载（共 ${d.totalCases} 案例）· 等待运行采集脚本（scripts/benchmark-sandcastle-perf.mjs）`,
    loadFail: (msg) => `加载性能数据失败：${msg}`,
    resultCount: (shown, total) => `显示 ${shown} / ${total} 个案例`,
    badgeMeasured: '已采集',
    badgeIncomplete: 'WebGL 未完整加载',
    badgePending: '待采集',
    colMetric: '指标',
    colWebgl: 'WebGL 官方',
    colRust: 'Rust 版本',
    colDelta: '差值 / 倍率',
    metrics: {
      totalVramMB: { label: '总显存', unit: 'MB', lowerBetter: true },
      textureVramMB: { label: '纹理显存', unit: 'MB', lowerBetter: true },
      vertexVramMB: { label: '顶点显存', unit: 'MB', lowerBetter: true },
      memoryMB: { label: '内存', unit: 'MB', lowerBetter: true },
      cpuMs: { label: 'CPU 耗时', unit: 'ms', lowerBetter: true },
      fps: { label: 'FPS', unit: 'fps', lowerBetter: false },
      loadTimeMs: { label: '加载时间', unit: 'ms', lowerBetter: true },
    },
    winLabels: {
      lowerVram: '总显存更低',
      lowerMem: '内存更低',
      higherFps: 'FPS 更高',
      fasterLoad: '加载更快',
      incompleteWebgl: 'WebGL 未完整加载',
      pending: '待采集',
    },
    linkOfficial: '官方沙盒',
    linkProject: '本项目沙盒',
  },
};

const METRIC_KEYS = ['totalVramMB', 'textureVramMB', 'vertexVramMB', 'memoryMB', 'cpuMs', 'fps', 'loadTimeMs'];

let lang = localStorage.getItem('cesium-rs-perf-lang') === 'zh' ? 'zh' : 'en';
let dataset = null;

function t() {
  return I18N[lang];
}

function fmtVal(v, key) {
  if (typeof v !== 'number' || !Number.isFinite(v)) return '—';
  if (key === 'fps') return `${v.toFixed(1)}`;
  if (key === 'loadTimeMs') return `${Math.round(v)}`;
  return `${v.toFixed(2)}`;
}

function fmtDelta(webglVal, rustVal, lowerBetter) {
  if (typeof webglVal !== 'number' || typeof rustVal !== 'number' || webglVal === 0) {
    return { text: '—', cls: 'delta-na' };
  }
  const pct = ((rustVal - webglVal) / webglVal) * 100;
  const sign = pct > 0 ? '+' : '';
  const good = lowerBetter ? rustVal <= webglVal : rustVal >= webglVal;
  return {
    text: `${sign}${pct.toFixed(1)}%`,
    cls: good ? 'delta-good' : 'delta-warn',
  };
}

function applyStaticI18n() {
  const dict = t();
  document.documentElement.lang = lang === 'zh' ? 'zh-CN' : 'en';
  document.title = dict.pageTitle;
  $('langEn').classList.toggle('active', lang === 'en');
  $('langZh').classList.toggle('active', lang === 'zh');

  for (const el of document.querySelectorAll('[data-i18n]')) {
    const key = el.dataset.i18n;
    if (typeof dict[key] === 'string') el.textContent = dict[key];
  }
  $('searchInput').placeholder = dict.searchPlaceholder;

  const statusSel = $('statusSelect');
  for (const opt of statusSel.options) {
    if (dict.statuses[opt.value]) opt.textContent = dict.statuses[opt.value];
  }

  const sortSel = $('sortSelect');
  for (const opt of sortSel.options) {
    if (dict.sortOptions[opt.value]) opt.textContent = dict.sortOptions[opt.value];
  }

  const catSel = $('categorySelect');
  if (catSel.options.length > 0) {
    catSel.options[0].textContent = dict.allCategories(dataset?.totalCases ?? 309);
  }
}

function renderSummary(data) {
  const dict = t();
  $('metaInfo').textContent = dict.metaInfo(data);

  const kpiGrid = $('kpiGrid');
  kpiGrid.replaceChildren();
  for (const key of METRIC_KEYS) {
    const m = dict.metrics[key];
    const wAvg = data.averages?.webgl?.[key] ?? null;
    const rAvg = data.averages?.rust?.[key] ?? null;
    const d = fmtDelta(wAvg, rAvg, m.lowerBetter);
    const card = document.createElement('div');
    card.className = 'kpi-card';
    card.innerHTML = `
      <span class="kpi-label">${m.label} (${m.unit})</span>
      <div class="kpi-pair">
        <span>Rust: <strong>${fmtVal(rAvg, key)}</strong></span>
        <span class="kpi-delta ${d.cls}">${d.text}</span>
      </div>
      <div class="kpi-pair muted">
        <span>WebGL: ${fmtVal(wAvg, key)} ${m.unit}</span>
      </div>
    `;
    kpiGrid.append(card);
  }

  const winBar = $('winBar');
  winBar.replaceChildren();
  for (const key of ['lowerVram', 'lowerMem', 'higherFps', 'fasterLoad', 'incompleteWebgl', 'pending']) {
    const count = data.summary?.[key] ?? 0;
    const total = key === 'incompleteWebgl' || key === 'pending' ? data.totalCases : data.measuredCount;
    const btn = document.createElement('button');
    btn.type = 'button';
    btn.className = 'win-chip';
    btn.dataset.status = key;
    btn.innerHTML = `<span>${dict.winLabels[key]}</span><b>${count} / ${total}</b>`;
    btn.onclick = () => {
      const sel = $('statusSelect');
      sel.value = sel.value === key ? '' : key;
      applyFilters();
    };
    winBar.append(btn);
  }
}

function populateCategories(data) {
  const sel = $('categorySelect');
  sel.options[0].textContent = t().allCategories(data.totalCases);
  for (const cat of data.categories) {
    const opt = document.createElement('option');
    opt.value = cat.name;
    opt.textContent = `${cat.name} (${cat.count})`;
    sel.append(opt);
  }
}

function applyFilters() {
  if (!dataset) return;
  const dict = t();
  const query = $('searchInput').value.trim().toLowerCase();
  const category = $('categorySelect').value;
  const status = $('statusSelect').value;
  const sort = $('sortSelect').value;

  for (const el of document.querySelectorAll('.win-chip')) {
    el.classList.toggle('active', Boolean(status) && el.dataset.status === status);
  }

  let list = dataset.cases.filter((c) => {
    if (category && !c.labels.includes(category)) return false;
    if (status === 'lowerVram' && !(c.measured && c.rust.totalVramMB <= c.webgl.totalVramMB)) return false;
    if (status === 'lowerMem' && !(c.measured && c.rust.memoryMB <= c.webgl.memoryMB)) return false;
    if (status === 'higherFps' && !(c.measured && c.rust.fps >= c.webgl.fps)) return false;
    if (status === 'fasterLoad' && !(c.measured && c.rust.loadTimeMs <= c.webgl.loadTimeMs)) return false;
    if (status === 'incompleteWebgl' && !c.incompleteWebgl) return false;
    if (status === 'pending' && (c.measured || c.incompleteWebgl)) return false;
    if (query) {
      const hay = `${c.id} ${c.title} ${c.labels.join(' ')}`.toLowerCase();
      if (!hay.includes(query)) return false;
    }
    return true;
  });

  if (sort === 'vramRatioAsc') {
    list = [...list].sort((a, b) => {
      const ra = a.webgl.totalVramMB && a.rust.totalVramMB !== null ? a.rust.totalVramMB / a.webgl.totalVramMB : 999;
      const rb = b.webgl.totalVramMB && b.rust.totalVramMB !== null ? b.rust.totalVramMB / b.webgl.totalVramMB : 999;
      return ra - rb;
    });
  } else if (sort === 'rustVramDesc') {
    list = [...list].sort((a, b) => (b.rust.totalVramMB ?? -1) - (a.rust.totalVramMB ?? -1));
  } else if (sort === 'rustFpsDesc') {
    list = [...list].sort((a, b) => (b.rust.fps ?? -1) - (a.rust.fps ?? -1));
  } else if (sort === 'rustLoadAsc') {
    list = [...list].sort((a, b) => (a.rust.loadTimeMs ?? 999999) - (b.rust.loadTimeMs ?? 999999));
  } else if (sort === 'titleAsc') {
    list = [...list].sort((a, b) => a.title.localeCompare(b.title));
  }

  $('resultCount').textContent = dict.resultCount(list.length, dataset.totalCases);

  const grid = $('cardsGrid');
  const frag = document.createDocumentFragment();
  for (const c of list) {
    const card = document.createElement('article');
    card.className = 'case-card';

    const head = document.createElement('div');
    head.className = 'card-head';
    const badgeClass = c.measured ? 'badge-measured' : (c.incompleteWebgl ? 'badge-incomplete' : 'badge-pending');
    const badgeText = c.measured ? dict.badgeMeasured : (c.incompleteWebgl ? dict.badgeIncomplete : dict.badgePending);
    head.innerHTML = `
      <div class="card-title-wrap">
        <div class="card-title" title="${c.title}">${c.title}</div>
        <div class="card-id">${c.id}</div>
      </div>
      <span class="status-badge ${badgeClass}">${badgeText}</span>
    `;

    const table = document.createElement('table');
    table.className = 'perf-table';
    const rows = METRIC_KEYS.map((key) => {
      const m = dict.metrics[key];
      const wv = c.webgl[key];
      const rv = c.rust[key];
      const d = fmtDelta(wv, rv, m.lowerBetter);
      return `
        <tr>
          <td>${m.label} (${m.unit})</td>
          <td class="mono">${fmtVal(wv, key)}</td>
          <td class="mono">${fmtVal(rv, key)}</td>
          <td class="mono ${d.cls}">${d.text}</td>
        </tr>
      `;
    }).join('');
    table.innerHTML = `
      <thead>
        <tr>
          <th>${dict.colMetric}</th>
          <th>${dict.colWebgl}</th>
          <th>${dict.colRust}</th>
          <th>${dict.colDelta}</th>
        </tr>
      </thead>
      <tbody>${rows}</tbody>
    `;

    const body = document.createElement('div');
    body.className = 'card-body';

    const labelsDiv = document.createElement('div');
    labelsDiv.className = 'card-labels';
    for (const lbl of c.labels) {
      const tag = document.createElement('button');
      tag.type = 'button';
      tag.className = 'label-tag';
      tag.textContent = lbl;
      tag.onclick = () => {
        $('categorySelect').value = lbl;
        applyFilters();
      };
      labelsDiv.append(tag);
    }

    const links = document.createElement('div');
    links.className = 'card-links';
    links.innerHTML = `
      <a href="${c.referenceUrl}" target="_blank" rel="noopener noreferrer">${dict.linkOfficial} ↗</a>
      <a class="primary" href="sandcastle.html?id=${encodeURIComponent(c.id)}" target="_blank" rel="noopener noreferrer">${dict.linkProject} ↗</a>
    `;

    body.append(labelsDiv, links);
    card.append(head, table, body);
    frag.append(card);
  }
  grid.replaceChildren(frag);
}

function setLang(next) {
  lang = next;
  localStorage.setItem('cesium-rs-perf-lang', next);
  applyStaticI18n();
  if (dataset) {
    renderSummary(dataset);
    applyFilters();
  }
}

async function init() {
  applyStaticI18n();
  try {
    const res = await fetch('sandcastle-perf-data.json');
    if (!res.ok) throw new Error(`HTTP ${res.status}`);
    dataset = await res.json();
    renderSummary(dataset);
    populateCategories(dataset);
    applyFilters();
  } catch (err) {
    $('metaInfo').textContent = t().loadFail(err.message);
  }
}

$('langEn').onclick = () => setLang('en');
$('langZh').onclick = () => setLang('zh');
$('searchInput').oninput = applyFilters;
$('categorySelect').onchange = applyFilters;
$('statusSelect').onchange = applyFilters;
$('sortSelect').onchange = applyFilters;
$('resetBtn').onclick = () => {
  $('searchInput').value = '';
  $('categorySelect').value = '';
  $('statusSelect').value = '';
  $('sortSelect').value = 'default';
  applyFilters();
};

init();
