const $ = (id) => document.getElementById(id);

const BUCKETS = [
  { key: 'le2', label: '≤ 2%', color: 'var(--green)' },
  { key: 'bt2_5', label: '2% – 5%', color: 'var(--teal)' },
  { key: 'bt5_10', label: '5% – 10%', color: 'var(--blue)' },
  { key: 'bt10_25', label: '10% – 25%', color: 'var(--amber)' },
  { key: 'gt25', label: '> 25%', color: 'var(--red)' },
  { key: 'noRef', label: '无基准', color: 'var(--gray)' },
];

let dataset = null;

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

function renderSummary(data) {
  $('metaInfo').textContent = `数据生成时间：${data.generatedAt} · 已有 WebP 差异图：${data.withImageCount} / ${data.totalCases}`;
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
    if (count > 0) {
      const seg = document.createElement('button');
      seg.type = 'button';
      seg.className = 'dist-seg';
      seg.style.width = `${pct}%`;
      seg.style.background = b.color;
      seg.title = `${b.label}：${count} 例 (${pct.toFixed(1)}%)`;
      seg.onclick = () => toggleBucket(b.key);
      bar.append(seg);
    }

    const item = document.createElement('button');
    item.type = 'button';
    item.className = 'legend-item';
    item.dataset.bucket = b.key;
    item.innerHTML = `<span class="legend-dot" style="background:${b.color}"></span><span>${b.label}：<b>${count}</b> (${pct.toFixed(1)}%)</span>`;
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
  for (const cat of data.categories) {
    const opt = document.createElement('option');
    opt.value = cat.name;
    opt.textContent = `${cat.name} (${cat.count})`;
    sel.append(opt);
  }
}

function openLightbox(c) {
  const dlg = $('lightbox');
  $('lightboxTitle').textContent = `${c.title} (${c.id}) · 差异率 ${fmtPct(c.diffPixelRatio)}`;
  $('lightboxImg').src = `diff-images/${encodeURIComponent(c.id)}.webp`;
  $('lightboxImg').alt = `${c.title} 视觉差异对比图`;
  $('lightboxOfficial').href = c.referenceUrl;
  $('lightboxLocal').href = `sandcastle.html?id=${encodeURIComponent(c.id)}`;
  dlg.showModal();
}

function applyFilters() {
  if (!dataset) return;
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

  $('resultCount').textContent = `显示 ${list.length} / ${dataset.totalCases} 个案例`;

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
      img.alt = `${c.title} 对比图`;
      img.onclick = () => openLightbox(c);
      thumbWrap.append(img);
    } else {
      const empty = document.createElement('div');
      empty.className = 'no-thumb';
      empty.textContent = '暂无对比图（待后续重跑生成）';
      thumbWrap.append(empty);
    }

    const body = document.createElement('div');
    body.className = 'card-body';

    const metrics = document.createElement('div');
    metrics.className = 'card-metrics';
    metrics.innerHTML = `
      <span>RMSE: <b>${typeof c.rmse === 'number' ? c.rmse.toFixed(4) : '—'}</b></span>
      <span>格式: <b>${c.format || '—'}</b></span>
      <span>状态: <b>${c.rustStatus}</b></span>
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
      <a href="${c.referenceUrl}" target="_blank" rel="noopener noreferrer">官方沙盒 ↗</a>
      <a class="primary" href="sandcastle.html?id=${encodeURIComponent(c.id)}" target="_blank" rel="noopener noreferrer">本项目沙盒 ↗</a>
    `;

    body.append(metrics, labelsDiv, links);
    card.append(head, thumbWrap, body);
    frag.append(card);
  }
  grid.replaceChildren(frag);
}

async function init() {
  try {
    const res = await fetch('sandcastle-compare-data.json');
    if (!res.ok) throw new Error(`HTTP ${res.status}`);
    dataset = await res.json();
    renderSummary(dataset);
    populateCategories(dataset);
    applyFilters();
  } catch (err) {
    $('metaInfo').textContent = `加载对比数据失败：${err.message}`;
  }
}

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
