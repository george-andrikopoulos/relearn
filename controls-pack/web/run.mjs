// Runs every case. A line with the comment `want ID ..` must be reported with each of those ids; a clean file with nothing.
// `node run.mjs TAG ..` runs the cases of these tags only.
// 0 everything as named / 1 a disagreement / 2 a tool is missing.
import { spawn, spawnSync } from 'node:child_process';
import { existsSync, readFileSync, readdirSync } from 'node:fs';
import path from 'node:path';
import { pathToFileURL } from 'node:url';

const HERE = import.meta.dirname;
const ONLY = new Set(process.argv.slice(2));
const isWanted = (tag) => ONLY.size === 0 || ONLY.has(tag);
const CASES = path.join(HERE, 'cases');
/** Four at a time. */
const each = async (items, work) => { const left = [...items]; await Promise.all(Array.from({ length: 4 }, async () => { for (let i = left.shift(); i !== undefined; i = left.shift()) await work(i); })); };
const missing = (what) => { console.error(`UNCHECKED: this tool is missing: ${what}`); process.exit(2); };

let ESLint; let ts; let html; let stylelint; let chromium; let audit;
try {
  ({ ESLint } = await import('eslint')); ts = (await import('typescript')).default; html = await import('html-validate');
  stylelint = (await import('stylelint')).default; ({ chromium } = await import('playwright-core')); audit = await import('./html/page-audit.mjs');
} catch (error) { missing(`a package (${String(error.code)}): npm ci --ignore-scripts`); }
for (const line of readFileSync(path.join(HERE, 'tools.txt'), 'utf8').split('\n').filter((l) => /^npm\t/.test(l))) {
  const [, name, version] = line.split('\t');
  const found = path.join(HERE, 'node_modules', name, 'package.json');
  if (!existsSync(found)) missing(name);
  const has = JSON.parse(readFileSync(found, 'utf8')).version;
  if (has !== version) missing(`${name} ${version}, found ${has}`);
}

const rel = (file) => path.relative(CASES, file).replaceAll('\\', '/');
const files = readdirSync(CASES, { recursive: true, withFileTypes: true }).filter((e) => e.isFile()).map((e) => rel(path.join(e.parentPath, e.name))).filter((f) => isWanted(f.split('/')[0])).sort();
const of = (pattern) => files.filter((f) => /^[^/]+\/[^/]+$/.test(f) && pattern.test(f)).map((f) => path.join(CASES, f));
/** `tag/file:line` to the ids reported there. */
const reported = new Map();
const say = (file, line, id, message = '') => { const k = `${rel(file)}:${line}`; reported.set(k, [...(reported.get(k) ?? []), { id, message }]); };

// ---- ESLint and tsc on the same files
const code = of(/\.(ts|tsx|js|cjs)$/).filter((f) => !/\.test\./.test(f));
for (const r of await new ESLint({ cwd: HERE }).lintFiles(code)) for (const m of r.messages) say(r.filePath, m.line, m.ruleId ?? 'fatal', m.message);
{
  const config = ts.getParsedCommandLineOfConfigFile(path.join(HERE, 'tsconfig.json'), {}, { ...ts.sys, onUnRecoverableConfigFileDiagnostic: (d) => { missing(ts.flattenDiagnosticMessageText(d.messageText, ' ')); } });
  for (const d of ts.getPreEmitDiagnostics(ts.createProgram(config.fileNames, config.options))) {
    const file = d.file?.fileName ?? 'none';
    const line = d.file ? d.file.getLineAndCharacterOfPosition(d.start).line + 1 : 0;
    const text = ts.flattenDiagnosticMessageText(d.messageText, ' ');
    if (path.resolve(file).startsWith(CASES)) say(path.resolve(file), line, `TS${d.code}`, text);
    else { console.log(`FAIL lib does not compile: ${path.relative(HERE, file)}:${line} TS${d.code} ${text.slice(0, 160)}`); process.exitCode = 1; }
  }
}
for (const r of await new ESLint({ cwd: HERE }).lintFiles(['lib', 'tools/*.ts'])) for (const m of r.messages) { console.log(`FAIL lib: ${path.relative(HERE, r.filePath)}:${m.line} ${m.ruleId} ${m.message}`); process.exitCode = 1; }

// ---- html-validate and stylelint
{
  const config = (await import(pathToFileURL(path.join(HERE, '.htmlvalidate.mjs')).href)).default;
  const validate = new html.HtmlValidate(new html.StaticConfigLoader(config));
  for (const f of of(/(?<!\.page|\.dialog)\.html$/)) for (const r of (await validate.validateFile(f)).results) for (const m of r.messages) say(f, m.line, m.ruleId, m.message);
}
for (const f of of(/\.css$/)) for (const r of (await stylelint.lint({ files: f.replaceAll('\\', '/'), configFile: path.join(HERE, '.stylelintrc.json') })).results) for (const m of [...r.warnings, ...r.parseErrors, ...r.invalidOptionWarnings]) say(f, m.line ?? 0, m.rule ?? 'invalid-option', m.text);

// ---- a real browser. A page names all its findings in one comment, `page ID ..`, and a page finding has no line.
const PAGE = 'page';
{
  let browser;
  try { browser = await chromium.launch(process.env.BROWSER_PATH ? { executablePath: process.env.BROWSER_PATH } : { channel: process.env.BROWSER_CHANNEL ?? 'msedge' }); } catch { missing('a browser: set BROWSER_CHANNEL to chrome, or BROWSER_PATH'); }
  console.log(`browser ${browser.version()}`);
  await each(of(/\.page\.html$/), async (f) => { for (const x of await audit.auditPage(browser, pathToFileURL(f).href)) say(f, PAGE, x.id, x.where); });
  for (const f of of(/\.dialog\.html$/)) { const p = await browser.newPage(); await p.goto(pathToFileURL(f).href); for (const x of await audit.auditDialog(p, '#open', '#d', (await p.locator('#d2').count()) > 0 ? { opener: '#open2', dialog: '#d2' } : undefined)) say(f, PAGE, x.id, x.where); await p.close(); }
  await browser.close();
}

// ---- tests: hit must fail with the text named in its first line, clean must pass
await each(of(/\.test\.(ts|js|mjs)$/), async (f) => {
  const run = spawn(process.execPath, ['--test', '--test-reporter=tap', f], { timeout: 120_000, stdio: ['ignore', 'pipe', 'ignore'], env: { ...process.env, NODE_TEST_CONTEXT: undefined, NODE_NO_WARNINGS: '1' } });
  let out = '';
  run.stdout.setEncoding('utf8').on('data', (d) => { out += d; });
  const status = await new Promise((done) => { run.on('error', () => { done(-1); }); run.on('close', done); });
  if (status !== 0) say(f, 'test', 'test', out);
});

// ---- detectors over whole directories: cases/TAG/hit and cases/TAG/clean
const DETECTORS = {
  'an-install-runs-other-peoples-code': { tool: 'check-install.mjs', ids: [] }, // its cases name each line
  'test-the-javascript-you-ship': { tool: 'smoke-packed.mjs', ids: ['import-not-found', 'undeclared-import', 'does-not-load'] },
  'each-export-names-its-types': { tool: 'check-types.mjs', ids: ['attw:UntypedResolution', 'attw:InternalResolutionError', 'attw:FalseESM', 'publint:EXPORTS_TYPES_SHOULD_BE_FIRST'] },
  'a-declaration-depends-on-what-it-names': { tool: 'check-types.mjs', ids: ['type-not-installed', 'user-build:TS2307', 'user-build:TS2591'] },
};
const detected = {};
for (const [tag, { tool }] of Object.entries(DETECTORS).filter(([t]) => isWanted(t))) {
  for (const side of ['hit', 'clean']) {
    const run = spawnSync(process.execPath, [path.join(HERE, 'tools', tool), path.join(CASES, tag, side)], { encoding: 'utf8' });
    if (run.status === 2) missing(`what ${tool} needs: ${run.stderr.slice(0, 200)}`);
    detected[`${tag}/${side}`] = { status: run.status, out: run.stdout };
  }
}

// ---- compare
const problems = new Map(); const proven = new Map();
const problem = (tag, text) => { problems.set(tag, [...(problems.get(tag) ?? []), text]); };
const prove = (tag, id) => { proven.set(tag, (proven.get(tag) ?? new Set()).add(id)); };
for (const f of files) {
  const [tag, name] = f.split('/');
  const isHit = name.startsWith('hit');
  const text = readFileSync(path.join(CASES, f), 'utf8');
  if (/\.test\./.test(name)) {
    const got = reported.get(`${f}:test`)?.[0];
    if (!isHit) { if (got) problem(tag, `${name} fails: ${/^\s*error: .*/m.exec(got.message)?.[0].trim() ?? 'no error line'}`); else if (files.some((h) => h.startsWith(`${tag}/hit.test.`))) prove(tag, 'test'); else problem(tag, `${name} has no hit beside it`); continue; }
    const wanted = /^\/\/ fails: (.*)$/m.exec(text)[1];
    if (!got) problem(tag, `${name} passes, and should fail`); else if (!got.message.includes(wanted)) problem(tag, `${name} fails, but not for "${wanted}"`);
    continue;
  }
  const lines = text.split('\n');
  const wants = lines.flatMap((l, i) => { const m = /want ([\w@/ -]+?)\s*(?:\*\/|-->|$)/.exec(l); return m ? m[1].split(' ').map((id) => [i + 1, id]) : []; });
  const pageWants = /<!-- page ([\w/ -]+?) -->/.exec(text)?.[1].split(' ') ?? [];
  if (name === 'hit' || name === 'clean') {
    const { out } = detected[`${tag}/${name}`];
    const inner = f.split('/').slice(2).join('/');
    for (const [line, id] of wants) if (out.includes(`${inner}:${line}: ${id} `)) prove(tag, id); else problem(tag, `${f}:${line} is not reported as ${id}`);
    continue;
  }
  if (isHit && wants.length + pageWants.length === 0) problem(tag, `${name} names nothing it wants`);
  for (const [line, id] of [...wants, ...pageWants.map((id) => [PAGE, id])]) {
    if (reported.get(`${f}:${line}`)?.some((r) => r.id === id)) prove(tag, id); else problem(tag, `${name}:${line} is not reported as ${id}; reported: ${(reported.get(`${f}:${line}`) ?? []).map((r) => r.id).join(' ') || 'nothing'}`);
  }
  for (const [k, found] of reported) {
    if (k.slice(0, k.lastIndexOf(':')) !== f) continue;
    const at = k.slice(k.lastIndexOf(':') + 1);
    for (const r of found) if (!isHit || r.id === 'fatal') problem(tag, `${name}:${at} should be clean: ${r.id} ${r.message.slice(0, 160)}`);
  }
}
for (const [key, { status, out }] of Object.entries(detected)) {
  const [tag, side] = key.split('/');
  if (side === 'clean' ? status !== 0 : status !== 1) problem(tag, `the detector exits ${status} on ${side}: ${out.slice(0, 300)}`);
}
for (const [tag, { ids }] of Object.entries(DETECTORS).filter(([t]) => isWanted(t))) for (const id of ids) if (detected[`${tag}/hit`].out.includes(`: ${id} `)) prove(tag, id); else problem(tag, `hit is not reported as ${id}`);
// Every control that controls.tsv names must have been seen to work.
const rows = readFileSync(path.join(HERE, 'controls.tsv'), 'utf8').trim().split('\n').slice(1).map((l) => l.replace(/^R:/, '').split('\t')).filter(([tag]) => isWanted(tag));
/** A file of the pack, or a named law: shown by a clean test that passes beside a hit test that fails. */
const isShownByTest = (kind, id) => kind === 'property' || /^(lib|tools|html)\/|^\.npmrc$/.test(id);
for (const [tag, kind, ids] of rows) for (const id of ids.split(' ')) if (!proven.get(tag)?.has(isShownByTest(kind, id) ? 'test' : id)) problem(tag, `controls.tsv names ${id}, and no case shows it`);
for (const [tag, ids] of proven) for (const id of ids) if (id !== 'test' && !rows.some(([t, , list]) => t === tag && list.split(' ').includes(id))) problem(tag, `a case shows ${id}, and controls.tsv does not name it`);

const tags = [...new Set([...files.map((f) => f.split('/')[0]), ...rows.map(([t]) => t)])].sort();
for (const tag of tags) {
  const bad = problems.get(tag) ?? [];
  console.log(`${bad.length === 0 ? 'ok  ' : 'FAIL'} ${tag}${bad.length === 0 ? ` (${proven.get(tag)?.size ?? 0} controls)` : ''}`);
  for (const b of bad) console.log(`       ${b}`);
}
const failed = tags.filter((t) => problems.has(t)).length;
console.log(`${tags.length} tags, ${tags.length - failed} as named, ${failed} not`);
if (failed > 0) process.exitCode = 1;
