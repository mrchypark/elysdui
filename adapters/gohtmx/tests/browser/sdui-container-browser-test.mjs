import assert from 'node:assert/strict';
import {spawn} from 'node:child_process';
import {createServer} from 'node:net';
import {mkdir, mkdtemp, rm, writeFile} from 'node:fs/promises';
import {tmpdir} from 'node:os';
import {join} from 'node:path';
import {fileURLToPath} from 'node:url';
import {setTimeout as delay} from 'node:timers/promises';
import {chromium} from 'playwright';

// Exercise the reviewed composition containers through the real Go/htmx
// example, bundled bridge assets and a real Chromium layout engine.
const repo = fileURLToPath(new URL('../../../../', import.meta.url));
const server = createServer();
await new Promise((resolve, reject) => {
  server.once('error', reject);
  server.listen(0, '127.0.0.1', resolve);
});
const port = server.address().port;
await new Promise(resolve => server.close(resolve));
const origin = `http://127.0.0.1:${port}`;

const screen = {
  version: '1',
  id: 'container-web-validation',
  loader: 'profile',
  root: {
    id: 'profile-form',
    type: 'region',
    props: {label: 'Shared container validation'},
    children: [
      {id: 'heading', type: 'text', props: {text: 'Shared Ely containers'}},
      {
        id: 'stack-children',
        type: 'layout/Stack',
        props: {align: 'stretch'},
        children: [
          {
            id: 'card-children',
            type: 'layout/Card',
            props: {title: 'Composed Card', caption: 'Children inside the reviewed container'},
            children: [
              {
                id: 'container-form',
                type: 'form',
                props: {label: 'Container form'},
                events: [{on: 'submit', action: 'save-profile', target: 'profile-form'}],
                children: [
                  {
                    id: 'display-name',
                    type: 'input',
                    props: {name: 'name', label: 'Display name', placeholder: 'Ada'},
                    bindings: {value: 'name'}
                  },
                  {id: 'save', type: 'button', props: {type: 'submit', label: 'Save profile', variant: 'primary'}}
                ]
              }
            ]
          },
          {
            id: 'card-props',
            type: 'layout/Card',
            props: {
              title: 'Prop fallback',
              text: 'This card renders prop-driven text without child nodes.',
              secondaryText: 'Secondary detail',
              secondaryLabel: 'Later'
            }
          }
        ]
      },
      {
        id: 'stack-props',
        type: 'layout/Stack',
        props: {items: ['Alpha', 'Beta', 'Gamma']}
      },
      {
        id: 'fieldset-items',
        type: 'layout/Fieldset',
        props: {label: 'Shipping address', items: ['Street', 'City', 'Postcode']}
      },
      {
        id: 'well-child',
        type: 'layout/Well',
        children: [{id: 'well-note', type: 'text', props: {text: 'Well child content'}}]
      },
      {id: 'result', type: 'notice', props: {title: 'Result'}, bindings: {text: 'message'}}
    ]
  }
};

const schemaDirectory = await mkdtemp(join(tmpdir(), 'ely-sdui-container-'));
const schemaPath = join(schemaDirectory, 'screen.json');
await writeFile(schemaPath, JSON.stringify(screen, null, 2));
const evidenceDirectory = process.env.SDUI_WEB_EVIDENCE_DIR || join(tmpdir(), 'ely-sdui-web-containers');
await mkdir(evidenceDirectory, {recursive: true});

const child = spawn('go', ['run', './examples/sdui/web'], {
  cwd: repo,
  env: {...process.env, PORT: String(port), SDUI_SCHEMA: schemaPath},
  detached: process.platform !== 'win32',
  stdio: ['ignore', 'pipe', 'pipe']
});
let output = '', browser;
child.stdout.on('data', chunk => { output += chunk; });
child.stderr.on('data', chunk => { output += chunk; });

async function waitForServer() {
  for (let attempt = 0; attempt < 1200; attempt++) {
    if (child.exitCode !== null) throw new Error(`Go example exited (${child.exitCode}): ${output}`);
    try {
      if ((await fetch(origin)).ok) return;
    } catch {}
    await delay(50);
  }
  throw new Error(`Go example did not start: ${output}`);
}

async function assertNoHorizontalOverflow(page, label) {
  const overflow = await page.evaluate(() => document.documentElement.scrollWidth - window.innerWidth);
  assert(overflow <= 1, `${label}: page overflows horizontally by ${overflow}px`);
}

async function assertNoComponentOverlap(page, label) {
  const overlap = await page.evaluate(() => {
    const nodes = [...document.querySelectorAll('#profile-form [data-sdui-node]')];
    for (let left = 0; left < nodes.length; left++) {
      for (let right = left + 1; right < nodes.length; right++) {
        const a = nodes[left], b = nodes[right];
        if (a.contains(b) || b.contains(a)) continue;
        const first = a.getBoundingClientRect(), second = b.getBoundingClientRect();
        if (first.width < 1 || first.height < 1 || second.width < 1 || second.height < 1) continue;
        const x = Math.min(first.right, second.right) - Math.max(first.left, second.left);
        const y = Math.min(first.bottom, second.bottom) - Math.max(first.top, second.top);
        if (x > 1 && y > 1) return {left: a.id, right: b.id, x, y};
      }
    }
    return null;
  });
  assert.equal(overlap, null, `${label}: components overlap: ${JSON.stringify(overlap)}`);
}

async function inspectProfile(name, viewport) {
  const context = await browser.newContext({viewport, serviceWorkers: 'block'});
  const page = await context.newPage();
  const pageErrors = [];
  page.on('pageerror', error => pageErrors.push(String(error)));
  await page.addInitScript(() => {
    window.sduiResults = [];
    for (const type of ['sdui:success', 'sdui:error', 'sdui:stale']) {
      document.addEventListener(type, event => sduiResults.push({type, status: event.detail.status, validation: event.detail.validation}));
    }
  });
  await page.goto(origin, {waitUntil: 'networkidle'});
  await page.waitForSelector('#card-children #display-name input[name="name"]');
  await page.waitForTimeout(450);
  const structure = await page.evaluate(() => ({
    stackNestedCard: !!document.querySelector('#stack-children .ely-foundation__stack > #card-children'),
    cardHeader: document.querySelector('#card-children article.ely-foundation__card')?.innerText || '',
    cardProps: document.querySelector('#card-props')?.innerText || '',
    stackProps: document.querySelector('#stack-props')?.innerText || '',
    fieldset: document.querySelector('#fieldset-items')?.innerText || '',
    wellChild: document.querySelector('#well-child aside.ely-foundation__well')?.innerText || '',
    headerSpan: (() => {
      const node = document.querySelector('#card-children .ely-foundation__card > header > span');
      if (!node) return null;
      const style = getComputedStyle(node);
      return {border: style.borderTopWidth, padding: style.paddingTop};
    })()
  }));
  assert.equal(structure.stackNestedCard, true, `${name}: nested Card is inside Stack`);
  assert.match(structure.cardHeader, /Composed Card/);
  assert.match(structure.cardHeader, /Children inside the reviewed container/);
  assert.match(structure.cardProps, /Prop fallback/);
  assert.match(structure.cardProps, /This card renders prop-driven text without child nodes\./);
  assert.match(structure.cardProps, /Secondary detail/);
  assert.match(structure.cardProps, /Later/);
  assert.match(structure.stackProps, /Alpha/);
  assert.match(structure.fieldset, /Shipping address/);
  assert.match(structure.fieldset, /Postcode/);
  assert.match(structure.wellChild, /Well child content/);
  assert.deepEqual(structure.headerSpan, {border: '0px', padding: '0px'}, `${name}: Stack demo chip styles must not leak into nested Cards`);
  assert.equal(await page.locator('#card-props footer button').count(), 1, `${name}: empty Card footer controls must be omitted`);
  await assertNoHorizontalOverflow(page, `${name} initial`);
  await assertNoComponentOverlap(page, `${name} initial`);
  await page.screenshot({path: join(evidenceDirectory, `${name}-initial.png`), fullPage: true});

  await page.locator('#save button').click();
  await page.waitForFunction(() => window.sduiResults.some(result => result.status === 422 && result.validation));
  assert.match(await page.locator('#result').innerText(), /No changes saved/);
  assert.equal(await page.locator('#card-children #display-name input[name="name"]').count(), 1);
  assert.equal(await page.locator('#card-props').count(), 1);

  await page.locator('#display-name input[name="name"]').fill('Ada Lovelace');
  await page.locator('#save button').click();
  await page.waitForFunction(() => window.sduiResults.some(result => result.type === 'sdui:success' && result.status === 200));
  await page.waitForFunction(() => document.querySelector('#result')?.textContent.includes('Saved Ada Lovelace.'));
  await page.waitForTimeout(450);
  assert.equal(await page.locator('#card-children article.ely-foundation__card').count(), 1);
  assert.equal(await page.locator('#fieldset-items').count(), 1);
  await assertNoHorizontalOverflow(page, `${name} saved`);
  await assertNoComponentOverlap(page, `${name} saved`);
  await page.screenshot({path: join(evidenceDirectory, `${name}-saved.png`), fullPage: true});
  assert.deepEqual(pageErrors, [], `${name}: browser page errors`);
  console.log(`[sdui containers] ${name}: structure, layout and child form action passed`);
  await context.close();
}

try {
  await waitForServer();
  browser = await chromium.launch(process.env.PLAYWRIGHT_CHANNEL ? {channel: process.env.PLAYWRIGHT_CHANNEL} : {});
  await inspectProfile('desktop', {width: 1440, height: 1200});
  await inspectProfile('mobile', {width: 390, height: 844});
  console.log(`SDUI container browser verification passed; screenshots: ${evidenceDirectory}`);
} catch (error) {
  console.error('SDUI container diagnostics', JSON.stringify({server: output.slice(-3000)}));
  throw error;
} finally {
  await browser?.close();
  if (child.pid && child.exitCode === null) {
    try { process.kill(process.platform === 'win32' ? child.pid : -child.pid, 'SIGTERM'); } catch {}
  }
  await rm(schemaDirectory, {recursive: true, force: true});
}
