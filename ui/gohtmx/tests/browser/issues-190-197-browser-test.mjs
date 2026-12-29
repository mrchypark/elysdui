import assert from 'node:assert/strict';
import http from 'node:http';
import { readFile } from 'node:fs/promises';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { chromium } from 'playwright';

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const assetsDir = path.resolve(__dirname, '../../assets');

const [appCSS, controlsCSS, patternsCSS, apiCSS, interactionCSS, commCSS, patternsJS, apiJS, interactionEntryJS, interactionJS, themeJS] = await Promise.all([
  readFile(path.join(assetsDir, 'app.css'), 'utf8'),
  readFile(path.join(assetsDir, 'ely-controls.css'), 'utf8'),
  readFile(path.join(assetsDir, 'ely-patterns.css'), 'utf8'),
  readFile(path.join(assetsDir, 'ely-api.css'), 'utf8'),
  readFile(path.join(assetsDir, 'ely-api-interaction.css'), 'utf8'),
  readFile(path.join(assetsDir, 'ely-api-communication.css'), 'utf8'),
  readFile(path.join(assetsDir, 'ely-patterns.js'), 'utf8'),
  readFile(path.join(assetsDir, 'ely-api.js'), 'utf8'),
  readFile(path.join(assetsDir, 'ely-api-interaction-entry.js'), 'utf8'),
  readFile(path.join(assetsDir, 'ely-api-interaction.js'), 'utf8'),
  readFile(path.join(assetsDir, 'theme.js'), 'utf8'),
]);

let submittedMenuForm = false;

const mainHTML = `<!doctype html>
<html lang="en" data-theme="light" data-theme-mode-only>
<head>
  <meta charset="utf-8">
  <link rel="stylesheet" href="/assets/app.css">
  <link rel="stylesheet" href="/assets/ely-controls.css">
  <link rel="stylesheet" href="/assets/ely-patterns.css">
  <link rel="stylesheet" href="/assets/ely-api.css">
  <link rel="stylesheet" href="/assets/ely-api-interaction.css">
  <link rel="stylesheet" href="/assets/ely-api-communication.css">
  <script src="/assets/theme.js"></script>
  <script defer src="/assets/ely-patterns.js"></script>
  <script type="module" src="/assets/ely-api-interaction-entry.js"></script>
</head>
<body style="padding:24px;display:grid;gap:20px">
  <!-- #190: .ui-table th alignment + drawer named size without inline style -->
  <table class="ui-table">
    <thead><tr><th id="th-col">Column Header</th><th>Value</th></tr></thead>
    <tbody><tr><td>Row 1</td><td>100</td></tr></tbody>
  </table>

  <aside id="drawer-lg" class="ui-drawer" data-ui-component="drawer" data-mode="overlay" data-side="right" data-size="lg" role="region" aria-label="Details">
    <header class="ui-drawer__header"><h2 class="ui-drawer__title">Details</h2></header>
    <div class="ui-drawer__body">Body</div>
  </aside>

  <!-- #191: menu FormAction submit (both explicit and implicit submit button) -->
  <div class="ui-menu" data-ui-component="menu" id="actions-menu">
    <button id="menu-trigger" type="button" data-slot="button" data-variant="outline" popovertarget="actions-menu-popup" data-ui-menu-trigger>Actions</button>
    <div class="ui-menu-panel" id="actions-menu-popup" popover role="menu">
      <form class="ui-menu-form" action="/menu-submit" method="post">
        <input type="hidden" name="id" value="42">
        <button id="menu-submit-btn" role="menuitem" data-slot="button" data-variant="ghost">Delete Item</button>
      </form>
    </div>
  </div>

  <!-- #193 + #204: SearchPalette anchor option click navigation and modal/icon/accent layout -->
  <section data-ely-family="interaction" data-ely-kind="SearchPalette">
    <button id="open-palette" type="button" data-interaction-dialog="search-dlg">Search</button>
    <dialog id="search-dlg" class="ely-interaction__palette" data-interaction-palette>
      <ul data-interaction-palette-results>
        <li><a id="palette-link" href="/palette-dest" role="option" aria-selected="true" data-interaction-palette-option><span id="palette-icon" data-interaction-icon="check" aria-hidden="true"></span><span class="ely-interaction__palette-row-body"><strong>Go to Dest</strong></span></a></li>
        <li><a id="palette-hash" href="#after-palette" role="option" aria-selected="false" data-interaction-palette-option><span class="ely-interaction__palette-row-body"><strong>Jump Hash</strong></span></a></li>
        <li><a id="palette-blank" href="/palette-dest" target="_blank" role="option" aria-selected="false" data-interaction-palette-option><span class="ely-interaction__palette-row-body"><strong>Open New Tab</strong></span></a></li>
      </ul>
      <footer id="palette-footer" class="ely-interaction__palette-footer"><span>Hints</span><button type="button" class="ely-interaction__palette-close" data-interaction-close>Close</button></footer>
    </dialog>
  </section>

  <!-- #195: narrow diff-row container + flexible action-bar summary -->
  <div style="width:340px">
    <section class="ui-diff">
      <div class="ui-diff__rows">
        <div id="narrow-diff-row" class="ui-diff-row" data-status="changed">
          <div id="narrow-diff-label" class="ui-diff-row__label"><strong>Priority</strong></div>
          <div class="ui-diff-row__before">low</div>
          <div class="ui-diff-row__after">high</div>
        </div>
      </div>
    </section>
  </div>

  <footer id="ab" class="ui-action-bar" style="width:720px">
    <div class="ui-action-bar__leading">2 selected</div>
    <div class="ui-action-bar__summary"><input id="ab-note" type="text" data-slot="input" placeholder="Optional decision note"></div>
    <div class="ui-action-bar__actions"><button type="button" data-slot="button">Approve</button></div>
  </footer>

  <!-- #196: theme toggle button -->
  <button id="theme-btn" type="button" data-slot="button" data-variant="outline" data-theme-toggle>Toggle Theme</button>

  <!-- #197: real <section class="ely-chat-composer"> single border & customizable max-width -->
  <section data-ely-family="communication">
    <section id="composer-wrap" class="ely-chat-composer" style="--ely-chat-composer-max-width:100%">
      <form>
        <textarea id="composer-ta" data-slot="textarea" data-ely-prompt-editor="true" rows="3"></textarea>
        <input id="composer-in" type="text" data-slot="input" data-ely-prompt-editor="true">
      </form>
    </section>
  </section>
</body>
</html>`;

const routes = new Map([
  ['/assets/app.css', ['text/css', appCSS]],
  ['/assets/ely-controls.css', ['text/css', controlsCSS]],
  ['/assets/ely-patterns.css', ['text/css', patternsCSS]],
  ['/assets/ely-api.css', ['text/css', apiCSS]],
  ['/assets/ely-api-interaction.css', ['text/css', interactionCSS]],
  ['/assets/ely-api-communication.css', ['text/css', commCSS]],
  ['/assets/ely-patterns.js', ['application/javascript', patternsJS]],
  ['/assets/ely-api.js', ['application/javascript', apiJS]],
  ['/assets/ely-api-interaction-entry.js', ['application/javascript', interactionEntryJS]],
  ['/assets/ely-api-interaction.js', ['application/javascript', interactionJS]],
  ['/assets/theme.js', ['application/javascript', themeJS]],
]);

const server = http.createServer((req, res) => {
  if (req.url === '/menu-submit' && req.method === 'POST') {
    submittedMenuForm = true;
    res.writeHead(200, { 'Content-Type': 'text/html; charset=utf-8' });
    res.end('<!doctype html><html><body><p id="submitted-ok">submitted</p></body></html>');
    return;
  }
  if (req.url === '/palette-dest') {
    res.writeHead(200, { 'Content-Type': 'text/html; charset=utf-8' });
    res.end('<!doctype html><html><body><p id="palette-ok">navigated</p></body></html>');
    return;
  }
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
  // Emulate dark OS preference while server rendered data-theme="light" (#196)
  const ctx = await browser.newContext({ colorScheme: 'dark', viewport: { width: 1280, height: 900 } });
  const page = await ctx.newPage();
  await page.goto(baseURL);

  const checks = await page.evaluate(() => {
    const thAlign = getComputedStyle(document.getElementById('th-col')).textAlign;
    const drawer = document.getElementById('drawer-lg');
    const drawerW = Math.round(drawer.getBoundingClientRect().width);
    const drawerHasStyle = drawer.hasAttribute('style');
    const diffRowCols = getComputedStyle(document.getElementById('narrow-diff-row')).gridTemplateColumns.split(' ').length;
    const diffLabelEnd = getComputedStyle(document.getElementById('narrow-diff-label')).gridColumnEnd;
    const abNoteW = document.getElementById('ab-note').getBoundingClientRect().width;
    const initialTheme = document.documentElement.dataset.theme;
    const composerW = document.getElementById('composer-wrap').getBoundingClientRect().width;
    const taStyle = getComputedStyle(document.getElementById('composer-ta'));
    const inStyle = getComputedStyle(document.getElementById('composer-in'));
    return {
      thAlign,
      drawerW,
      drawerHasStyle,
      diffRowCols,
      diffLabelEnd,
      abNoteW,
      initialTheme,
      composerW,
      taBorder: taStyle.borderTopWidth,
      taBg: taStyle.backgroundColor,
      inBorder: inStyle.borderTopWidth,
      inBg: inStyle.backgroundColor,
    };
  });

  // #190
  assert.equal(checks.thAlign, 'start');
  assert.equal(checks.drawerW, 512);
  assert.equal(checks.drawerHasStyle, false);

  // #195
  assert.equal(checks.diffRowCols, 2);
  assert.equal(checks.diffLabelEnd, '-1');
  assert.ok(checks.abNoteW > 300, `action-bar summary input should expand, got ${checks.abNoteW}px`);

  // #196: server-rendered data-theme="light" preserved despite dark OS preference
  assert.equal(checks.initialTheme, 'light');
  await page.click('#theme-btn');
  assert.equal(await page.evaluate(() => document.documentElement.dataset.theme), 'dark');

  // #197: no double border inside .ely-chat-composer form + customizable max-width
  assert.equal(checks.taBorder, '0px');
  assert.equal(checks.taBg, 'rgba(0, 0, 0, 0)');
  assert.equal(checks.inBorder, '0px');
  assert.equal(checks.inBg, 'rgba(0, 0, 0, 0)');
  assert.ok(checks.composerW > 800, `composer with --ely-chat-composer-max-width:100% should stretch past 42rem, got ${checks.composerW}`);

  // #191: menu FormAction submits form reliably without being cancelled by synchronous hidePopover()
  await page.click('#menu-trigger');
  await Promise.all([
    page.waitForURL('**/menu-submit'),
    page.click('#menu-submit-btn'),
  ]);
  assert.equal(submittedMenuForm, true);
  assert.equal(await page.textContent('#submitted-ok'), 'submitted');

  // #193: SearchPalette anchor click behavior (target="_blank" keeps dialog open, #hash closes deferred, full navigation succeeds)
  await page.goto(baseURL);
  await page.waitForSelector('section[data-ely-family="interaction"][data-ely-ready="true"]');
  await page.click('#open-palette');
  assert.equal(await page.evaluate(() => document.getElementById('search-dlg').open), true);

  // Verify SearchPalette visual polish: no dead space below footer, crisp icon box with ::before mask, straight ::before accent pill
  const paletteVisual = await page.evaluate(() => {
    const dlg = document.getElementById('search-dlg');
    const footer = document.getElementById('palette-footer');
    const active = document.getElementById('palette-link');
    const icon = document.getElementById('palette-icon');
    const iconBox = getComputedStyle(icon);
    const iconGlyph = getComputedStyle(icon, '::before');
    const activeStyle = getComputedStyle(active);
    const activeBar = getComputedStyle(active, '::before');
    return {
      footerGap: Math.round(dlg.getBoundingClientRect().bottom - footer.getBoundingClientRect().bottom),
      iconBoxMask: iconBox.maskImage || iconBox.webkitMaskImage,
      iconGlyphWidth: parseFloat(iconGlyph.width),
      activeBoxShadow: activeStyle.boxShadow,
      activeBarWidth: activeBar.width,
    };
  });
  assert.ok(paletteVisual.footerGap <= 2, `SearchPalette dialog must hug footer with no empty bottom space, got ${paletteVisual.footerGap}px`);
  assert.equal(paletteVisual.iconBoxMask, 'none', 'icon container box must not apply SVG mask directly');
  assert.ok(paletteVisual.iconGlyphWidth >= 12 && paletteVisual.iconGlyphWidth <= 20, `icon ::before glyph should be ~15px, got ${paletteVisual.iconGlyphWidth}px`);
  assert.equal(paletteVisual.activeBoxShadow, 'none', 'active row should not use curved inset box-shadow');
  assert.equal(paletteVisual.activeBarWidth, '3px', 'active row should render crisp 3px ::before accent bar');

  // target="_blank" click preserves dialog open state
  const [popup] = await Promise.all([
    ctx.waitForEvent('page'),
    page.click('#palette-blank'),
  ]);
  await popup.waitForLoadState('domcontentloaded');
  assert.equal(await popup.textContent('#palette-ok'), 'navigated');
  await popup.close();
  assert.equal(await page.evaluate(() => document.getElementById('search-dlg').open), true, 'target="_blank" must leave SearchPalette open');

  // Same-page hash link closes dialog asynchronously after navigation
  await page.click('#palette-hash');
  await page.waitForFunction(() => !document.getElementById('search-dlg').open && location.hash === '#after-palette');

  // Regular href link navigates reliably without being cancelled by synchronous dialog.close()
  await page.click('#open-palette');
  await Promise.all([
    page.waitForURL('**/palette-dest'),
    page.click('#palette-link'),
  ]);
  assert.equal(await page.textContent('#palette-ok'), 'navigated');

  await ctx.close();
  console.log('PASS issues-190-197-browser-test: all #190-#197 browser assertions passed');
} finally {
  await browser.close();
  server.close();
}
