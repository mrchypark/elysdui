import assert from 'node:assert/strict';
import http from 'node:http';
import { readFile } from 'node:fs/promises';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { chromium } from 'playwright';

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const assetsDir = path.resolve(__dirname, '../../assets');

const [appCSS, controlsCSS, patternsCSS, siteChromeCSS, apiCSS, interactionCSS] = await Promise.all([
  readFile(path.join(assetsDir, 'app.css'), 'utf8'),
  readFile(path.join(assetsDir, 'ely-controls.css'), 'utf8'),
  readFile(path.join(assetsDir, 'ely-patterns.css'), 'utf8'),
  readFile(path.join(assetsDir, 'site-chrome.css'), 'utf8'),
  readFile(path.join(assetsDir, 'ely-api.css'), 'utf8'),
  readFile(path.join(assetsDir, 'ely-api-interaction.css'), 'utf8'),
]);

const htmlDoc = ({ htmlAttrs = '', headExtra = '', loadControlsFirst = false }) => `<!doctype html>
<html lang="en" ${htmlAttrs}>
<head>
  <meta charset="utf-8">
  ${headExtra}
  ${loadControlsFirst
    ? `<link rel="stylesheet" href="/assets/ely-controls.css"><link rel="stylesheet" href="/assets/app.css">`
    : `<link rel="stylesheet" href="/assets/app.css"><link rel="stylesheet" href="/assets/ely-controls.css">`}
  <link rel="stylesheet" href="/assets/ely-patterns.css">
  <link rel="stylesheet" href="/assets/site-chrome.css">
  <link rel="stylesheet" href="/assets/ely-api.css">
  <link rel="stylesheet" href="/assets/ely-api-interaction.css">
</head>
<body>
  <button id="outline-btn" type="button" data-slot="button" data-variant="outline" class="dark:bg-input/30">Outline</button>
  <div id="nested-light" data-theme="light">
    <button id="nested-outline-btn" type="button" data-slot="button" data-variant="outline" class="dark:bg-input/30">Nested Light</button>
  </div>

  <nav class="ui-nav-tree">
    <ul class="ui-nav-tree__list">
      <li id="nav-active-item" class="ui-nav-tree__item">
        <a id="nav-active-link" class="ui-nav-tree__link" href="#a" aria-current="page">
          <span>Active</span>
          <small id="nav-active-count" class="ui-muted">12</small>
        </a>
        <span id="nav-active-trailing" class="ui-nav-tree__trailing">...</span>
      </li>
      <li id="nav-disabled-item" class="ui-nav-tree__item">
        <a id="nav-disabled-link" class="ui-nav-tree__link" href="#b" aria-disabled="true">Disabled</a>
      </li>
    </ul>
  </nav>

  <section data-ely-family="interaction">
    <div class="ely-interaction ely-interaction--navigation" data-interaction-button-variant="default">
      <dialog id="palette" class="ely-interaction__palette" open>
        <ul data-interaction-palette-results>
          <li><button id="palette-result-btn" type="button" role="option">Result Button</button></li>
        </ul>
        <button id="palette-close-btn" type="button" class="ely-interaction__palette-close">Close</button>
      </dialog>
      <div role="menu">
        <button id="menu-item-btn" type="button" role="menuitem">Menu Item</button>
      </div>
      <nav class="ely-interaction__bottom-nav" data-interaction-bottom-nav>
        <button id="bottom-nav-btn" type="button" class="ely-interaction__bottom-item">Tab</button>
      </nav>
      <div class="ely-interaction__toggle-group">
        <button id="toggle-unselected" type="button" aria-pressed="false">Off</button>
      </div>
    </div>
    <div class="ely-interaction" data-interaction-button-variant="danger">
      <div class="ely-interaction__split">
        <button id="split-danger-btn" type="button">Delete</button>
      </div>
    </div>
    <div class="ely-interaction">
      <button id="plain-interaction-btn" type="button">Plain</button>
    </div>
  </section>
</body>
</html>`;

const routes = new Map([
  ['/assets/app.css', appCSS],
  ['/assets/ely-controls.css', controlsCSS],
  ['/assets/ely-patterns.css', patternsCSS],
  ['/assets/site-chrome.css', siteChromeCSS],
  ['/assets/ely-api.css', apiCSS],
  ['/assets/ely-api-interaction.css', interactionCSS],
]);

let currentHTML = '';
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
  // 1. #180 part 1: dark OS + explicit data-theme="light" must NOT activate dark:bg-input/30
  {
    const ctx = await browser.newContext({ colorScheme: 'dark', viewport: { width: 1024, height: 768 } });
    const page = await ctx.newPage();
    currentHTML = htmlDoc({ htmlAttrs: 'data-theme="light"' });
    await page.goto(baseURL);
    const bg = await page.locator('#outline-btn').evaluate((el) => getComputedStyle(el).backgroundColor);
    assert.equal(bg, 'rgba(0, 0, 0, 0)', `explicit light mode on dark OS should not apply dark:bg-input/30, got ${bg}`);
    await ctx.close();
  }

  // 2. #180 part 1: light OS + explicit data-theme="dark" MUST activate dark:bg-input/30,
  //    AND nested [data-theme="light"] must NOT inherit dark:bg-input/30
  {
    const ctx = await browser.newContext({ colorScheme: 'light', viewport: { width: 1024, height: 768 } });
    const page = await ctx.newPage();
    currentHTML = htmlDoc({ htmlAttrs: 'data-theme="dark"' });
    await page.goto(baseURL);
    const darkBg = await page.locator('#outline-btn').evaluate((el) => getComputedStyle(el).backgroundColor);
    assert.notEqual(darkBg, 'rgba(0, 0, 0, 0)', 'explicit dark mode on light OS should apply dark:bg-input/30');
    const nestedLightBg = await page.locator('#nested-outline-btn').evaluate((el) => getComputedStyle(el).backgroundColor);
    assert.equal(nestedLightBg, 'rgba(0, 0, 0, 0)', `nested data-theme="light" inside dark page leaked dark:bg-input/30 (${nestedLightBg})`);
    await ctx.close();
  }

  // 3. #180 part 1 (no-JS dark OS): prefers-color-scheme: dark without data-theme activates dark tokens
  {
    const ctx = await browser.newContext({ colorScheme: 'dark', viewport: { width: 1024, height: 768 } });
    const page = await ctx.newPage();
    currentHTML = htmlDoc({});
    await page.goto(baseURL);
    const paper = await page.evaluate(() => getComputedStyle(document.documentElement).getPropertyValue('--color-paper').trim().toLowerCase());
    assert.equal(paper, '#252525', `no-JS dark OS should resolve dark --color-paper, got ${paper}`);
    await ctx.close();
  }

  // 4a. #180 part 2: host @layer theme loaded AFTER app.css and BEFORE ely-controls.css overrides light AND dark tokens
  {
    const ctx = await browser.newContext({ colorScheme: 'light', viewport: { width: 1024, height: 768 } });
    const page = await ctx.newPage();
    currentHTML = `<!doctype html><html lang="en"><head><meta charset="utf-8">
      <link rel="stylesheet" href="/assets/app.css">
      <style>@layer theme {
        :root { --color-paper: #eef7f2; --surface: #f7fbf9; --accent-tint: #d1fae5; }
        :root[data-theme='dark'] { --color-paper: #0f172a; }
      }</style>
      <link rel="stylesheet" href="/assets/ely-controls.css">
      <link rel="stylesheet" href="/assets/ely-patterns.css">
      <link rel="stylesheet" href="/assets/site-chrome.css">
    </head><body></body></html>`;
    await page.goto(baseURL);
    const lightTokens = await page.evaluate(() => {
      const cs = getComputedStyle(document.documentElement);
      return {
        paper: cs.getPropertyValue('--color-paper').trim().toLowerCase(),
        surface: cs.getPropertyValue('--surface').trim().toLowerCase(),
        accentTint: cs.getPropertyValue('--accent-tint').trim().toLowerCase(),
      };
    });
    assert.equal(lightTokens.paper, '#eef7f2');
    assert.equal(lightTokens.surface, '#f7fbf9');
    assert.equal(lightTokens.accentTint, '#d1fae5');
    await page.evaluate(() => document.documentElement.setAttribute('data-theme', 'dark'));
    const darkPaper = await page.evaluate(() => getComputedStyle(document.documentElement).getPropertyValue('--color-paper').trim().toLowerCase());
    assert.equal(darkPaper, '#0f172a');
    await ctx.close();
  }

  // 4b. #180 part 2: host unlayered brand-theme.css loaded BEFORE ely-controls.css & app.css & ely-patterns.css wins;
  //     AND ely-controls.css loaded BEFORE app.css still preserves 28px control height.
  {
    const ctx = await browser.newContext({ colorScheme: 'light', viewport: { width: 1024, height: 768 } });
    const page = await ctx.newPage();
    currentHTML = htmlDoc({
      loadControlsFirst: true,
      headExtra: `<style>
        :root { --color-paper: #eef7f2; --accent-tint: #d1fae5; --sidebar: #f1f6f3; }
      </style>`,
    });
    await page.goto(baseURL);
    const tokens = await page.evaluate(() => {
      const cs = getComputedStyle(document.documentElement);
      return {
        paper: cs.getPropertyValue('--color-paper').trim().toLowerCase(),
        accentTint: cs.getPropertyValue('--accent-tint').trim().toLowerCase(),
        sidebar: cs.getPropertyValue('--sidebar').trim().toLowerCase(),
        btnHeight: document.getElementById('outline-btn').getBoundingClientRect().height,
      };
    });
    assert.equal(tokens.paper, '#eef7f2');
    assert.equal(tokens.accentTint, '#d1fae5');
    assert.equal(tokens.sidebar, '#f1f6f3');
    assert.equal(tokens.btnHeight, 28);
    await ctx.close();
  }

  // 5. #181: --ui-nav-active-* takes precedence over --nav-active-*, trailing adapts, .ui-muted adapts
  {
    const ctx = await browser.newContext({ colorScheme: 'light', viewport: { width: 1024, height: 768 } });
    const page = await ctx.newPage();
    currentHTML = htmlDoc({
      headExtra: `<style>:root {
        --nav-active-bg: rgb(10, 10, 10);
        --ui-nav-active-bg: rgb(16, 185, 129);
        --ui-nav-active-fg: rgb(255, 255, 255);
        --ui-nav-active-weight: 700;
      }</style>`,
    });
    await page.goto(baseURL);
    const nav = await page.evaluate(() => ({
      itemBg: getComputedStyle(document.getElementById('nav-active-item')).backgroundColor,
      linkColor: getComputedStyle(document.getElementById('nav-active-link')).color,
      trailingColor: getComputedStyle(document.getElementById('nav-active-trailing')).color,
      linkWeight: getComputedStyle(document.getElementById('nav-active-link')).fontWeight,
      countColor: getComputedStyle(document.getElementById('nav-active-count')).color,
    }));
    assert.equal(nav.itemBg, 'rgb(16, 185, 129)');
    assert.equal(nav.linkColor, 'rgb(255, 255, 255)');
    assert.equal(nav.trailingColor, 'rgb(255, 255, 255)');
    assert.equal(nav.linkWeight, '700');
    assert.notEqual(nav.countColor, 'rgb(96, 93, 90)');
    await ctx.close();
  }

  // 6. #169: SearchPalette centered + close/result/menu/bottom-nav/toggle transparent + SplitButton danger + plain hover
  {
    const ctx = await browser.newContext({ colorScheme: 'light', reducedMotion: 'reduce', viewport: { width: 1024, height: 768 } });
    const page = await ctx.newPage();
    currentHTML = htmlDoc({});
    await page.goto(baseURL);
    const palette = await page.evaluate(() => {
      const dlg = document.getElementById('palette').getBoundingClientRect();
      return {
        left: dlg.left,
        closeBg: getComputedStyle(document.getElementById('palette-close-btn')).backgroundColor,
        resultBg: getComputedStyle(document.getElementById('palette-result-btn')).backgroundColor,
        menuItemBg: getComputedStyle(document.getElementById('menu-item-btn')).backgroundColor,
        bottomNavBg: getComputedStyle(document.getElementById('bottom-nav-btn')).backgroundColor,
        toggleBg: getComputedStyle(document.getElementById('toggle-unselected')).backgroundColor,
        splitDangerBg: getComputedStyle(document.getElementById('split-danger-btn')).backgroundColor,
      };
    });
    assert(palette.left > 100, `SearchPalette dialog should be centered, got left=${palette.left}`);
    assert.equal(palette.closeBg, 'rgba(0, 0, 0, 0)');
    assert.equal(palette.resultBg, 'rgba(0, 0, 0, 0)');
    assert.equal(palette.menuItemBg, 'rgba(0, 0, 0, 0)');
    assert.equal(palette.bottomNavBg, 'rgba(0, 0, 0, 0)');
    assert.equal(palette.toggleBg, 'rgba(0, 0, 0, 0)');
    assert.equal(palette.splitDangerBg, 'rgb(255, 239, 236)', `SplitButton danger variant should use --error-tint, got ${palette.splitDangerBg}`);

    const plainBefore = await page.locator('#plain-interaction-btn').evaluate((el) => getComputedStyle(el).backgroundColor);
    await page.locator('#plain-interaction-btn').hover();
    await page.waitForFunction((before) => getComputedStyle(document.getElementById('plain-interaction-btn')).backgroundColor !== before, plainBefore, { timeout: 2000 });
    const plainHover = await page.locator('#plain-interaction-btn').evaluate((el) => getComputedStyle(el).backgroundColor);
    assert.notEqual(plainHover, plainBefore, `plain interaction button should change background on hover (${plainBefore} -> ${plainHover})`);
    await ctx.close();
  }

  console.log('PASS theme-palette-nav-cascade-browser-test: all assertions passed');
} finally {
  await browser.close();
  server.close();
}
