import assert from 'node:assert/strict';
import http from 'node:http';
import { readFile } from 'node:fs/promises';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { chromium } from 'playwright';

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const assetsDir = path.resolve(__dirname, '../../assets');

const [appCSS, controlsCSS, patternsCSS, apiCSS, commCSS] = await Promise.all([
  readFile(path.join(assetsDir, 'app.css'), 'utf8'),
  readFile(path.join(assetsDir, 'ely-controls.css'), 'utf8'),
  readFile(path.join(assetsDir, 'ely-patterns.css'), 'utf8'),
  readFile(path.join(assetsDir, 'ely-api.css'), 'utf8'),
  readFile(path.join(assetsDir, 'ely-api-communication.css'), 'utf8'),
]);

const htmlDoc = (themeAttr = '') => `<!doctype html>
<html lang="en" ${themeAttr}>
<head>
  <meta charset="utf-8">
  <link rel="stylesheet" href="/assets/app.css">
  <link rel="stylesheet" href="/assets/ely-controls.css">
  <link rel="stylesheet" href="/assets/ely-patterns.css">
  <link rel="stylesheet" href="/assets/ely-api.css">
  <link rel="stylesheet" href="/assets/ely-api-communication.css">
  <style>:root{--font-sans:'TestBrandSans', sans-serif;--font-mono:'TestBrandMono', monospace;}</style>
</head>
<body>
  <div id="page-narrow" class="ui-page" data-width="narrow">
    <header id="page-header" class="ui-page-header">
      <div class="ui-page-header__row">
        <div class="ui-page-header__heading"><div class="ui-page-header__title-row"><h1 class="ui-page-header__title">Settings</h1></div></div>
        <div class="ui-page-header__actions"><button type="button" data-slot="button">Save</button></div>
      </div>
    </header>
    <form id="filter-bar" class="ui-filter-bar" role="search">
      <div class="ui-filter-bar__controls">
        <input id="filter-input" type="search" data-slot="input" placeholder="Search">
        <select id="filter-select" data-slot="select"><option>All</option><option>Active</option></select>
      </div>
      <div class="ui-filter-bar__actions"><button type="submit" data-slot="button">Filter</button></div>
    </form>
    <div id="form-grid" class="ui-form-grid" data-columns="2" data-layout="inline-label">
      <div class="ui-field">
        <label>A</label>
        <input type="text" data-slot="input">
        <p id="inline-desc" data-slot="field-description">Helper text</p>
      </div>
      <div class="ui-form-field"><label>B</label><input type="text" data-slot="input"></div>
    </div>
  </div>
  <div id="page-standard" class="ui-page" data-width="standard"></div>
  <div id="page-wide" class="ui-page" data-width="wide"></div>

  <table id="ghost-table" class="ui-table" data-ghost-highlight="true">
    <thead><tr><th>Col1</th><th>Col2</th></tr></thead>
    <tbody>
      <tr id="row-plain"><td>Unchanged</td><td>Plain</td></tr>
      <tr id="row-partial"><td id="cell-update" data-ghost-state="update">Updated</td><td id="cell-unchanged">Same</td></tr>
      <tr id="row-sub" class="ui-table-subrow"><td colspan="2">Approve / Reject</td></tr>
      <tr id="row-insert" data-ghost-row="insert"><td>Inserted</td><td>New</td></tr>
    </tbody>
  </table>

  <section data-ely-family="communication">
    <div id="messenger-member" class="ely-messenger-shell" data-layout="member">
      <aside class="ely-messenger-sidebar">Channels</aside>
      <div class="ely-messenger-main">
        <header id="chat-toolbar" class="ely-chat-toolbar"><span>#general</span></header>
        <div id="mention-listbox" class="ely-mention-listbox" role="listbox">
          <button type="button" class="ely-mention-option" aria-selected="true">@alice</button>
        </div>
        <div id="chat-dock" class="ely-chat-compose-dock">
          <div id="reply-banner" class="ely-chat-reply-banner">Replying to @alice</div>
        </div>
      </div>
    </div>
    <div id="mention-popover" class="ely-mention-popover">Profile</div>
  </section>
</body>
</html>`;

const routes = new Map([
  ['/assets/app.css', appCSS],
  ['/assets/ely-controls.css', controlsCSS],
  ['/assets/ely-patterns.css', patternsCSS],
  ['/assets/ely-api.css', apiCSS],
  ['/assets/ely-api-communication.css', commCSS],
]);

let currentHTML = htmlDoc();
const server = http.createServer((req, res) => {
  if (routes.has(req.url)) {
    res.writeHead(200, { 'Content-Type': 'text/css; charset=utf-8' });
    res.end(routes.get(req.url));
    return;
  }
  res.writeHead(200, { 'Content-Type': 'text/html; charset=utf-8' });
  res.end(currentHTML);
});

await new Promise((resolve) => server.listen(0, '127.0.0.1', resolve));
const baseURL = `http://127.0.0.1:${server.address().port}`;
const browser = await chromium.launch({
  ...(process.env.PLAYWRIGHT_CHROMIUM_EXECUTABLE_PATH ? { executablePath: process.env.PLAYWRIGHT_CHROMIUM_EXECUTABLE_PATH } : {}),
});

try {
  // Desktop 1280px light mode
  const ctx = await browser.newContext({ colorScheme: 'light', viewport: { width: 1280, height: 900 } });
  const page = await ctx.newPage();
  await page.goto(baseURL);

  const desktop = await page.evaluate(() => ({
    bodyFont: getComputedStyle(document.body).fontFamily,
    narrowMax: getComputedStyle(document.getElementById('page-narrow')).maxInlineSize,
    standardMax: getComputedStyle(document.getElementById('page-standard')).maxInlineSize,
    wideMax: getComputedStyle(document.getElementById('page-wide')).maxInlineSize,
    filterBarW: document.getElementById('filter-bar').getBoundingClientRect().width,
    filterSelectW: document.getElementById('filter-select').getBoundingClientRect().width,
    formCols: getComputedStyle(document.getElementById('form-grid')).gridTemplateColumns.split(' ').length,
    inlineDescCol: getComputedStyle(document.getElementById('inline-desc')).gridColumnStart,
    plainRowOpacity: Number(getComputedStyle(document.getElementById('row-plain')).opacity),
    updateCellOpacity: Number(getComputedStyle(document.getElementById('cell-update')).opacity),
    unchangedCellOpacity: Number(getComputedStyle(document.getElementById('cell-unchanged')).opacity),
    subrowOpacity: Number(getComputedStyle(document.getElementById('row-sub')).opacity),
    insertRowOpacity: Number(getComputedStyle(document.getElementById('row-insert')).opacity),
    memberCols: getComputedStyle(document.getElementById('messenger-member')).gridTemplateColumns.split(' ').length,
    memberOverflow: getComputedStyle(document.getElementById('messenger-member')).overflow,
    toolbarPosition: getComputedStyle(document.getElementById('chat-toolbar')).position,
    listboxShadow: getComputedStyle(document.getElementById('mention-listbox')).boxShadow,
    popoverShadow: getComputedStyle(document.getElementById('mention-popover')).boxShadow,
  }));

  assert.match(desktop.bodyFont, /TestBrandSans/);
  assert.equal(desktop.narrowMax, '840px');
  assert.equal(desktop.standardMax, '1080px');
  assert.equal(desktop.wideMax, '100%');
  assert.ok(desktop.filterSelectW < desktop.filterBarW * 0.5, `select should not stretch full width on desktop: ${desktop.filterSelectW} vs ${desktop.filterBarW}`);
  assert.equal(desktop.formCols, 2);
  assert.equal(desktop.inlineDescCol, '2');
  assert.equal(desktop.plainRowOpacity, 0.38);
  assert.equal(desktop.updateCellOpacity, 1);
  assert.equal(desktop.unchangedCellOpacity, 0.38);
  assert.equal(desktop.subrowOpacity, 1);
  assert.equal(desktop.insertRowOpacity, 1);
  assert.equal(desktop.memberCols, 2);
  assert.equal(desktop.memberOverflow, 'clip');
  assert.equal(desktop.toolbarPosition, 'sticky');
  assert.notEqual(desktop.listboxShadow, 'none');
  assert.notEqual(desktop.popoverShadow, 'none');

  // Mobile 640px (< 48rem): form-grid, inline-label desc, and member messenger shell collapse to 1 column
  await page.setViewportSize({ width: 640, height: 900 });
  const mobile = await page.evaluate(() => ({
    formCols: getComputedStyle(document.getElementById('form-grid')).gridTemplateColumns.split(' ').length,
    inlineDescCol: getComputedStyle(document.getElementById('inline-desc')).gridColumnStart,
    memberCols: getComputedStyle(document.getElementById('messenger-member')).gridTemplateColumns.split(' ').length,
  }));
  assert.equal(mobile.formCols, 1);
  assert.equal(mobile.inlineDescCol, '1');
  assert.equal(mobile.memberCols, 1);

  await ctx.close();

  // Dark mode context verifies dark token contrast/backgrounds without regressions
  currentHTML = htmlDoc('data-theme="dark"');
  const darkCtx = await browser.newContext({ colorScheme: 'dark', viewport: { width: 1280, height: 900 } });
  const darkPage = await darkCtx.newPage();
  await darkPage.goto(baseURL);
  const dark = await darkPage.evaluate(() => ({
    shellBg: getComputedStyle(document.getElementById('messenger-member')).backgroundColor,
    listboxBg: getComputedStyle(document.getElementById('mention-listbox')).backgroundColor,
    updateCellBg: getComputedStyle(document.getElementById('cell-update')).backgroundColor,
  }));
  assert.notEqual(dark.shellBg, 'rgb(252, 250, 247)');
  assert.notEqual(dark.listboxBg, 'rgb(255, 255, 255)');
  assert.notEqual(dark.updateCellBg, 'rgb(231, 249, 236)');
  await darkCtx.close();

  console.log('PASS patterns-184-187-browser-test: all desktop, mobile & dark-mode layout/ghost/messenger assertions passed');
} finally {
  await browser.close();
  server.close();
}
