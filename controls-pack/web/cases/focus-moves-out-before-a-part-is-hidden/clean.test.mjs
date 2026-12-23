// lib/layer.ts in a real browser: two layers over one page, closed in either order.
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { test } from 'node:test';
import { chromium } from 'playwright-core';
import ts from 'typescript';

const code = ts.transpileModule(readFileSync(new URL('../../lib/layer.ts', import.meta.url), 'utf8'), { compilerOptions: { target: ts.ScriptTarget.ESNext, module: ts.ModuleKind.ESNext } }).outputText.replaceAll(/^export /gm, '');
const HTML = '<main><button id="a">a</button></main><aside inert></aside><p role="status"></p><div id="d" hidden><button id="b">b</button></div><div id="e" hidden><button id="c">c</button></div>';

test('the page comes back with the last layer, and the focus with it', async () => {
  const browser = await chromium.launch(process.env.BROWSER_PATH ? { executablePath: process.env.BROWSER_PATH } : { channel: process.env.BROWSER_CHANNEL ?? 'msedge' });
  try {
    const page = await browser.newPage();
    await page.setContent(HTML);
    for (const order of ['inner first', 'outer first']) {
      const seen = await page.evaluate(([text, how]) => {
        const openLayer = new Function(`${text}; return openLayer;`)();
        const $ = (s) => document.querySelector(s);
        const state = () => [$('main').inert, $('aside').inert, $('p').inert, document.activeElement.id].join(' ');
        $('#a').focus();
        const one = openLayer($('#d'), $('#b'));
        const two = openLayer($('#e'), $('#c'));
        const said = [state()];
        for (const close of how === 'inner first' ? [two, one] : [one, two]) { close(); close(); said.push(state()); }
        return said;
      }, [code, order]);
      const [opened, half, closed] = seen;
      assert.equal(opened, 'true true false c');
      assert.match(half, /^true true false /);
      assert.match(closed, order === 'inner first' ? /^false true false a$/ : /^false true false /);
    }
  } finally { await browser.close(); }
});
