// html-validate rules for mistakes that its own presets and axe do not report. Loaded by .htmlvalidate.mjs.
import { Rule } from 'html-validate';

const attr = (node, name) => node.getAttribute(name)?.value?.toString() ?? null;
const text = (node) => node.textContent.replaceAll(/\s+/g, ' ').trim();
const tag = (node) => node.nodeName.toLowerCase();
const all = (document, selector) => document.querySelectorAll(selector);

/** A rule that looks at the finished tree and calls `say(node, message)`. */
function onTree(find) {
  return class extends Rule {
    documentation() { return { description: 'See the relearn rule that the header of this file names.' }; }
    setup() { this.on('dom:ready', ({ document }) => { find(document, (node, message) => { this.report({ node, message }); }); }); }
  };
}
/** Only for whole pages: a fragment has no head of its own. */
const isPage = (document) => document.querySelector('html') !== null || document.doctype !== null;

const NATIVE = new Set(['button', 'input', 'select', 'textarea', 'summary', 'option', 'label', 'a', 'dialog', 'video', 'audio']);

/** [R:a-control-is-a-native-element] */
const clickOnText = onTree((document, say) => {
  for (const node of all(document, '[onclick], [onmousedown], [onpointerdown], [ondblclick], [role="button"], [role="link"], [role="checkbox"], [role="switch"], [role="tab"], [role="menuitem"]')) {
    if (!NATIVE.has(tag(node))) say(node, `<${tag(node)}> is no control: the keyboard cannot reach or press it. Use <button type="button"> or <a href>.`);
  }
  for (const node of all(document, 'a')) {
    const href = attr(node, 'href');
    if (href === null || href.trim() === '#' || href.trim() === '' || /^\s*javascript:/i.test(href)) say(node, 'A link that goes nowhere is a button: <button type="button">.');
  }
});

/** [R:a-page-starts-with-five-lines] The doctype, `lang` and the title are reported by the presets as well. */
const pageStart = onTree((document, say) => {
  const root = document.querySelector('html') ?? document.root;
  if (document.doctype === null) say(root, 'No <!doctype html>: the browser lays the page out by the rules of the nineties.');
  if ((attr(root, 'lang') ?? '').trim() === '') say(root, 'No lang on <html>: the wrong voice reads it aloud.');
  const charset = document.querySelector('meta[charset]');
  if (charset === null || attr(charset, 'charset').toLowerCase() !== 'utf-8') say(charset ?? root, 'No <meta charset="utf-8">: the browser guesses the encoding.');
  else if (charset.location.offset > 1024 - 40) say(charset, 'The charset stands after the first 1024 bytes, where the browser no longer looks for it.');
  const viewport = document.querySelector('meta[name="viewport"]');
  const content = viewport === null ? '' : (attr(viewport, 'content') ?? '');
  if (!/width\s*=\s*device-width/.test(content)) say(viewport ?? root, 'No width=device-width: a phone draws the page 980 pixels wide and shrinks it.');
  if (/user-scalable\s*=\s*(no|0)|maximum-scale\s*=\s*[01](\.\d+)?\s*(,|$)/.test(content)) say(viewport, 'This takes zooming away from those who need it.');
  const title = document.querySelector('head > title');
  if (title === null || text(title) === '') say(title ?? root, 'No title: the tab and the bookmark have no name.');
});

/** [R:a-page-states-what-it-may-load] Neither works under a policy that helps. */
const inlineScript = onTree((document, say) => {
  for (const node of all(document, '*')) {
    for (const a of node.attributes) {
      if (/^on[a-z]+$/.test(a.key)) say(node, `${a.key}=".." needs 'unsafe-inline', which also allows what an attacker inserts. Add the listener in a file.`);
      if (/^(href|src|action|formaction)$/.test(a.key) && /^\s*javascript:/i.test(String(a.value))) say(node, 'A javascript: address needs \'unsafe-inline\'.');
    }
  }
});

/** [R:a-table-holds-data-and-names-its-headers] */
const tableHeaders = onTree((document, say) => {
  for (const table of all(document, 'table')) {
    if (/^(presentation|none)$/.test(attr(table, 'role') ?? '')) { say(table, 'A table that only places things: use CSS grid.'); continue; }
    const headers = table.querySelectorAll('th');
    if (headers.length === 0) say(table, 'No <th>: a number is read aloud with no hint of its row or column.');
    for (const th of headers) if (!th.hasAttribute('scope') && !th.hasAttribute('id')) say(th, 'Say what this heads: scope="col" or scope="row".');
    if (table.querySelector('caption') === null && !table.hasAttribute('aria-labelledby') && !table.hasAttribute('aria-label')) say(table, 'No <caption>: the table has no name.');
    const rows = table.querySelectorAll('tr');
    const hasRowHeader = headers.some((h) => attr(h, 'scope') === 'row');
    if (headers.length > 0 && !hasRowHeader && rows.length > 2 && rows.at(-1).querySelectorAll('td').length > 2) say(table, 'No row has a header: <th scope="row"> for the cell that names it.');
  }
});

/** [R:an-id-names-one-element-that-exists] The references that no-missing-references does not follow. */
const reference = onTree((document, say) => {
  const ids = new Set(all(document, '[id]').map((n) => attr(n, 'id')));
  for (const name of ['aria-owns', 'aria-details', 'aria-errormessage', 'aria-flowto', 'headers', 'form', 'popovertarget', 'commandfor']) {
    for (const node of all(document, `[${name}]`)) for (const id of (attr(node, name) ?? '').split(/\s+/)) if (id !== '' && !ids.has(id)) say(node, `${name} points at "${id}", which is not in this page.`);
  }
});

/** [R:an-image-says-what-it-is-for] */
const imageText = onTree((document, say) => {
  for (const img of all(document, 'img')) {
    const alt = attr(img, 'alt');
    if (!img.hasAttribute('alt')) say(img, 'No alt: a screen reader may read the file name. Decoration has alt="".');
    else if (/^\s*(an?\s+|the\s+)?(image|picture|photo|photograph|graphic|icon|screenshot)\s+(of|showing)\b/i.test(alt ?? '')) say(img, 'Say what it shows, and not that it is an image.');
    else if (/\.(png|jpe?g|gif|svg|webp|avif)$/i.test(alt ?? '')) say(img, 'This is the name of a file.');
    if (!img.hasAttribute('width') || !img.hasAttribute('height')) say(img, 'No width and height: the text jumps when the image arrives.');
  }
  for (const svg of all(document, 'svg')) {
    const isNamed = attr(svg, 'role') === 'img' && (svg.hasAttribute('aria-label') || svg.hasAttribute('aria-labelledby'));
    if (!isNamed && attr(svg, 'aria-hidden') !== 'true' && svg.closest('svg, [aria-hidden="true"]') === svg) say(svg, 'role="img" and an aria-label, or aria-hidden="true".');
  }
});

/** [R:every-field-has-a-label] */
const fieldLabel = onTree((document, say) => {
  const labels = new Set(all(document, 'label').map((l) => attr(l, 'for')).filter(Boolean));
  for (const field of all(document, 'input, select, textarea')) {
    if (/^(hidden|submit|reset|button|image)$/.test(attr(field, 'type') ?? '')) continue;
    const inLabel = field.closest('label') !== null;
    const isLabelled = inLabel || labels.has(attr(field, 'id')) || field.hasAttribute('aria-labelledby');
    if (!isLabelled && field.hasAttribute('placeholder')) say(field, 'A placeholder is an example, and it is gone when typing starts. Add a <label for>.');
    else if (!isLabelled && !field.hasAttribute('aria-label')) say(field, 'No label: a screen reader announces a field with no name.');
    if (!field.hasAttribute('name')) say(field, 'No name: the form is sent without this field, and nothing says so.');
    if (attr(field, 'type') === 'radio' && field.closest('fieldset') === null) say(field, 'Radio buttons need a <fieldset> whose <legend> asks the question.');
  }
});

/** [R:headings-and-landmarks-are-the-outline] */
const outline = onTree((document, say) => {
  if (isPage(document)) {
    const [mains, titles] = [all(document, 'main'), all(document, 'h1')];
    const body = document.querySelector('body') ?? document.root;
    if (mains.length !== 1) say(mains[1] ?? body, 'One <main>: it is where a reader jumps to.');
    if (titles.length !== 1) say(titles[1] ?? body, 'One <h1>: it is the name of the page.');
  }
  for (const node of all(document, 'p, div')) {
    const [only, ...rest] = node.childElements;
    if (only === undefined || rest.length > 0 || !/^(b|strong)$/.test(tag(only))) continue;
    const words = text(node);
    if (words !== '' && words === text(only) && words.length < 80 && !/[.!?:,;]$/.test(words)) say(node, 'This looks like a heading and is none: <h2> to <h6>, with the size in CSS.');
  }
});

/** [R:focus-is-seen-and-comes-back] */
const focusOrder = onTree((document, say) => {
  for (const node of all(document, '[tabindex]')) if (Number(attr(node, 'tabindex')) > 0) say(node, 'A positive tabindex jumps ahead of everything else. The order comes from the source.');
  for (const node of all(document, '[role="dialog"], [role="alertdialog"]')) if (tag(node) !== 'dialog') say(node, 'Use <dialog> and showModal(): it holds the focus and gives it back.');
});

export default {
  name: 'relearn',
  rules: {
    'relearn/click-on-text': clickOnText,
    'relearn/field-label': fieldLabel,
    'relearn/focus-order': focusOrder,
    'relearn/image-text': imageText,
    'relearn/inline-script': inlineScript,
    'relearn/outline': outline,
    'relearn/page-start': pageStart,
    'relearn/reference': reference,
    'relearn/table-headers': tableHeaders,
  },
};
