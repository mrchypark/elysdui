/* Pure SVG path and layout helpers for upstream Ely chart parity. */
const num = (v, fallback = 0) => (Number.isFinite(Number(v)) ? Number(v) : fallback);
const round = v => Number(v.toFixed(2));

/**
 * Generates an SVG path string for a polyline using the requested curve mode.
 * @param {Array<{x:number,y:number}>} points
 * @param {'linear'|'step'|'monotone'|'smooth'} mode
 */
export function interpolateCurve(points = [], mode = 'linear') {
  if (!Array.isArray(points) || points.length === 0) return '';
  const pts = points.map(p => ({ x: num(p.x), y: num(p.y) }));
  if (pts.length === 1) return `M${round(pts[0].x)},${round(pts[0].y)}`;
  if (mode === 'step') {
    let d = `M${round(pts[0].x)},${round(pts[0].y)}`;
    for (let i = 1; i < pts.length; i++) {
      d += `H${round(pts[i].x)}V${round(pts[i].y)}`;
    }
    return d;
  }
  if (mode === 'monotone' || mode === 'smooth') {
    let d = `M${round(pts[0].x)},${round(pts[0].y)}`;
    for (let i = 1; i < pts.length; i++) {
      const p0 = pts[i - 1], p1 = pts[i];
      const cx = (p0.x + p1.x) / 2;
      d += `C${round(cx)},${round(p0.y)} ${round(cx)},${round(p1.y)} ${round(p1.x)},${round(p1.y)}`;
    }
    return d;
  }
  return pts.map((p, i) => `${i === 0 ? 'M' : 'L'}${round(p.x)},${round(p.y)}`).join('');
}

/**
 * Returns an SVG path string centered at (cx, cy) for a chart marker symbol.
 * @param {'circle'|'square'|'diamond'|'triangle'|'cross'} kind
 */
export function symbolPath(kind = 'circle', cx = 0, cy = 0, size = 4) {
  const r = Math.max(1, num(size, 4));
  const x = num(cx), y = num(cy);
  switch (kind) {
    case 'square':
      return `M${round(x - r)},${round(y - r)}h${round(r * 2)}v${round(r * 2)}h${round(-r * 2)}Z`;
    case 'diamond':
      return `M${round(x)},${round(y - r)}L${round(x + r)},${round(y)}L${round(x)},${round(y + r)}L${round(x - r)},${round(y)}Z`;
    case 'triangle':
      return `M${round(x)},${round(y - r)}L${round(x + r)},${round(y + r)}L${round(x - r)},${round(y + r)}Z`;
    case 'cross':
      return `M${round(x - r)},${round(y)}H${round(x + r)}M${round(x)},${round(y - r)}V${round(y + r)}`;
    default:
      return `M${round(x - r)},${round(y)}a${round(r)},${round(r)} 0 1,0 ${round(r * 2)},0a${round(r)},${round(r)} 0 1,0 ${round(-r * 2)},0`;
  }
}

/** Computes polar wedge SVG paths from { label, value } items. */
export function polarModel(items = [], { cx = 160, cy = 120, radius = 90 } = {}) {
  if (!Array.isArray(items) || items.length === 0) return { segments: [] };
  const maxVal = Math.max(1, ...items.map(item => Math.max(0, num(item.value))));
  const step = (Math.PI * 2) / items.length;
  const segments = items.map((item, i) => {
    const a0 = i * step - Math.PI / 2;
    const a1 = a0 + step;
    const r = (Math.max(0, num(item.value)) / maxVal) * radius;
    const x0 = cx + r * Math.cos(a0), y0 = cy + r * Math.sin(a0);
    const x1 = cx + r * Math.cos(a1), y1 = cy + r * Math.sin(a1);
    const large = step > Math.PI ? 1 : 0;
    return {
      label: String(item.label ?? ''),
      value: num(item.value),
      path: `M${round(cx)},${round(cy)}L${round(x0)},${round(y0)}A${round(r)},${round(r)} 0 ${large},1 ${round(x1)},${round(y1)}Z`,
    };
  });
  return { segments };
}

/** Computes simple top-down coordinates for a hierarchical tree chart. */
export function treeChartModel(root, { width = 320, height = 160, padding = 20 } = {}) {
  if (!root || typeof root !== 'object') return { nodes: [], edges: [] };
  const nodes = [], edges = [];
  let maxDepth = 0;
  const measure = (node, depth) => {
    maxDepth = Math.max(maxDepth, depth);
    const children = Array.isArray(node.children) ? node.children : [];
    if (children.length === 0) return 1;
    return children.reduce((sum, child) => sum + measure(child, depth + 1), 0);
  };
  const totalLeaves = measure(root, 0);
  const usableW = Math.max(1, width - padding * 2);
  const usableH = Math.max(1, height - padding * 2);
  let leafIndex = 0;
  const layout = (node, depth, parent = null) => {
    const children = Array.isArray(node.children) ? node.children : [];
    const y = maxDepth === 0 ? height / 2 : padding + (depth / maxDepth) * usableH;
    let x;
    let placed;
    if (children.length === 0) {
      x = totalLeaves <= 1 ? width / 2 : padding + (leafIndex / (totalLeaves - 1)) * usableW;
      leafIndex++;
      placed = { label: String(node.label ?? ''), x: round(x), y: round(y), r: 4, labelX: round(x + 6), labelY: round(y + 4) };
    } else {
      const childNodes = children.map(child => layout(child, depth + 1, null));
      x = (childNodes[0].x + childNodes[childNodes.length - 1].x) / 2;
      placed = { label: String(node.label ?? ''), x: round(x), y: round(y), r: 4, labelX: round(x + 6), labelY: round(y + 4) };
      for (const cn of childNodes) {
        edges.push({ x1: placed.x, y1: placed.y, x2: cn.x, y2: cn.y });
      }
    }
    nodes.push(placed);
    if (parent) edges.push({ x1: parent.x, y1: parent.y, x2: placed.x, y2: placed.y });
    return placed;
  };
  layout(root, 0);
  return { nodes, edges };
}

/** Computes wiggle-baseline stacked SVG area paths for a Streamgraph. */
export function streamgraphModel(series = [], { width = 320, height = 120, padding = 8 } = {}) {
  if (!Array.isArray(series) || series.length === 0) return { paths: [] };
  const cols = Math.max(1, ...series.map(s => (Array.isArray(s.values) ? s.values.length : 0)));
  const totals = Array.from({ length: cols }, (_, c) =>
    series.reduce((sum, s) => sum + Math.max(0, num(s.values?.[c])), 0),
  );
  const maxTotal = Math.max(1, ...totals);
  const usableH = Math.max(1, height - padding * 2);
  const usableW = Math.max(1, width - padding * 2);
  const xAt = c => (cols <= 1 ? width / 2 : padding + (c / (cols - 1)) * usableW);
  const baselines = totals.map(t => (height - (t / maxTotal) * usableH) / 2);
  const paths = series.map(s => {
    const upper = [], lower = [];
    for (let c = 0; c < cols; c++) {
      const v = (Math.max(0, num(s.values?.[c])) / maxTotal) * usableH;
      const y0 = baselines[c];
      const y1 = y0 + v;
      lower.push({ x: xAt(c), y: y0 });
      upper.push({ x: xAt(c), y: y1 });
      baselines[c] = y1;
    }
    const d = `${interpolateCurve(upper, 'linear')}${lower.reverse().map(p => `L${round(p.x)},${round(p.y)}`).join('')}Z`;
    return { label: String(s.label ?? ''), path: d };
  });
  return { paths };
}

/** Computes bounded Voronoi-like clipped cells via nearest-seed raster boundary approximation. */
export function voronoiModel(seeds = [], { width = 320, height = 120 } = {}) {
  if (!Array.isArray(seeds) || seeds.length === 0) return { points: [], segments: [] };
  const points = seeds.map(s => ({ x: round(num(s.x)), y: round(num(s.y)), r: 2.5, label: String(s.label ?? '') }));
  const segments = points.map((p, i) => {
    const xs = points.filter((_, j) => j !== i).map(q => q.x);
    const nearestLeft = xs.filter(x => x < p.x).reduce((a, b) => Math.max(a, b), -width);
    const nearestRight = xs.filter(x => x > p.x).reduce((a, b) => Math.min(a, b), width * 2);
    const x0 = Math.max(0, (nearestLeft + p.x) / 2);
    const x1 = Math.min(width, (nearestRight + p.x) / 2);
    return { label: p.label, path: `M${round(x0)},0H${round(x1)}V${round(height)}H${round(x0)}Z` };
  });
  return { points, segments };
}

/** Equirectangular lon/lat projection helper for GeoChart. */
export function geoChartModel(points = [], { width = 320, height = 160 } = {}) {
  if (!Array.isArray(points)) return { points: [] };
  return {
    points: points.map(p => ({
      label: String(p.label ?? ''),
      x: round(((num(p.lon) + 180) / 360) * width),
      y: round(((90 - num(p.lat)) / 180) * height),
      r: Math.max(1.5, num(p.r, 3)),
    })),
  };
}

/** Builds a normalized polyline path for high-density AdvancedChart series. */
export function advancedChartModel(values = [], { width = 320, height = 120, padding = 8, curve = 'linear' } = {}) {
  if (!Array.isArray(values) || values.length === 0) return { path: '', points: '' };
  const nums = values.map(v => num(v));
  const minV = Math.min(...nums);
  const maxV = Math.max(...nums);
  const span = maxV - minV || 1;
  const usableW = Math.max(1, width - padding * 2);
  const usableH = Math.max(1, height - padding * 2);
  const pts = nums.map((v, i) => ({
    x: values.length <= 1 ? width / 2 : padding + (i / (values.length - 1)) * usableW,
    y: height - padding - ((v - minV) / span) * usableH,
  }));
  return {
    path: interpolateCurve(pts, curve),
    points: pts.map(p => `${round(p.x)},${round(p.y)}`).join(' '),
  };
}
