import assert from 'node:assert/strict';
import http from 'node:http';
import { readFile } from 'node:fs/promises';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { chromium } from 'playwright';

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const assetsDir = path.resolve(__dirname, '../../assets');

const [appCSS, controlsCSS, patternsCSS, patternsJS] = await Promise.all([
  readFile(path.join(assetsDir, 'app.css'), 'utf8'),
  readFile(path.join(assetsDir, 'ely-controls.css'), 'utf8'),
  readFile(path.join(assetsDir, 'ely-patterns.css'), 'utf8'),
  readFile(path.join(assetsDir, 'ely-patterns.js'), 'utf8'),
]);

const mainHTML = `<!doctype html>
<html lang="en">
<head>
  <meta charset="utf-8">
  <link rel="stylesheet" href="/assets/app.css">
  <link rel="stylesheet" href="/assets/ely-controls.css">
  <link rel="stylesheet" href="/assets/ely-patterns.css">
</head>
<body style="padding:24px;background:var(--surface,#fff);color:var(--color-ink,#181613)">
  <aside style="width:240px;padding:12px;border:1px solid var(--color-line,#e1dfdd);border-radius:10px">
    <nav id="ws-nav" class="ui-nav-tree" aria-label="Workspace">
      <ul class="ui-nav-tree__list">
        <li class="ui-nav-tree__item"><a class="ui-nav-tree__link" href="#inbox"><span>Inbox</span><small class="ui-muted">3</small></a></li>
      </ul>
      <details id="grp-panels" class="ui-nav-tree__group" open>
        <summary>
          <span id="grp-panels-label" class="ui-nav-tree__summary-label">Panels</span>
          <span class="ui-nav-tree__summary-meta">
            <span id="grp-panels-count" class="ui-muted">4</span>
            <span class="ui-nav-tree__actions">
              <button id="btn-new-folder" type="button" data-slot="button" data-variant="ghost" data-size="icon-xs" aria-label="New folder">+</button>
            </span>
          </span>
        </summary>
        <div class="ui-nav-tree__subgroups">
          <details id="sub-sales" class="ui-nav-tree__subgroup" open>
            <summary>
              <span id="sub-sales-label" class="ui-nav-tree__summary-label">Sales &amp; Enterprise Pipeline Folder With Long Title</span>
              <span class="ui-nav-tree__summary-meta">
                <span id="sub-sales-count" class="ui-muted">2</span>
                <span class="ui-nav-tree__actions">
                  <button id="btn-share-sales" type="button" data-slot="button" data-variant="ghost" data-size="icon-xs" aria-label="Share folder">↗</button>
                  <button id="btn-menu-sales" type="button" popovertarget="sales-popover" data-slot="button" data-variant="ghost" data-size="icon-xs" aria-label="Folder menu">⋯</button>
                </span>
              </span>
            </summary>
            <ul class="ui-nav-tree__list">
              <li class="ui-nav-tree__item"><a id="item-pipeline" class="ui-nav-tree__link" href="#pipeline" aria-current="page"><span>Pipeline Panel</span></a></li>
              <li class="ui-nav-tree__item"><a class="ui-nav-tree__link" href="#forecast"><span>Q4 Forecast</span></a></li>
            </ul>
          </details>
          <details id="sub-archive" class="ui-nav-tree__subgroup">
            <summary>
              <span id="sub-archive-label" class="ui-nav-tree__summary-label">Archive Folder</span>
              <span class="ui-nav-tree__summary-meta"><span class="ui-muted">1</span></span>
            </summary>
            <ul class="ui-nav-tree__list">
              <li class="ui-nav-tree__item"><a class="ui-nav-tree__link" href="#old"><span>2025 Review</span></a></li>
            </ul>
          </details>
        </div>
        <ul class="ui-nav-tree__list">
          <li class="ui-nav-tree__item"><a id="item-overview" class="ui-nav-tree__link" href="#overview"><span>Overview</span></a></li>
        </ul>
      </details>
      <details id="grp-data" class="ui-nav-tree__group" open>
        <summary>
          <span class="ui-nav-tree__summary-label">Data</span>
          <span class="ui-nav-tree__summary-meta">
            <span class="ui-muted">2</span>
            <span class="ui-nav-tree__actions">
              <button id="btn-new-data-folder" type="button" data-slot="button" data-variant="ghost" data-size="icon-xs" aria-label="New data folder">+</button>
            </span>
          </span>
        </summary>
        <div class="ui-nav-tree__subgroups">
          <details id="sub-finance" class="ui-nav-tree__subgroup" open>
            <summary>
              <span class="ui-nav-tree__summary-label">Finance Folder</span>
              <span class="ui-nav-tree__summary-meta"><span class="ui-muted">1</span></span>
            </summary>
            <ul class="ui-nav-tree__list">
              <li class="ui-nav-tree__item"><a class="ui-nav-tree__link" href="#invoices"><span>Invoices</span></a></li>
            </ul>
          </details>
        </div>
      </details>
    </nav>
    <div id="sales-popover" popover style="padding:8px;border:1px solid #ccc;background:#fff">Folder options</div>
  </aside>
  <script>
    window.__clicks = [];
    document.getElementById('btn-new-folder').addEventListener('click', () => window.__clicks.push('new-folder'));
    document.getElementById('btn-share-sales').addEventListener('click', () => window.__clicks.push('share-sales'));
  </script>
  <script src="/assets/ely-patterns.js"></script>
</body>
</html>`;

const server = http.createServer((req, res) => {
  if (req.url === '/assets/app.css') {
    res.writeHead(200, { 'Content-Type': 'text/css; charset=utf-8' });
    return res.end(appCSS);
  }
  if (req.url === '/assets/ely-controls.css') {
    res.writeHead(200, { 'Content-Type': 'text/css; charset=utf-8' });
    return res.end(controlsCSS);
  }
  if (req.url === '/assets/ely-patterns.css') {
    res.writeHead(200, { 'Content-Type': 'text/css; charset=utf-8' });
    return res.end(patternsCSS);
  }
  if (req.url === '/assets/ely-patterns.js') {
    res.writeHead(200, { 'Content-Type': 'application/javascript; charset=utf-8' });
    return res.end(patternsJS);
  }
  res.writeHead(200, { 'Content-Type': 'text/html; charset=utf-8' });
  res.end(mainHTML);
});

await new Promise((resolve) => server.listen(0, '127.0.0.1', resolve));
const port = server.address().port;
const browser = await chromium.launch({
  ...(process.env.PLAYWRIGHT_CHROMIUM_EXECUTABLE_PATH ? { executablePath: process.env.PLAYWRIGHT_CHROMIUM_EXECUTABLE_PATH } : {}),
});
try {
  const page = await browser.newPage({ viewport: { width: 420, height: 640 } });
  await page.goto(`http://127.0.0.1:${port}/`, { waitUntil: 'networkidle' });

  if (process.env.SCREENSHOT_PATH) {
    await page.locator('aside').screenshot({ path: process.env.SCREENSHOT_PATH });
  }

  // 1. Visual hierarchy: nested subgroup indents cleanly with left border rail and zero overflow
  const geom = await page.evaluate(() => {
    const nav = document.getElementById('ws-nav');
    const grp = document.getElementById('grp-panels');
    const sub = document.getElementById('sub-sales');
    const subLabel = document.getElementById('sub-sales-label');
    const subCount = document.getElementById('sub-sales-count');
    const shareBtn = document.getElementById('btn-share-sales');
    const item = document.getElementById('item-pipeline');
    const subStyle = getComputedStyle(sub);
    return {
      navOverflow: nav.scrollWidth - nav.clientWidth,
      grpLeft: grp.getBoundingClientRect().left,
      subLeft: sub.getBoundingClientRect().left,
      itemLeft: item.getBoundingClientRect().left,
      borderLeftWidth: subStyle.borderLeftWidth,
      labelTruncated: subLabel.scrollWidth > subLabel.clientWidth,
      countInsideNav: subCount.getBoundingClientRect().right <= nav.getBoundingClientRect().right + 1,
      actionInsideNav: shareBtn.getBoundingClientRect().right <= nav.getBoundingClientRect().right + 1,
      actionRightOfLabel: shareBtn.getBoundingClientRect().left >= subLabel.getBoundingClientRect().right - 1,
    };
  });
  assert.equal(geom.navOverflow, 0, `expected zero horizontal overflow, got ${geom.navOverflow}`);
  assert.ok(geom.subLeft > geom.grpLeft + 4, `expected subgroup indented from group: ${JSON.stringify(geom)}`);
  assert.ok(geom.itemLeft > geom.subLeft, `expected subgroup item indented inside subgroup: ${JSON.stringify(geom)}`);
  assert.equal(geom.borderLeftWidth, '1px', `expected 1px left border rail on subgroup, got ${geom.borderLeftWidth}`);
  assert.ok(geom.labelTruncated, 'expected long subgroup label to truncate with ellipsis');
  assert.ok(geom.countInsideNav, 'expected subgroup count to stay inside nav bounds');
  assert.ok(geom.actionInsideNav, 'expected subgroup action button to stay inside nav bounds');
  assert.ok(geom.actionRightOfLabel, 'expected subgroup action button to sit right of label without overlap');

  // 2. Clicking header action button fires its click handler without toggling parent <details>
  await page.click('#btn-new-folder');
  assert.equal(await page.evaluate(() => document.getElementById('grp-panels').open), true, 'clicking group action must not collapse group');
  assert.deepEqual(await page.evaluate(() => window.__clicks), ['new-folder']);

  // 3. Clicking subgroup action button fires its click handler without toggling subgroup or parent <details>
  await page.click('#btn-share-sales');
  assert.equal(await page.evaluate(() => document.getElementById('sub-sales').open), true, 'clicking subgroup action must not collapse subgroup');
  assert.equal(await page.evaluate(() => document.getElementById('grp-panels').open), true, 'clicking subgroup action must not collapse parent group');
  assert.deepEqual(await page.evaluate(() => window.__clicks), ['new-folder', 'share-sales']);

  // 4. Keyboard activation (Enter) on action button fires click without toggling <details>
  await page.focus('#btn-share-sales');
  await page.keyboard.press('Enter');
  assert.equal(await page.evaluate(() => document.getElementById('sub-sales').open), true, 'keyboard activating action button must not toggle subgroup');
  assert.deepEqual(await page.evaluate(() => window.__clicks), ['new-folder', 'share-sales', 'share-sales']);

  // 5. Clicking popovertarget button inside .ui-nav-tree__actions opens popover without toggling <details>
  await page.click('#btn-menu-sales');
  const popState = await page.evaluate(() => ({
    subOpen: document.getElementById('sub-sales').open,
    popOpen: document.getElementById('sales-popover').matches(':popover-open'),
  }));
  assert.equal(popState.subOpen, true, 'popover trigger inside summary actions must not toggle subgroup');
  assert.equal(popState.popOpen, true, 'popover trigger inside summary actions must still open popover');
  await page.keyboard.press('Escape');

  // 6. Clicking summary label itself toggles <details> normally
  await page.click('#sub-archive-label');
  assert.equal(await page.evaluate(() => document.getElementById('sub-archive').open), true, 'clicking collapsed subgroup label must open it');
  await page.click('#sub-sales-label');
  assert.equal(await page.evaluate(() => document.getElementById('sub-sales').open), false, 'clicking open subgroup label must collapse it');
  await page.click('#grp-panels-label');
  assert.equal(await page.evaluate(() => document.getElementById('grp-panels').open), false, 'clicking open group label must collapse it');

  console.log('issue-213 nav-tree browser test passed');
} finally {
  await browser.close();
  server.close();
}
