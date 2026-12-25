import assert from 'node:assert/strict';
import http from 'node:http';
import { readFile } from 'node:fs/promises';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { chromium } from 'playwright';

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const assetsDir = path.resolve(__dirname, '../../assets');

const [appCSS, controlsCSS, patternsCSS, controlsJS] = await Promise.all([
  readFile(path.join(assetsDir, 'app.css'), 'utf8'),
  readFile(path.join(assetsDir, 'ely-controls.css'), 'utf8'),
  readFile(path.join(assetsDir, 'ely-patterns.css'), 'utf8'),
  readFile(path.join(assetsDir, 'ely-controls.js'), 'utf8'),
]);

const htmlDoc = (themeAttr = '') => `<!doctype html>
<html lang="en" ${themeAttr}>
<head>
  <meta charset="utf-8">
  <link rel="stylesheet" href="/assets/app.css">
  <link rel="stylesheet" href="/assets/ely-controls.css">
  <link rel="stylesheet" href="/assets/ely-patterns.css">
  <script defer src="/assets/ely-controls.js"></script>
</head>
<body style="padding:24px;display:grid;gap:16px">
  <aside id="top-banner" class="ui-banner" data-ui-component="banner" data-tone="warning" role="status">
    <div class="ui-banner__body"><strong class="ui-banner__title">Maintenance</strong><div class="ui-banner__content">Starts soon.</div></div>
    <button id="banner-close" type="button" class="ui-banner__close" data-ui-banner-close aria-label="Close">×</button>
  </aside>

  <div id="btn-group" class="ui-button-group" role="group" data-attached="true">
    <button id="bg-1" type="button" data-slot="button" data-variant="outline">One</button>
    <button id="bg-2" type="button" data-slot="button" data-variant="outline">Two</button>
    <button id="bg-3" type="button" data-slot="button" data-variant="outline">Three</button>
  </div>

  <div id="in-group" class="ui-input-group" data-ui-component="input-group">
    <span class="ui-input-group__addon ui-input-group__addon--start">https://</span>
    <div class="ui-input-group__control"><input id="ig-input" type="text" data-slot="input" value="app"></div>
    <span class="ui-input-group__addon ui-input-group__addon--end">.dev</span>
  </div>

  <div>
    <div id="seg" class="ui-segmented" data-ui-component="segmented-control" data-slot="radio-group" data-variant="segmented" role="radiogroup">
      <label data-slot="radio-item"><input data-slot="radio" type="radio" name="view" value="day" checked><span>Day</span></label>
      <label data-slot="radio-item"><input data-slot="radio" type="radio" name="view" value="week"><span>Week</span></label>
    </div>
  </div>

  <div id="v-btn-group" class="ui-button-group" role="group" data-orientation="vertical" data-attached="true" style="width:200px">
    <button id="vbg-1" type="button" data-slot="button" data-variant="outline">Short</button>
    <button id="vbg-2" type="button" data-slot="button" data-variant="outline">Much Longer Label</button>
  </div>

  <div id="card-group" class="ui-selectable-card-group" data-ui-component="selectable-card-group" role="radiogroup" data-columns="2">
    <label id="card-a" class="ui-selectable-card"><input class="ui-selectable-card__input" type="radio" name="plan" value="a" checked><span class="ui-selectable-card__body"><span class="ui-selectable-card__header"><strong class="ui-selectable-card__title">Starter</strong></span></span></label>
    <label id="card-b" class="ui-selectable-card"><input class="ui-selectable-card__input" type="radio" name="plan" value="b"><span class="ui-selectable-card__body"><span class="ui-selectable-card__header"><strong class="ui-selectable-card__title">Pro</strong></span></span></label>
  </div>

  <button id="open-alert-dlg" type="button" data-slot="button" data-ui-dialog-open="confirm-dlg">Open Confirm</button>

  <span id="spin" class="ui-spinner" role="status" data-size="sm"><span id="spin-ring" class="ui-spinner__ring" aria-hidden="true"></span><span>Loading</span></span>

  <div id="avatars" class="ui-avatar-group" role="group" data-size="sm">
    <span id="av-1" class="ui-avatar">AL</span>
    <span id="av-2" class="ui-avatar">BO</span>
    <span class="ui-avatar ui-avatar-group__overflow">+3</span>
  </div>

  <span id="dot-online" class="ui-status-dot" data-status="online"><span id="dot-mark" class="ui-status-dot__mark" aria-hidden="true"></span><span>Online</span></span>

  <dialog id="confirm-dlg" data-ui-component="alert-dialog" role="alertdialog" aria-modal="true" closedby="closerequest" class="ui-alert-dialog">
    <h2 class="ui-alert-dialog__title">Delete item?</h2>
    <p class="ui-alert-dialog__desc">Cannot be undone.</p>
    <footer class="ui-alert-dialog__footer">
      <form method="dialog"><button id="dlg-cancel" type="submit" data-slot="button" data-variant="outline">Cancel</button></form>
      <button type="button" data-slot="button" data-variant="destructive">Delete</button>
    </footer>
  </dialog>

  <aside id="bottom-drawer" class="ui-drawer" data-ui-component="drawer" data-mode="overlay" data-side="bottom" role="region" aria-label="Sheet">
    <header class="ui-drawer__header"><h2 class="ui-drawer__title">Bottom Sheet</h2></header>
    <div class="ui-drawer__body"><p>Content</p></div>
  </aside>
</body>
</html>`;

const routes = new Map([
  ['/assets/app.css', ['text/css', appCSS]],
  ['/assets/ely-controls.css', ['text/css', controlsCSS]],
  ['/assets/ely-patterns.css', ['text/css', patternsCSS]],
  ['/assets/ely-controls.js', ['application/javascript', controlsJS]],
]);

let currentHTML = htmlDoc();
const server = http.createServer((req, res) => {
  if (routes.has(req.url)) {
    const [ct, body] = routes.get(req.url);
    res.writeHead(200, { 'Content-Type': `${ct}; charset=utf-8` });
    res.end(body);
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
  const ctx = await browser.newContext({ colorScheme: 'light', viewport: { width: 1280, height: 900 } });
  const page = await ctx.newPage();
  await page.goto(baseURL);

  // Open alert-dialog via trigger button so focus restoration on close is verified
  await page.click('#open-alert-dlg');

  const metrics = await page.evaluate(() => {
    const dlg = document.getElementById('confirm-dlg');
    const sheetEl = document.getElementById('bottom-drawer');
    const sheet = sheetEl.getBoundingClientRect();
    const bannerCloseStyle = getComputedStyle(document.getElementById('banner-close'));
    return {
      dlgOpen: dlg.open,
      bannerCloseBorder: bannerCloseStyle.borderTopWidth,
      bannerCloseBg: bannerCloseStyle.backgroundColor,
      midBtnRadius: getComputedStyle(document.getElementById('bg-2')).borderRadius,
      vbg1W: Math.round(document.getElementById('vbg-1').getBoundingClientRect().width),
      vbg2W: Math.round(document.getElementById('vbg-2').getBoundingClientRect().width),
      inGroupDisplay: getComputedStyle(document.getElementById('in-group')).display,
      inGroupOverflow: getComputedStyle(document.getElementById('in-group')).overflow,
      inGroupInnerBorder: getComputedStyle(document.getElementById('ig-input')).borderTopWidth,
      segDisplay: getComputedStyle(document.getElementById('seg')).display,
      cardCols: getComputedStyle(document.getElementById('card-group')).gridTemplateColumns.split(' ').length,
      cardACheckedBg: getComputedStyle(document.getElementById('card-a')).backgroundColor,
      cardBUncheckedBg: getComputedStyle(document.getElementById('card-b')).backgroundColor,
      spinRingW: document.getElementById('spin-ring').getBoundingClientRect().width,
      av2MarginLeft: parseFloat(getComputedStyle(document.getElementById('av-2')).marginLeft),
      dotColor: getComputedStyle(document.getElementById('dot-mark')).backgroundColor,
      sheetDisplay: getComputedStyle(sheetEl).display,
      sheetBottomGap: Math.abs(window.innerHeight - sheet.bottom),
      sheetWidth: sheet.width,
    };
  });

  assert.equal(metrics.dlgOpen, true);
  assert.equal(metrics.bannerCloseBorder, '0px');
  assert.equal(metrics.bannerCloseBg, 'rgba(0, 0, 0, 0)');
  assert.equal(metrics.midBtnRadius, '0px');
  assert.equal(metrics.vbg1W, metrics.vbg2W);
  assert.equal(metrics.inGroupDisplay, 'flex');
  assert.equal(metrics.inGroupOverflow, 'visible');
  assert.equal(metrics.inGroupInnerBorder, '0px');
  assert.equal(metrics.segDisplay, 'inline-flex');
  assert.equal(metrics.cardCols, 2);
  assert.notEqual(metrics.cardACheckedBg, metrics.cardBUncheckedBg);
  assert.ok(metrics.spinRingW > 0);
  assert.ok(metrics.av2MarginLeft < 0, `avatars should overlap, got marginLeft=${metrics.av2MarginLeft}`);
  assert.notEqual(metrics.dotColor, 'rgba(0, 0, 0, 0)');
  assert.equal(metrics.sheetDisplay, 'flex');
  assert.ok(metrics.sheetBottomGap <= 1, `bottom drawer should pin to bottom, gap=${metrics.sheetBottomGap}`);
  assert.equal(metrics.sheetWidth, 1280);

  // Cancel closes alert-dialog via form method="dialog" AND restores focus to opener
  await page.click('#dlg-cancel');
  assert.equal(await page.evaluate(() => document.getElementById('confirm-dlg').open), false);
  assert.equal(await page.evaluate(() => document.activeElement?.id), 'open-alert-dlg');

  // Dismiss button removes banner AND moves focus away from document.body
  await page.click('#banner-close');
  assert.equal(await page.evaluate(() => document.getElementById('top-banner')), null);
  assert.notEqual(await page.evaluate(() => document.activeElement?.tagName), 'BODY');

  // Mobile 640px collapses selectable-card-group to 1 column
  await page.setViewportSize({ width: 640, height: 900 });
  const mobileCols = await page.evaluate(() => getComputedStyle(document.getElementById('card-group')).gridTemplateColumns.split(' ').length);
  assert.equal(mobileCols, 1);

  await ctx.close();
  // Dark mode context verifies surface/banner/card contrast tokens resolve to dark palette
  currentHTML = htmlDoc('data-theme="dark"');
  const darkCtx = await browser.newContext({ colorScheme: 'dark', viewport: { width: 1280, height: 900 } });
  const darkPage = await darkCtx.newPage();
  await darkPage.goto(baseURL);
  const dark = await darkPage.evaluate(() => ({
    bannerBg: getComputedStyle(document.getElementById('top-banner')).backgroundColor,
    cardBg: getComputedStyle(document.getElementById('card-b')).backgroundColor,
    sheetBg: getComputedStyle(document.getElementById('bottom-drawer')).backgroundColor,
  }));
  assert.notEqual(dark.bannerBg, 'rgb(254, 242, 221)');
  assert.notEqual(dark.cardBg, 'rgb(255, 255, 255)');
  assert.notEqual(dark.sheetBg, 'rgb(255, 255, 255)');
  await darkCtx.close();

  console.log('PASS astryx-roadmap-browser-test: all Phase 1 interactive, layout & dark-mode assertions passed');
} finally {
  await browser.close();
  server.close();
}
