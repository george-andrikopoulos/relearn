// [R:test-the-javascript-you-ship] node tools/smoke-packed.mjs [DIR]: packs the package as a release does, installs it in
// an empty project, looks for every file it imports, and loads it with plain Node. 0 loads / 1 does not / 2 could not check.
import { execFileSync, spawnSync } from 'node:child_process';
import { existsSync, mkdtempSync, readFileSync, readdirSync, rmSync, writeFileSync } from 'node:fs';
import { isBuiltin } from 'node:module';
import { tmpdir } from 'node:os';
import path from 'node:path';
import ts from 'typescript';

const source = path.resolve(process.argv[2] ?? '.');
const pkg = JSON.parse(readFileSync(path.join(source, 'package.json'), 'utf8'));
const scratch = mkdtempSync(path.join(tmpdir(), 'smoke-'));
const npm = (args, cwd) => execFileSync('npm', args, { cwd, shell: process.platform === 'win32', encoding: 'utf8', stdio: ['ignore', 'pipe', 'pipe'] });
const findings = [];
/** Windows and macOS find `./Near.js` for `./near.js`; the server does not. */
const existsExactly = (file) => existsSync(file) && readdirSync(path.dirname(file)).includes(path.basename(file));
try {
  let installed;
  try {
    writeFileSync(path.join(scratch, 'package.json'), '{ "private": true, "type": "module" }');
    const tarball = npm(['pack', '--silent', '--ignore-scripts', '--pack-destination', JSON.stringify(scratch)], source).trim().split(/\s+/).at(-1);
    npm(['install', '--silent', '--ignore-scripts', '--no-audit', '--no-fund', `./${tarball}`], scratch);
    installed = path.join(scratch, 'node_modules', pkg.name);
  } catch (error) { console.error(String(error.stderr ?? error)); process.exitCode = 2; }
  if (installed) {
    const declared = { ...pkg.dependencies, ...pkg.peerDependencies, ...pkg.optionalDependencies, [pkg.name]: '*' };
    for (const e of readdirSync(installed, { recursive: true, withFileTypes: true })) {
      const file = path.join(e.parentPath, e.name);
      if (!e.isFile() || !/\.[cm]?js$/.test(e.name) || path.relative(installed, file).includes('node_modules')) continue;
      const where = path.relative(installed, file).replaceAll('\\', '/');
      const isModule = e.name.endsWith('.mjs') || (e.name.endsWith('.js') && pkg.type === 'module');
      for (const { fileName: name } of ts.preProcessFile(readFileSync(file, 'utf8'), true, true).importedFiles) {
        if (name.startsWith('.')) {
          const target = path.resolve(path.dirname(file), name);
          const tries = isModule ? [target] : [target, `${target}.js`, `${target}.json`, `${target}.cjs`, path.join(target, 'index.js')];
          if (!tries.some(existsExactly)) findings.push(`${where}: import-not-found ${name}`);
        } else if (!name.startsWith('#') && !isBuiltin(name) && !(name.split('/').slice(0, name.startsWith('@') ? 2 : 1).join('/') in declared)) findings.push(`${where}: undeclared-import ${name}`);
      }
    }
    const run = spawnSync(process.execPath, ['--input-type=module', '-e', `await import(${JSON.stringify(pkg.name)})`], { cwd: scratch, encoding: 'utf8' });
    if (run.status !== 0) findings.push(`${pkg.name}: does-not-load ${/code: '(\w+)'/.exec(run.stderr)?.[1] ?? 'exit ' + String(run.status)}`);
    for (const f of findings) console.log(f);
    console.log(findings.length === 0 ? 'the packed package loads' : `${findings.length} findings`);
    process.exitCode = findings.length === 0 ? 0 : 1;
  }
} finally { rmSync(scratch, { recursive: true, force: true }); }
