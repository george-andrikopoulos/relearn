// Checks on a page as a browser shows it. Use it from Playwright: `expect(await auditPage(browser, url)).toEqual([])`.
// Each finding is { id, where }. It sees the pages and the states that you open, and no others.
import { readFileSync } from 'node:fs';
import { createRequire } from 'node:module';

const AXE = readFileSync(createRequire(import.meta.url).resolve('axe-core/axe.min.js'), 'utf8');
const NARROW = { width: 320, height: 640 };

/** Runs in the page before its own scripts: remembers who listens for a click. */
function rememberClicks() {
  const add = EventTarget.prototype.addEventListener;
  globalThis.__clicked = new Set();
  EventTarget.prototype.addEventListener = function remember(type, ...rest) {
    if (/^(click|mousedown|pointerdown|dblclick)$/.test(type) && this instanceof Element) globalThis.__clicked.add(this);
    return add.call(this, type, ...rest);
  };
}

/** Runs in the page: remembers each part that was hidden while the focus was in it. */
function rememberHiding() {
  if (globalThis.__hidden) return;
  globalThis.__hidden = [];
  const isOn = (value) => value !== null && value !== false && value !== 'false';
  const look = (e) => { const f = document.activeElement; if (e.isConnected && f !== null && f !== document.body && e.contains(f)) globalThis.__hidden.push(e); };
  const wrap = (proto, name, hides) => { const was = proto[name]; proto[name] = function hidden(...given) { if (this instanceof Element && hides(...given)) look(this); return was.apply(this, given); }; };
  wrap(Element.prototype, 'setAttribute', (name, value) => String(name).toLowerCase() === 'inert' || (String(name).toLowerCase() === 'aria-hidden' && isOn(value)));
  wrap(Element.prototype, 'toggleAttribute', (name, force) => String(name).toLowerCase() === 'inert' && force !== false);
  for (const [proto, name] of [[HTMLElement.prototype, 'inert'], [Element.prototype, 'ariaHidden']]) {
    const was = Object.getOwnPropertyDescriptor(proto, name);
    Object.defineProperty(proto, name, { ...was, set(value) { if (isOn(value) && Boolean(value)) look(this); was.set.call(this, value); } });
  }
}

/** Everything below runs in the page. `where` never holds text of the page, only an element's name. */
function inPage(what) {
  const NATIVE = 'a[href], button, input, select, textarea, summary, label, option';
  const name = (e) => e.tagName.toLowerCase() + (e.id ? `#${e.id}` : e.classList[0] ? `.${e.classList[0]}` : '');
  const seen = (e) => e.checkVisibility({ opacityProperty: true, visibilityProperty: true });
  const every = (selector) => [...document.querySelectorAll(selector)];
  const light = (color) => { const c = document.createElement('canvas').getContext('2d', { willReadFrequently: true }); c.fillStyle = color; c.fillRect(0, 0, 1, 1); const [r, g, b, a] = c.getImageData(0, 0, 1, 1).data; return a === 0 ? null : (0.2126 * r + 0.7152 * g + 0.0722 * b) / 255; };
  const backdrop = (e) => { for (let n = e; n; n = n.parentElement) { const l = light(getComputedStyle(n).backgroundColor); if (l !== null) return l; } return 1; };
  /** The contrast of WCAG 2: 1 for equal, 21 for black on white. */
  const luminance = (color) => { const c = document.createElement('canvas').getContext('2d', { willReadFrequently: true }); c.fillStyle = color; c.fillRect(0, 0, 1, 1); const [r, g, b, a] = [...c.getImageData(0, 0, 1, 1).data].map((v) => v / 255); const [x, y, z] = [r, g, b].map((v) => (v <= 0.04045 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4)); return a < 0.99 ? null : 0.2126 * x + 0.7152 * y + 0.0722 * z; };
  const under = (e) => { for (let n = e; n; n = n.parentElement) { const s = getComputedStyle(n); if (s.backgroundImage !== 'none') return null; const l = luminance(s.backgroundColor); if (l !== null) return l; } return matchMedia('(prefers-color-scheme: dark)').matches && getComputedStyle(document.documentElement).colorScheme.includes('dark') ? luminance('Canvas') : 1; };
  const contrast = (a, b) => (Math.max(a, b) + 0.05) / (Math.min(a, b) + 0.05);
  const found = (id, elements) => elements.map((e) => ({ id, where: name(e) }));
  const checks = {
    tooWide() {
      if (document.documentElement.scrollWidth <= innerWidth) return [];
      const wide = every('body *').filter((e) => seen(e) && e.getBoundingClientRect().right > innerWidth + 1);
      return found('page/too-wide', wide.filter((e) => !wide.includes(e.parentElement)).slice(0, 5));
    },
    /** One long word in every text: a hash, a German compound, an address. */
    longWords() {
      const walker = document.createTreeWalker(document.body, NodeFilter.SHOW_TEXT);
      const texts = [];
      while (walker.nextNode()) if (walker.currentNode.data.trim() && !walker.currentNode.parentElement.closest('script, style, svg, option')) texts.push(walker.currentNode);
      for (const t of texts) t.data = `${t.data} ${'Donaudampfschifffahrt'.repeat(4)}`;
      return [];
    },
    moving: () => (document.getAnimations().some((a) => a.playState === 'running') ? found('page/still-moving', document.getAnimations().filter((a) => a.playState === 'running').map((a) => a.effect.target)) : []),
    dark() {
      if (backdrop(document.body) > 0.5) return [{ id: 'page/one-theme', where: 'body' }];
      return found('page/light-field-on-dark-page', every('input:not([type=checkbox], [type=radio], [type=range], [type=color], [type=image]), select, textarea').filter((e) => seen(e) && backdrop(e) > 0.6));
    },
    clicks: () => found('page/click-on-text', [...globalThis.__clicked, ...every('[onclick]')].filter((e) => e.isConnected && !e.closest(NATIVE) && !e.querySelector(NATIVE) && !(e.tabIndex >= 0 && e.role))),
    references() {
      const ids = new Map();
      for (const e of every('[id]')) ids.set(e.id, (ids.get(e.id) ?? 0) + 1);
      const points = ['for', 'aria-labelledby', 'aria-describedby', 'aria-controls', 'aria-owns', 'aria-activedescendant', 'aria-details', 'aria-errormessage', 'list', 'form', 'headers', 'popovertarget'];
      const lost = every(points.map((p) => `[${p}]`).join(', ')).filter((e) => points.some((p) => (e.getAttribute(p) ?? '').split(/\s+/).some((id) => id !== '' && !ids.has(id))));
      return [...found('page/repeated-id', every('[id]').filter((e) => ids.get(e.id) > 1)), ...found('page/points-at-nothing', lost)];
    },
    start() {
      const bad = [document.compatMode !== 'CSS1Compat' && 'doctype', !document.documentElement.lang && 'lang', document.characterSet !== 'UTF-8' && 'charset', !/width\s*=\s*device-width/.test(document.querySelector('meta[name=viewport]')?.content ?? '') && 'viewport', !document.title.trim() && 'title'];
      return bad.filter(Boolean).map((where) => ({ id: 'page/start', where }));
    },
    figures() {
      const numeric = (e) => /^[^a-z]*\d[\d.,\s%]*[^a-z]*$/i.test(e.textContent.trim());
      const grids = every('div, section, ul').filter((e) => {
        if (e.closest('table, [role=table], [role=grid]') || e.children.length < 3) return false;
        const widths = new Set([...e.children].map((row) => row.children.length));
        const cells = [...e.children].flatMap((row) => [...row.children]);
        return widths.size === 1 && !widths.has(0) && !widths.has(1) && cells.every((c) => c.children.length === 0) && cells.filter(numeric).length * 3 >= cells.length;
      });
      return found('page/figures-without-a-table', grids);
    },
    /** Things that look alike but for a colour, and say nothing: dots for a state, lines of a chart. */
    colourAlone() {
      const groups = new Map();
      for (const e of every('span, i, b, em, div, td, li')) {
        if (e.childElementCount > 0 || e.textContent.trim() !== '' || !seen(e) || e.closest('[aria-hidden=true], svg') || e.title !== '') continue;
        const s = getComputedStyle(e); const r = e.getBoundingClientRect();
        if (r.width < 4 || r.height < 4 || r.width > 48 || r.height > 48 || s.backgroundImage !== 'none' || luminance(s.backgroundColor) === null) continue;
        if (['::before', '::after'].some((p) => !/^(none|normal|""|'')$/.test(getComputedStyle(e, p).content))) continue;
        const key = [e.tagName, r.width, r.height, s.borderRadius, s.clipPath, s.rotate, s.transform].join(' ');
        groups.set(key, (groups.get(key) ?? new Map()).set(s.backgroundColor, e));
      }
      const dots = [...groups.values()].filter((g) => g.size > 1).map((g) => [...g.values()][0]);
      const charts = every('svg').filter((svg) => {
        const lines = [...svg.querySelectorAll('path, polyline, line')].map((e) => [e, getComputedStyle(e)]).filter(([e, s]) => s.fill === 'none' && s.stroke !== 'none' && s.markerStart === 'none' && s.markerMid === 'none' && s.markerEnd === 'none' && e.getTotalLength() > 60 && !e.closest('defs'));
        const looks = new Map();
        for (const [, s] of lines) { const k = `${s.strokeDasharray} ${s.strokeWidth}`; looks.set(k, (looks.get(k) ?? new Set()).add(s.stroke)); }
        const named = new Set([...svg.querySelectorAll('text')].map((t) => getComputedStyle(t).fill));
        return [...looks.values()].some((strokes) => [...strokes].filter((c) => !named.has(c)).length > 1);
      });
      return found('page/told-by-colour-alone', [...dots, ...charts]);
    },
    /** WCAG 1.4.11, which axe does not check: an empty field must be seen. */
    paleFields: () => found('page/pale-field', every('input:not([type=hidden], [type=checkbox], [type=radio], [type=range], [type=color], [type=image], [type=submit], [type=button], [type=reset], [type=file]), select, textarea').filter((e) => {
      const s = getComputedStyle(e); const [around, inner] = [under(e.parentElement), luminance(s.backgroundColor)];
      if (!seen(e) || e.disabled || around === null || s.boxShadow !== 'none') return false;
      const edges = ['Top', 'Right', 'Bottom', 'Left'].filter((side) => s[`border${side}Style`] !== 'none' && Number.parseFloat(s[`border${side}Width`]) > 0).map((side) => luminance(s[`border${side}Color`])).filter((l) => l !== null);
      return ![...edges, ...(inner === null ? [] : [inner])].some((l) => contrast(l, around) >= 3);
    })),
    /** Turns the page round. What was nearer to one side and still is, was placed with left or right. */
    turnsRound() {
      const root = document.documentElement;
      if (root.dir === 'rtl') return [];
      const gaps = () => new Map(every('body *').filter((e) => e instanceof HTMLElement && seen(e) && !/^(inline|contents|table-.*)$/.test(getComputedStyle(e).display) && !e.parentElement.closest('[dir]:not(html), svg, select, pre')).map((e) => {
        const around = (/^(absolute|fixed)$/.test(getComputedStyle(e).position) ? e.offsetParent ?? root : e.parentElement).getBoundingClientRect(); const r = e.getBoundingClientRect();
        return [e, [r.left - around.left, around.right - r.right, around.width]];
      }));
      const before = gaps(); root.dir = 'rtl'; const after = gaps(); root.dir = '';
      const near = (x, y) => Math.abs(x - y) <= 1;
      return found('page/stays-on-its-side', [...before].filter(([e, [l, r, w]]) => { const now = after.get(e); return now !== undefined && !near(l, r) && w > 0 && near(w, now[2]) && near(l, now[0]) && near(r, now[1]); }).map(([e]) => e).slice(0, 5));
    },
    fakeHeadings() {
      const base = Number.parseFloat(getComputedStyle(document.body).fontSize);
      const isText = (e) => e.childElementCount === 0 && e.textContent.trim().length > 2 && e.textContent.trim().length < 80;
      return found('page/looks-like-a-heading', every('div, p, span, b, strong').filter((e) => {
        if (!isText(e) || !seen(e) || e.closest('h1, h2, h3, h4, h5, h6, [role=heading], th, caption, legend, label, button, a, header, footer, nav, dt, summary, figcaption')) return false;
        const s = getComputedStyle(e);
        return Number(s.fontWeight) >= 600 && Number.parseFloat(s.fontSize) >= base * 1.15 && !/\d/.test(e.textContent);
      }));
    },
    focus() {
      const e = document.activeElement;
      if (e === null || e === document.body) return [];
      const s = getComputedStyle(e);
      const r = e.getBoundingClientRect();
      const top = document.elementFromPoint(r.x + r.width / 2, r.y + r.height / 2);
      const bad = [];
      if (!((s.outlineStyle !== 'none' && Number.parseFloat(s.outlineWidth) > 0) || s.boxShadow !== 'none')) bad.push(...found('page/focus-not-seen', [e]));
      if (!seen(e) || (top !== null && !e.contains(top) && !top.contains(e))) bad.push(...found('page/focus-on-something-hidden', [e]));
      if (e.tabIndex > 0) bad.push(...found('page/focus-jumps', [e]));
      return bad;
    },
  };
  return checks[what]();
}

async function axe(page) {
  await page.evaluate(AXE);
  const violations = await page.evaluate(async () => {
    const { violations: v } = await globalThis.axe.run(document, { runOnly: ['wcag2a', 'wcag2aa', 'wcag21a', 'wcag21aa', 'wcag22aa', 'best-practice'] });
    return v.flatMap((x) => x.nodes.map((n) => ({ id: `axe/${x.id}`, where: n.html.replace(/^<([a-z0-9-]+).*$/s, '$1') })));
  });
  return violations;
}

/** Opens the page four times: narrow and still (then with long words), dark, turned round, and by keyboard. */
export async function auditPage(browser, url) {
  const findings = [];
  const visit = async (options, look) => {
    const context = await browser.newContext({ bypassCSP: true, ...options });
    try {
      await context.addInitScript(rememberClicks);
      const page = await context.newPage();
      await page.goto(url);
      await look(page, async (what) => { findings.push(...(await page.evaluate(inPage, what))); });
    } finally { await context.close(); }
  };
  await visit({ viewport: NARROW, reducedMotion: 'reduce' }, async (page, check) => {
    for (const what of ['start', 'tooWide', 'moving', 'clicks', 'references', 'figures', 'fakeHeadings', 'colourAlone', 'paleFields']) await check(what);
    findings.push(...(await axe(page)));
    await check('longWords'); await check('tooWide');
  });
  await visit({ colorScheme: 'dark' }, async (page, check) => { await check('dark'); await check('paleFields'); findings.push(...(await axe(page)).filter((f) => f.id === 'axe/color-contrast')); });
  await visit({ reducedMotion: 'reduce' }, async (page, check) => { await check('turnsRound'); });
  await visit({}, async (page, check) => {
    const stops = await page.locator('a[href], button, input, select, textarea, summary, [tabindex]').count();
    for (let i = 0; i < Math.min(stops, 200); i++) { await page.keyboard.press('Tab'); await check('focus'); }
  });
  return [...new Map(findings.map((f) => [`${f.id} ${f.where}`, f])).values()];
}

/**
 * Opens a dialog by its button and tries to leave it. `opener` and `dialog` are selectors. For a dialog that opens another,
 * `inner` is { opener, dialog } of that one: closing it must not give the page back.
 */
export async function auditDialog(page, opener, dialog, inner) {
  const findings = [];
  const isInside = () => page.evaluate((d) => document.querySelector(d)?.contains(document.activeElement) ?? false, dialog);
  const isOpen = () => page.evaluate((d) => document.querySelector(d)?.checkVisibility() ?? false, dialog);
  /** Can a user of the keyboard or of a screen reader get to the button behind the dialog? */
  const isPageBack = () => page.evaluate((o) => { const e = document.querySelector(o); const was = document.activeElement; e.focus(); const got = document.activeElement === e; if (got) was?.focus(); return got && e.closest('[aria-hidden=true]') === null; }, opener);
  await page.evaluate(rememberHiding);
  await page.focus(opener);
  await page.keyboard.press('Enter');
  if (!(await isOpen())) return [{ id: 'dialog/did-not-open', where: opener }];
  if (!(await isInside())) findings.push({ id: 'dialog/focus-stays-outside', where: dialog });
  for (let i = 0; i < 30; i++) {
    await page.keyboard.press('Tab');
    // Between the last control and the first, a native dialog passes through the browser's own bar: that is `body`.
    if (!(await isInside()) && (await page.evaluate(() => document.activeElement !== document.body))) { findings.push({ id: 'dialog/tab-reaches-the-page-behind', where: dialog }); break; }
  }
  if (inner && !(await isPageBack())) {
    await page.focus(inner.opener);
    await page.keyboard.press('Enter');
    await page.waitForTimeout(50);
    await page.keyboard.press('Escape');
    await page.waitForTimeout(50);
    if ((await isOpen()) && (await isPageBack())) findings.push({ id: 'dialog/page-is-back-too-early', where: inner.dialog });
  }
  await page.keyboard.press('Escape');
  await page.waitForTimeout(50); // the close event comes after the key
  if (await isOpen()) findings.push({ id: 'dialog/escape-does-nothing', where: dialog });
  else if (!(await page.evaluate((o) => document.activeElement === document.querySelector(o), opener))) findings.push({ id: 'dialog/focus-does-not-come-back', where: opener });
  if (!(await isOpen()) && !(await isPageBack())) findings.push({ id: 'dialog/page-stays-hidden', where: opener });
  if (await page.evaluate(() => globalThis.__hidden.length > 0)) findings.push({ id: 'dialog/hidden-with-the-focus-inside', where: opener });
  return findings;
}
