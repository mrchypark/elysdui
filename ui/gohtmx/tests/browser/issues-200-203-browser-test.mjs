import assert from 'node:assert/strict';
import http from 'node:http';
import { readFile } from 'node:fs/promises';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { chromium } from 'playwright';

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const assetsDir = path.resolve(__dirname, '../../assets');

const [appCSS, controlsCSS, patternsCSS] = await Promise.all([
  readFile(path.join(assetsDir, 'app.css'), 'utf8'),
  readFile(path.join(assetsDir, 'ely-controls.css'), 'utf8'),
  readFile(path.join(assetsDir, 'ely-patterns.css'), 'utf8'),
]);

const mainHTML = `<!doctype html>
<html lang="en">
<head>
  <meta charset="utf-8">
  <link rel="stylesheet" href="/assets/app.css">
  <link rel="stylesheet" href="/assets/ely-controls.css">
  <link rel="stylesheet" href="/assets/ely-patterns.css">
</head>
<body style="padding:24px;display:grid;gap:24px">
  <!-- #200: button alignment in horizontal flex rows, vertical stacks, grids, signature-pad, drawer footer, and Tailwind utilities -->
  <div id="row-center" style="display:flex;align-items:center;gap:8px;height:64px">
    <span id="row-center-label">Filter</span>
    <button id="row-center-btn" type="button" data-slot="button" data-variant="outline">Apply</button>
  </div>
  <div id="row-end" style="display:flex;align-items:flex-end;gap:8px;height:64px">
    <div style="display:grid;gap:4px">
      <label for="row-end-input">Search</label>
      <input id="row-end-input" type="text" data-slot="input" placeholder="Query">
    </div>
    <button id="row-end-btn" type="button" data-slot="button">Submit</button>
  </div>
  <div id="vert-stack" class="ui-stack" style="width:400px">
    <button id="vert-stack-btn" type="button" data-slot="button">Save</button>
    <button id="vert-stack-end-btn" type="button" data-slot="button" class="self-end">Align Right</button>
  </div>
  <form id="grid-form" style="display:grid;gap:8px;width:400px">
    <input type="text" data-slot="input" placeholder="Name">
    <button id="grid-form-btn" type="button" data-slot="button">Send</button>
  </form>
  <div id="sig-pad" data-ui-component="signature-pad" style="width:320px">
    <button id="sig-clear-btn" type="button" data-slot="button" data-ui-signature-clear>Clear</button>
  </div>
  <footer id="drawer-footer" class="ui-drawer__footer" style="width:400px">
    <div style="line-height:1.4">Line 1<br>Line 2<br>Line 3</div>
    <button id="drawer-footer-btn" type="button" data-slot="button">Done</button>
  </footer>

  <!-- #201: nav-tree long link & static item ellipsis with depth + trailing action -->
  <nav class="ui-nav-tree" style="width:180px">
    <ul class="ui-nav-tree__list">
      <li class="ui-nav-tree__item" data-depth="1" style="--ui-nav-depth:1">
        <a id="nav-link" class="ui-nav-tree__link" href="#long">
          <span id="nav-link-span">Extremely Long Navigation Sidebar Item Title That Must Ellipsize</span>
          <small id="nav-link-count" class="ui-muted">42</small>
        </a>
        <div class="ui-nav-tree__trailing"><button type="button" data-slot="button" data-size="icon-xs">⋯</button></div>
      </li>
      <li class="ui-nav-tree__item">
        <span id="nav-static" class="ui-nav-tree__link" aria-current="page">
          <span id="nav-static-span">Extremely Long Static Sidebar Item Title That Must Also Ellipsize</span>
          <small id="nav-static-count" class="ui-muted">9</small>
        </span>
      </li>
    </ul>
  </nav>

  <!-- #202: empty-state vertical spacing and centered CTA -->
  <section id="empty-box" class="ui-empty" style="width:420px">
    <h3 id="empty-title">No deployments yet</h3>
    <p id="empty-desc">Create your first deployment to view live telemetry.</p>
    <button id="empty-cta" type="button" data-slot="button">Create deployment</button>
  </section>

  <!-- #203: auto-width single-line select ellipsis & multi-word table/data-table button nowrap (excluding subrow) -->
  <div id="select-wrap" style="width:180px">
    <select id="long-select" data-slot="select" style="width:auto">
      <option selected>An extraordinarily verbose option label that would otherwise overflow 180px or wrap past 28px</option>
    </select>
  </div>

  <div style="width:360px">
    <table class="ui-table">
      <thead><tr><th>Description</th><th>Action</th></tr></thead>
      <tbody>
        <tr>
          <td>A very wide description column containing plenty of content that tries to squeeze sibling columns</td>
          <td><button id="table-action-btn" type="button" data-slot="button" data-variant="outline" data-size="sm">Approve request</button></td>
        </tr>
        <tr class="ui-table-subrow">
          <td colspan="2"><button id="subrow-btn" type="button" data-slot="button" data-variant="outline" data-size="sm">Subrow button</button></td>
        </tr>
      </tbody>
    </table>
  </div>

  <section class="ui-data-table" style="width:360px">
    <table>
      <tbody>
        <tr>
          <td>Compact data-table wide sibling column that squeezes the action column</td>
          <td><button id="dt-action-btn" type="button" data-slot="button" data-variant="outline" data-size="sm">Run audit</button></td>
        </tr>
      </tbody>
    </table>
  </section>
</body>
</html>`;

const routes = new Map([
  ['/assets/app.css', ['text/css', appCSS]],
  ['/assets/ely-controls.css', ['text/css', controlsCSS]],
  ['/assets/ely-patterns.css', ['text/css', patternsCSS]],
]);

const server = http.createServer((req, res) => {
  if (routes.has(req.url)) {
    const [ct, body] = routes.get(req.url);
    res.writeHead(200, { 'Content-Type': `${ct}; charset=utf-8` });
    res.end(body);
    return;
  }
  res.writeHead(200, { 'Content-Type': 'text/html; charset=utf-8' });
  res.end(mainHTML);
});

await new Promise((resolve) => server.listen(0, '127.0.0.1', resolve));
const baseURL = `http://127.0.0.1:${server.address().port}`;
const browser = await chromium.launch({
  ...(process.env.PLAYWRIGHT_CHROMIUM_EXECUTABLE_PATH ? { executablePath: process.env.PLAYWRIGHT_CHROMIUM_EXECUTABLE_PATH } : {}),
});

try {
  const ctx = await browser.newContext({ viewport: { width: 1280, height: 1000 } });
  const page = await ctx.newPage();
  await page.goto(baseURL);

  const metrics = await page.evaluate(() => {
    const r = (id) => document.getElementById(id).getBoundingClientRect();
    const s = (id) => getComputedStyle(document.getElementById(id));
    const navSpan = document.getElementById('nav-link-span');
    const staticSpan = document.getElementById('nav-static-span');
    return {
      // #200
      rowCenterRect: r('row-center'),
      rowCenterBtn: r('row-center-btn'),
      rowEndInput: r('row-end-input'),
      rowEndBtn: r('row-end-btn'),
      vertStackRect: r('vert-stack'),
      vertStackBtnW: r('vert-stack-btn').width,
      vertStackEndBtn: r('vert-stack-end-btn'),
      gridFormBtnW: r('grid-form-btn').width,
      sigPadRect: r('sig-pad'),
      sigClearBtn: r('sig-clear-btn'),
      drawerFooterBtnH: r('drawer-footer-btn').height,
      // #201
      navLinkOverflow: s('nav-link-span').overflowX,
      navLinkEllipsis: s('nav-link-span').textOverflow,
      navLinkScrollW: navSpan.scrollWidth,
      navLinkClientW: navSpan.clientWidth,
      navCountRight: r('nav-link-count').right,
      navLinkRight: r('nav-link').right,
      staticEllipsis: s('nav-static-span').textOverflow,
      staticScrollW: staticSpan.scrollWidth,
      staticClientW: staticSpan.clientWidth,
      // #202
      emptyTitleBottom: r('empty-title').bottom,
      emptyDescTop: r('empty-desc').top,
      emptyDescBottom: r('empty-desc').bottom,
      emptyCtaTop: r('empty-cta').top,
      emptyBoxRect: r('empty-box'),
      emptyCtaRect: r('empty-cta'),
      // #203
      selectW: r('long-select').width,
      selectH: r('long-select').height,
      selectWS: s('long-select').whiteSpace,
      selectEllipsis: s('long-select').textOverflow,
      tableBtnH: r('table-action-btn').height,
      tableBtnWS: s('table-action-btn').whiteSpace,
      subrowBtnWS: s('subrow-btn').whiteSpace,
      dtBtnH: r('dt-action-btn').height,
      dtBtnWS: s('dt-action-btn').whiteSpace,
    };
  });

  // #200: horizontal flex center & flex-end, vertical stack intrinsic width + Tailwind self-end, grid form intrinsic width, signature-pad right-aligned clear, drawer footer non-stretched height
  const rowCenterMid = (metrics.rowCenterRect.top + metrics.rowCenterRect.bottom) / 2;
  const btnCenterMid = (metrics.rowCenterBtn.top + metrics.rowCenterBtn.bottom) / 2;
  assert.ok(Math.abs(rowCenterMid - btnCenterMid) <= 2, `button should center vertically in flex row (rowMid=${rowCenterMid}, btnMid=${btnCenterMid})`);
  assert.ok(Math.abs(metrics.rowEndInput.bottom - metrics.rowEndBtn.bottom) <= 2, `button should bottom-align with input in flex-end row (input=${metrics.rowEndInput.bottom}, btn=${metrics.rowEndBtn.bottom})`);
  assert.ok(metrics.vertStackBtnW < 200, `button inside vertical .ui-stack must not stretch to 400px, got ${metrics.vertStackBtnW}px`);
  assert.ok(Math.abs(metrics.vertStackEndBtn.right - metrics.vertStackRect.right) <= 2, `Tailwind self-end must override @layer components default inside .ui-stack`);
  assert.ok(metrics.gridFormBtnW < 200, `button inside CSS Grid form must keep intrinsic width via justify-self:start, got ${metrics.gridFormBtnW}px`);
  assert.ok(Math.abs(metrics.sigClearBtn.right - metrics.sigPadRect.right) <= 2, `standalone signature-pad clear button must stay right-aligned (sigRight=${metrics.sigPadRect.right}, btnRight=${metrics.sigClearBtn.right})`);
  assert.ok(metrics.drawerFooterBtnH <= 32, `drawer footer button must not stretch vertically alongside multi-line sibling, got ${metrics.drawerFooterBtnH}px`);

  // #201: nav-tree ellipsis inside flex link & static span, count remains visible
  assert.equal(metrics.navLinkOverflow, 'hidden');
  assert.equal(metrics.navLinkEllipsis, 'ellipsis');
  assert.ok(metrics.navLinkScrollW > metrics.navLinkClientW, 'nav-link span should truncate overflowing text');
  assert.ok(metrics.navCountRight <= metrics.navLinkRight + 1, 'nav-link count badge must stay inside link bounds');
  assert.equal(metrics.staticEllipsis, 'ellipsis');
  assert.ok(metrics.staticScrollW > metrics.staticClientW, 'nav-static span should truncate overflowing text');

  // #202: empty-state vertical spacing and centering
  assert.ok(metrics.emptyDescTop - metrics.emptyTitleBottom >= 10, `expected >=10px gap between title and description, got ${metrics.emptyDescTop - metrics.emptyTitleBottom}`);
  assert.ok(metrics.emptyCtaTop - metrics.emptyDescBottom >= 10, `expected >=10px gap between description and CTA, got ${metrics.emptyCtaTop - metrics.emptyDescBottom}`);
  const boxCenterX = (metrics.emptyBoxRect.left + metrics.emptyBoxRect.right) / 2;
  const ctaCenterX = (metrics.emptyCtaRect.left + metrics.emptyCtaRect.right) / 2;
  assert.ok(Math.abs(boxCenterX - ctaCenterX) <= 2, `empty-state CTA should be centered (box=${boxCenterX}, cta=${ctaCenterX})`);

  // #203: auto-width select constrained to container + single-line ellipsis; multi-word table & data-table buttons nowrap (excluding subrow)
  assert.ok(metrics.selectW <= 181, `auto-width select must stay within 180px container via max-inline-size:100%, got ${metrics.selectW}px`);
  assert.ok(metrics.selectH <= 32, `single-line select must not wrap past ~28px, got ${metrics.selectH}px`);
  assert.equal(metrics.selectWS, 'nowrap');
  assert.equal(metrics.selectEllipsis, 'ellipsis');
  assert.equal(metrics.tableBtnWS, 'nowrap');
  assert.ok(metrics.tableBtnH <= 32, `multi-word table action button must stay single-line, got ${metrics.tableBtnH}px`);
  assert.equal(metrics.subrowBtnWS, 'normal', 'subrow button should retain normal wrapping');
  assert.equal(metrics.dtBtnWS, 'nowrap');
  assert.ok(metrics.dtBtnH <= 32, `multi-word data-table action button must stay single-line, got ${metrics.dtBtnH}px`);

  await ctx.close();
  console.log('PASS issues-200-203-browser-test: all #200-#203 browser assertions passed');
} finally {
  await browser.close();
  server.close();
}
