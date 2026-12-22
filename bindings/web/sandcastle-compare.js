const $ = (id) => document.getElementById(id);

const I18N = {
  en: {
    pageTitle: 'Cesium Rust · Sandcastle 309 Visual Diff Comparison',
    brandSub: 'Sandcastle Visual Diff Dashboard (CesiumJS 1.146 Baseline)',
    navWorkbench: 'Sandcastle Workbench',
    navPerf: 'VRAM & Performance',
    navTerrain: '3D Tiles / Terrain Workbench',
    summaryTitle: 'Overall Diff Rate & Distribution',
    kpiTotal: 'Total Cases',
    kpiAvgDiff: 'Mean Pixel Diff',
    kpiMedianDiff: 'Median Pixel Diff',
    kpiWithin10: 'Diff ≤ 10%',
    kpiWithin2: 'Diff ≤ 2%',
    kpiAvgRmse: 'Mean RMSE',
    distTitle: 'Diff Rate Distribution (click a bucket to filter)',
    panel1: 'WebGL Version (Official CesiumJS 1.146)',
    panel2: 'Rust Version (WebGPU)',
    panel3: 'Diff Pixels (Yellow–Red = differing pixels, dimmed gray = matched)',
    diffFormula: 'Diff Calculation (960×540): A pixel is marked as differing when max(|ΔR|, |ΔG|, |ΔB|) / 255 > 0.25 (channel delta > 64). Diff Rate = differing pixels / total pixels (518,400); RMSE = root-mean-square error across normalized RGB channels.',
    lightboxNote: 'Left: WebGL (CesiumJS 1.146) | Middle: Rust (WebGPU) | Right: Diff Pixels (max |ΔRGB|/255 > 0.25 highlighted in yellow–red)',
    searchPlaceholder: 'Search case ID, title, or category…',
    allCategories: (n) => `All Categories (${n})`,
    buckets: {
      '': 'All Diff Buckets',
      le2: '≤ 2% (Minimal)',
      bt2_5: '2% – 5% (Low)',
      bt5_10: '5% – 10% (Pass)',
      bt10_25: '10% – 25% (Moderate)',
      gt25: '> 25% (High)',
      noRef: 'No Baseline',
    },
    bucketShort: {
      le2: '≤ 2%',
      bt2_5: '2% – 5%',
      bt5_10: '5% – 10%',
      bt10_25: '10% – 25%',
      gt25: '> 25%',
      noRef: 'No Baseline',
    },
    sortOptions: {
      default: 'Default Order',
      diffAsc: 'Diff Rate: Low to High',
      diffDesc: 'Diff Rate: High to Low',
      titleAsc: 'Title: A – Z',
    },
    resetBtn: 'Reset Filters',
    metaInfo: (d) => `Generated: ${d.generatedAt} · WebP Diff Images: ${d.withImageCount} / ${d.totalCases}`,
    loadFail: (msg) => `Failed to load comparison data: ${msg}`,
    resultCount: (shown, total) => `Showing ${shown} / ${total} cases`,
    noThumb: 'No diff image yet (pending re-run)',
    formatLabel: 'Format',
    statusLabel: 'Status',
    linkOfficial: 'Official Sandcastle',
    linkProject: 'Project Sandcastle',
    closeBtn: 'Close',
    lightboxTitle: (c, pct) => `${c.title} (${c.id}) · Diff ${pct}`,
  },
  zh: {
    pageTitle: 'Cesium Rust · Sandcastle 309 案例视觉差异对比',
    brandSub: 'Sandcastle 视觉差异对比看板（CesiumJS 1.146 基准）',
    navWorkbench: 'Sandcastle 验收台',
    navPerf: '显存与性能对比',
    navTerrain: '3D Tiles / 全球地形工作台',
    summaryTitle: '总体差异率情况与分布',
    kpiTotal: '案例总数',
    kpiAvgDiff: '平均像素差异率',
    kpiMedianDiff: '中位像素差异率',
    kpiWithin10: '差异率 ≤ 10%',
    kpiWithin2: '差异率 ≤ 2%',
    kpiAvgRmse: '平均 RMSE',
    distTitle: '差异率区间分布（点击区间可快速筛选）',
    panel1: '第一张：WebGL 版本（原版 CesiumJS 1.146）',
    panel2: '第二张：Rust 版本（WebGPU）',
    panel3: '第三张：差异点（黄红高亮 = 超出容差的差异像素，暗灰 = 匹配像素）',
    diffFormula: '差异计算方式（960×540）：对每个像素计算 RGB 三通道最大差值 max(|ΔR|, |ΔG|, |ΔB|) / 255，若 > 0.25（通道差值 > 64）则记为差异像素；差异率 = 差异像素数 / 总像素数（518,400）；RMSE 为归一化 RGB 通道的均方根误差。',
    lightboxNote: '左：WebGL 版本（CesiumJS 1.146） | 中：Rust 版本（WebGPU） | 右：差异点（max |ΔRGB|/255 > 0.25 以黄红高亮）',
    searchPlaceholder: '搜索案例 ID、名称或分类…',
    allCategories: (n) => `全部分类 (${n})`,
    buckets: {
      '': '全部差异率区间',
      le2: '≤ 2%（极低差异）',
      bt2_5: '2% – 5%（低差异）',
      bt5_10: '5% – 10%（达标）',
      bt10_25: '10% – 25%（中等差异）',
      gt25: '> 25%（高差异）',
      noRef: '无基准 / 待对比',
    },
    bucketShort: {
      le2: '≤ 2%',
      bt2_5: '2% – 5%',
      bt5_10: '5% – 10%',
      bt10_25: '10% – 25%',
      gt25: '> 25%',
      noRef: '无基准',
    },
    sortOptions: {
      default: '默认顺序',
      diffAsc: '差异率：从低到高',
      diffDesc: '差异率：从高到低',
      titleAsc: '名称：A – Z',
    },
    resetBtn: '重置筛选',
    metaInfo: (d) => `数据生成时间：${d.generatedAt} · 已有 WebP 差异图：${d.withImageCount} / ${d.totalCases}`,
    loadFail: (msg) => `加载对比数据失败：${msg}`,
    resultCount: (shown, total) => `显示 ${shown} / ${total} 个案例`,
    noThumb: '暂无对比图（待后续重跑生成）',
    formatLabel: '格式',
    statusLabel: '状态',
    linkOfficial: '官方沙盒',
    linkProject: '本项目沙盒',
    closeBtn: '关闭',
    lightboxTitle: (c, pct) => `${c.title} (${c.id}) · 差异率 ${pct}`,
  },
};

const BUCKETS = [
  { key: 'le2', color: 'var(--green)' },
  { key: 'bt2_5', color: 'var(--teal)' },
  { key: 'bt5_10', color: 'var(--blue)' },
  { key: 'bt10_25', color: 'var(--amber)' },
  { key: 'gt25', color: 'var(--red)' },
  { key: 'noRef', color: 'var(--gray)' },
];

let lang = localStorage.getItem('cesium-rs-compare-lang') === 'zh' ? 'zh' : 'en';
let dataset = null;

function t() {
  return I18N[lang];
}

function getBucket(c) {
  if (!c.hasReference || typeof c.diffPixelRatio !== 'number') return 'noRef';
  const r = c.diffPixelRatio;
  if (r <= 0.02) return 'le2';
  if (r <= 0.05) return 'bt2_5';
  if (r <= 0.10) return 'bt5_10';
  if (r <= 0.25) return 'bt10_25';
  return 'gt25';
}

function fmtPct(ratio) {
  return typeof ratio === 'number' ? `${(ratio * 100).toFixed(2)}%` : '—';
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

  const bucketSel = $('bucketSelect');
  for (const opt of bucketSel.options) {
    if (dict.buckets[opt.value]) opt.textContent = dict.buckets[opt.value];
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
  $('kpiTotal').textContent = `${data.totalCases}`;
  $('kpiAvgDiff').textContent = fmtPct(data.avgDiffPixelRatio);
  $('kpiMedianDiff').textContent = fmtPct(data.medianDiffPixelRatio);
  const within10 = data.distribution.le2 + data.distribution.bt2_5 + data.distribution.bt5_10;
  $('kpiWithin10').textContent = `${within10} / ${data.comparedCount}`;
  $('kpiWithin2').textContent = `${data.distribution.le2} / ${data.comparedCount}`;
  $('kpiAvgRmse').textContent = typeof data.avgRmse === 'number' ? data.avgRmse.toFixed(4) : '—';

  const bar = $('distBar');
  const legend = $('distLegend');
  bar.replaceChildren();
  legend.replaceChildren();

  for (const b of BUCKETS) {
    const count = data.distribution[b.key] || 0;
    const pct = data.totalCases ? (count / data.totalCases) * 100 : 0;
    const label = dict.bucketShort[b.key];
    if (count > 0) {
      const seg = document.createElement('button');
      seg.type = 'button';
      seg.className = 'dist-seg';
      seg.style.width = `${pct}%`;
      seg.style.background = b.color;
      seg.title = `${label}: ${count} (${pct.toFixed(1)}%)`;
      seg.onclick = () => toggleBucket(b.key);
      bar.append(seg);
    }

    const item = document.createElement('button');
    item.type = 'button';
    item.className = 'legend-item';
    item.dataset.bucket = b.key;
    item.innerHTML = `<span class="legend-dot" style="background:${b.color}"></span><span>${label}: <b>${count}</b> (${pct.toFixed(1)}%)</span>`;
    item.onclick = () => toggleBucket(b.key);
    legend.append(item);
  }
}

function toggleBucket(key) {
  const sel = $('bucketSelect');
  sel.value = sel.value === key ? '' : key;
  applyFilters();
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

function openLightbox(c) {
  const dlg = $('lightbox');
  $('lightboxTitle').textContent = t().lightboxTitle(c, fmtPct(c.diffPixelRatio));
  $('lightboxImg').src = `diff-images/${encodeURIComponent(c.id)}.webp`;
  $('lightboxImg').alt = `${c.title} visual diff`;
  $('lightboxOfficial').href = c.referenceUrl;
  $('lightboxLocal').href = `sandcastle.html?id=${encodeURIComponent(c.id)}`;
  dlg.showModal();
}

function applyFilters() {
  if (!dataset) return;
  const dict = t();
  const query = $('searchInput').value.trim().toLowerCase();
  const category = $('categorySelect').value;
  const bucket = $('bucketSelect').value;
  const sort = $('sortSelect').value;

  for (const el of document.querySelectorAll('.legend-item')) {
    el.classList.toggle('active', Boolean(bucket) && el.dataset.bucket === bucket);
  }

  let list = dataset.cases.filter((c) => {
    if (category && !c.labels.includes(category)) return false;
    if (bucket && getBucket(c) !== bucket) return false;
    if (query) {
      const hay = `${c.id} ${c.title} ${c.labels.join(' ')}`.toLowerCase();
      if (!hay.includes(query)) return false;
    }
    return true;
  });

  if (sort === 'diffAsc') {
    list = [...list].sort((a, b) => (a.diffPixelRatio ?? 99) - (b.diffPixelRatio ?? 99));
  } else if (sort === 'diffDesc') {
    list = [...list].sort((a, b) => (b.diffPixelRatio ?? -1) - (a.diffPixelRatio ?? -1));
  } else if (sort === 'titleAsc') {
    list = [...list].sort((a, b) => a.title.localeCompare(b.title));
  }

  $('resultCount').textContent = dict.resultCount(list.length, dataset.totalCases);

  const grid = $('cardsGrid');
  const frag = document.createDocumentFragment();
  for (const c of list) {
    const bKey = getBucket(c);
    const card = document.createElement('article');
    card.className = 'case-card';

    const head = document.createElement('div');
    head.className = 'card-head';
    head.innerHTML = `
      <div class="card-title-wrap">
        <div class="card-title" title="${c.title}">${c.title}</div>
        <div class="card-id">${c.id}</div>
      </div>
      <span class="diff-badge badge-${bKey}">${fmtPct(c.diffPixelRatio)}</span>
    `;

    const thumbWrap = document.createElement('div');
    thumbWrap.className = 'card-thumb-wrap';
    if (c.hasImage) {
      const img = document.createElement('img');
      img.className = 'card-thumb';
      img.loading = 'lazy';
      img.decoding = 'async';
      img.src = `diff-images/${encodeURIComponent(c.id)}.webp`;
      img.alt = `${c.title} diff`;
      img.onclick = () => openLightbox(c);
      thumbWrap.append(img);
    } else {
      const empty = document.createElement('div');
      empty.className = 'no-thumb';
      empty.textContent = dict.noThumb;
      thumbWrap.append(empty);
    }

    const body = document.createElement('div');
    body.className = 'card-body';

    const metrics = document.createElement('div');
    metrics.className = 'card-metrics';
    metrics.innerHTML = `
      <span>RMSE: <b>${typeof c.rmse === 'number' ? c.rmse.toFixed(4) : '—'}</b></span>
      <span>${dict.formatLabel}: <b>${c.format || '—'}</b></span>
      <span>${dict.statusLabel}: <b>${c.rustStatus}</b></span>
    `;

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

    body.append(metrics, labelsDiv, links);
    card.append(head, thumbWrap, body);
    frag.append(card);
  }
  grid.replaceChildren(frag);
}

function setLang(next) {
  lang = next;
  localStorage.setItem('cesium-rs-compare-lang', next);
  applyStaticI18n();
  if (dataset) {
    renderSummary(dataset);
    applyFilters();
  }
}

async function init() {
  applyStaticI18n();
  try {
    const res = await fetch('sandcastle-compare-data.json');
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
$('bucketSelect').onchange = applyFilters;
$('sortSelect').onchange = applyFilters;
$('resetBtn').onclick = () => {
  $('searchInput').value = '';
  $('categorySelect').value = '';
  $('bucketSelect').value = '';
  $('sortSelect').value = 'default';
  applyFilters();
};
$('lightboxClose').onclick = () => $('lightbox').close();
$('lightbox').onclick = (e) => {
  if (e.target === $('lightbox')) $('lightbox').close();
};

init();
