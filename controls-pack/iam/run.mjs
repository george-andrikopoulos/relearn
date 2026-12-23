// Runs every case of this pack in a temporary copy. Needs node 24, cargo, ast-grep, and the npm packages of tools.txt.
//   *.rs           `// expect: E0000 or a lint` for cargo clippy; a clean one must compile
//   *.ts           `// expect: TS0000` for tsc
//   *.sg-ID.EXT    ast-grep must report ID; clean.sg.EXT nothing at all
//   *.server.mjs   a service with one fault: the probe of this tag must report it, and no other probe anything
//   *.export.json  a list of grants for tests/grants-check.mjs
// AST_GREP, NODE_MODULES and CARGO_TARGET_DIR may name the tool, the packages and a kept build folder.
// Exit 0: all as named. 1: a disagreement. 2: something is UNCHECKED because a tool is missing.
import { spawnSync } from 'node:child_process';
import { cpSync, existsSync, mkdtempSync, readFileSync, readdirSync, rmSync, symlinkSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import path from 'node:path';
import { pathToFileURL } from 'node:url';

const HERE = import.meta.dirname;
const NAME = path.basename(HERE) === 'iam' || existsSync(path.join(HERE, 'ast-grep/iam.yml')) ? 'iam' : 'http';
const work = mkdtempSync(path.join(tmpdir(), 'pack-'));
process.on('exit', () => rmSync(work, { recursive: true, force: true, maxRetries: 5 }));
cpSync(HERE, work, { recursive: true, filter: (f) => !/[\\/](node_modules|target)$/.test(f) });

const bad = [];
const unchecked = [];
const seen = new Set(); // "tag id"
const run = (cmd, args, cwd, env = {}) => spawnSync(cmd, args, { cwd, encoding: 'utf8', maxBuffer: 1 << 28, env: { ...process.env, ...env } });
const table = readFileSync(path.join(HERE, 'controls.tsv'), 'utf8').trimEnd().split('\n').slice(1).map((l) => l.split('\t'));
const cases = readdirSync(path.join(work, 'cases')).flatMap((tag) => readdirSync(path.join(work, 'cases', tag)).map((name) => ({ tag, name, file: path.join(work, 'cases', tag, name), hit: name.startsWith('hit') })));
const text = (c) => readFileSync(c.file, 'utf8');
const expected = (c) => /^\/\/ expect: (.*)$/m.exec(text(c))?.[1].split(' ') ?? [];
function judge(c, found, wanted) {
  const what = `${c.tag}/${c.name}`;
  if (c.hit && wanted.length === 0) bad.push(`${what}: names nothing`);
  const silent = wanted.filter((w) => !found.includes(w));
  if (c.hit && silent.length > 0) bad.push(`${what}: silent: ${silent}; reported: ${found}`);
  if (!c.hit && found.length > 0) bad.push(`${what}: reported ${found}`);
  if (c.hit) for (const f of wanted) if (found.includes(f)) seen.add(`${c.tag} ${f}`);
}

function rust() {
  const mine = cases.filter((c) => c.name.endsWith('.rs') && !c.name.includes('.sg'));
  const dir = path.join(work, 'rust');
  const name = (c) => `${c.tag}_${c.name.slice(0, -3)}`.replaceAll(/\W/g, '_');
  for (const c of mine) { cpSync(c.file, path.join(dir, 'examples', `${name(c)}.rs`), { recursive: true }); }
  const env = { CARGO_TARGET_DIR: process.env.CARGO_TARGET_DIR ?? path.join(work, 'target') };
  const out = run('cargo', ['--offline', 'clippy', '-j2', '--examples', '--keep-going', '--message-format', 'json'], dir, env);
  const found = new Map(mine.map((c) => [name(c), []]));
  let built = false;
  for (const line of (out.stdout ?? '').split('\n').filter(Boolean)) {
    const m = JSON.parse(line);
    built ||= m.reason === 'compiler-artifact' && m.target.name === `${NAME}_controls`;
    if (m.reason === 'compiler-message' && m.message.level === 'error' && m.message.code) found.get(m.target.name)?.push(m.message.code.code);
  }
  if (!built) { unchecked.push(`rust: ${out.error ?? out.stderr.slice(-400)}`); return; }
  for (const c of mine) judge(c, found.get(name(c)), expected(c));
  const laws = run('cargo', ['--offline', 'test', '-j2', '--test', 'laws'], dir, env);
  const n = /test result: ok\. (\d+) passed/.exec(laws.stdout)?.[1];
  if (laws.status !== 0 || !n) bad.push(`rust/tests/laws.rs: ${(laws.stdout + laws.stderr).slice(-800)}`);
  else {
    console.log(`rust/tests/laws.rs: ${n} laws hold`);
    for (const [, t] of laws.stdout.matchAll(/^test (\w+) \.\.\. ok/gm)) seen.add(`* ${t}`);
  }
}

function typescript() {
  const mine = cases.filter((c) => c.name.endsWith('.ts') && !c.name.includes('.sg'));
  const packages = process.env.NODE_MODULES ?? path.join(HERE, 'ts/node_modules');
  if (!existsSync(path.join(packages, 'typescript/lib/tsc.js'))) { unchecked.push('typescript: the npm packages are missing (NODE_MODULES)'); return false; }
  symlinkSync(path.resolve(packages), path.join(work, 'node_modules'), 'junction');
  const options = JSON.parse(readFileSync(path.join(work, 'ts/tsconfig.json'), 'utf8'));
  writeFileSync(path.join(work, 'tsconfig.json'), JSON.stringify({ ...options, files: ['ts/' + readdirSync(path.join(work, 'ts')).find((f) => f.endsWith('.ts')), ...mine.map((c) => path.relative(work, c.file).replaceAll('\\', '/'))] }));
  const out = run(process.execPath, [path.join(packages, 'typescript/lib/tsc.js'), '-p', '.', '--pretty', 'false'], work);
  const errors = [...out.stdout.matchAll(/^(\S.*?)\(\d+,\d+\): error (TS\d+)/gm)].map((m) => [path.resolve(work, m[1]), m[2]]);
  if (out.status !== 0 && errors.length === 0) { unchecked.push(`typescript: ${out.stdout.slice(0, 400)}`); return false; }
  for (const c of mine) judge(c, errors.filter(([f]) => f === path.resolve(c.file)).map(([, e]) => e), expected(c));
  for (const [f, e] of errors) if (!mine.some((c) => path.resolve(c.file) === f)) bad.push(`${path.relative(work, f)}: ${e}`);
  const laws = run(process.execPath, ['laws.mjs'], path.join(work, 'ts'));
  if (laws.status !== 0) bad.push(`ts/laws.mjs: ${laws.stderr.slice(-600)}`);
  else { process.stdout.write(laws.stdout); seen.add('* ts/laws.mjs'); }
  return true;
}

function astGrep() {
  const tool = process.env.AST_GREP ?? 'ast-grep';
  const mine = cases.filter((c) => c.name.includes('.sg'));
  if (run(tool, ['--version'], work).status !== 0) { unchecked.push('ast-grep is missing (AST_GREP)'); return; }
  const out = run(tool, ['scan', '-c', 'sgconfig.yml', '--json=compact', 'cases'], work);
  let all;
  try { all = JSON.parse(out.stdout); } catch { unchecked.push(`ast-grep: ${out.stderr.slice(0, 400)}`); return; }
  for (const c of mine) {
    const found = [...new Set(all.filter((d) => path.resolve(work, d.file) === path.resolve(c.file)).map((d) => d.ruleId))];
    const wanted = c.hit ? [/\.sg-([a-z-]+)\d*\./.exec(c.name)[1]] : [];
    if (c.hit && found.some((f) => f !== wanted[0])) bad.push(`${c.tag}/${c.name}: also reported ${found}`);
    judge(c, found, wanted);
  }
}

async function servers() {
  const { runProbes } = await import(pathToFileURL(path.join(work, 'tests/probe.mjs')));
  const { probes } = await import(pathToFileURL(path.join(work, 'tests/blackbox.mjs')));
  const mine = cases.filter((c) => c.name.endsWith('.server.mjs'));
  let clean = []; // one run of the service with no fault stands for every clean case: they are the same call
  const once = mine.find((c) => !c.hit);
  const one = async (c) => {
    const target = await (await import(pathToFileURL(c.file))).default();
    const { findings, notRun } = await runProbes(probes, target);
    await target.close();
    for (const n of notRun) bad.push(`${c.tag}/${c.name}: ${n.tag} did not run: ${n.why}`);
    const found = [...new Set(findings.map((f) => `blackbox:${f.tag}`))];
    if (!c.hit) { clean = found; return; }
    const wanted = [`blackbox:${c.tag}`];
    if (found.some((f) => f !== wanted[0])) bad.push(`${c.tag}/${c.name}: another probe reports: ${found}`);
    judge(c, found, wanted);
  };
  const timed = (c) => c === once || c.tag === 'an-answer-does-not-say-who-has-an-account'; // a stopwatch wants quiet
  await Promise.all(mine.filter((c) => c.hit && !timed(c)).map(one));
  for (const c of mine) if (c === once || (c.hit && timed(c))) await one(c);
  for (const c of mine) if (!c.hit) judge(c, clean, []);
}

async function exports_() {
  const mine = cases.filter((c) => c.name.endsWith('.export.json'));
  if (mine.length === 0) return;
  const { review } = await import(pathToFileURL(path.join(work, 'tests/grants-check.mjs')));
  for (const c of mine) judge(c, [...new Set(review(JSON.parse(text(c)), Date.parse('2026-06-01')).map((f) => `grants-check:${f.tag}`))], [`grants-check:${c.tag}`]);
}

const at = Date.now();
rust();
if (typescript() || NAME === 'iam') await servers(); // the sample of http-api uses undici
else unchecked.push('the black-box suite needs the npm packages');
astGrep();
await exports_();

for (const [tag, , id] of table) if (unchecked.length === 0 && !seen.has(`${tag} ${id}`) && !seen.has(`* ${id}`)) bad.push(`controls.tsv: ${tag}: ${id} was never seen to report`);
const tags = [...new Set([...table.map((r) => r[0]), ...cases.map((c) => c.tag)])].sort();
for (const tag of tags) {
  const mine = cases.filter((c) => c.tag === tag);
  if (!mine.some((c) => c.hit) || !mine.some((c) => !c.hit)) bad.push(`${tag}: needs a hit and a clean`);
  if (!table.some((r) => r[0] === tag)) bad.push(`${tag}: has cases and no row`);
  const state = bad.some((b) => b.includes(tag)) ? 'FAIL' : unchecked.length > 0 ? 'UNCHECKED' : 'ok';
  console.log(`${state.padEnd(9)} ${tag} (${mine.length} cases)`);
}
for (const b of bad) console.log(`  ${b}`);
for (const u of unchecked) console.log(`  UNCHECKED ${u}`);
console.log(`${tags.length} tags, ${cases.length} cases, ${table.length} controls, ${Math.round((Date.now() - at) / 1000)} s: ${bad.length > 0 ? 'FAIL' : unchecked.length > 0 ? 'UNCHECKED' : 'PASS'}`);
process.exit(bad.length > 0 ? 1 : unchecked.length > 0 ? 2 : 0);
