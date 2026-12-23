// [R:each-export-names-its-types] [R:a-declaration-depends-on-what-it-names] node tools/check-types.mjs [DIR] [--lib esnext,dom]
// Packs the package as a release does and reads its declarations as a user's compiler does: every entry of `exports` under
// node16 and bundler (Are The Types Wrong, publint), every type they name, and `skipLibCheck: false` with only what
// package.json installs for the user. No network. `--lib dom` allows DOM types without a reference to them.
// 0 nothing found / 1 findings / 2 could not check.
import { execFileSync, execSync } from 'node:child_process';
import { existsSync, mkdirSync, mkdtempSync, readFileSync, readdirSync, realpathSync, rmSync, symlinkSync, writeFileSync } from 'node:fs';
import { isBuiltin } from 'node:module';
import { tmpdir } from 'node:os';
import path from 'node:path';
import { checkPackage, createPackageFromTarballData } from '@arethetypeswrong/core';
import { publint } from 'publint';
import ts from 'typescript';

const argv = process.argv.slice(2);
const at = argv.indexOf('--lib');
const libs = at === -1 ? ['esnext'] : argv.splice(at, 2)[1].split(',');
const source = path.resolve(argv[0] ?? '.');
const read = (file) => JSON.parse(readFileSync(file, 'utf8'));
const packageOf = (name) => name.split('/').slice(0, name.startsWith('@') ? 2 : 1).join('/');
const typesOf = (name) => `@types/${name.replace(/^@/, '').replace('/', '__')}`;
const findings = [];
const say = (where, id, text) => { findings.push(`${where}: ${id} ${text}`); };

/** The folder of an installed package, looked for as Node does it. */
function installed(name, from) {
  for (let d = from; ; d = path.dirname(d)) {
    const dir = path.join(d, 'node_modules', name);
    if (existsSync(path.join(dir, 'package.json'))) return realpathSync(dir);
    if (d === path.dirname(d)) return undefined;
  }
}
const hasTypes = (dir) => { const p = read(path.join(dir, 'package.json')); return Boolean(p.types ?? p.typings) || JSON.stringify(p.exports ?? '').includes('.d.') || existsSync(path.join(dir, 'index.d.ts')); };

async function exportsHaveTypes(pkg, tarball, unpacked) {
  const { types, problems = [] } = await checkPackage(createPackageFromTarballData(new Uint8Array(readFileSync(tarball))));
  if (!types) { say('package.json', 'no-types', 'no entry leads to a declaration file'); return; }
  for (const p of problems) {
    // The old resolver reads no `exports`, and a package that is ES modules only is a choice and not a lost type.
    if (p.resolutionKind === 'node10' || /^(CJSResolvesToESM|CJSOnlyExportsDefault)$/.test(p.kind) || (p.kind === 'NoResolution' && p.resolutionKind === 'node16-cjs')) continue;
    say('package.json', `attw:${p.kind}`, `${p.entrypoint ?? (p.fileName ?? p.typesFileName ?? '').replace(`/node_modules/${pkg.name}/`, '')}${p.resolutionKind ? ` under ${p.resolutionKind}` : p.moduleSpecifier ? ` imports ${p.moduleSpecifier}` : ''}`);
  }
  const { messages } = await publint({ pkgDir: unpacked, pack: false, level: 'warning' });
  for (const m of messages) if (/TYPES/.test(m.code)) say('package.json', `publint:${m.code}`, m.path.join('.'));
}

function declarationsNameWhatIsInstalled(pkg, unpacked, files) {
  const declared = { ...pkg.dependencies, ...pkg.peerDependencies, ...pkg.optionalDependencies };
  for (const file of files) {
    const where = path.relative(unpacked, file).replaceAll('\\', '/');
    const { importedFiles, typeReferenceDirectives, ambientExternalModules = [] } = ts.preProcessFile(readFileSync(file, 'utf8'), true, true);
    const names = [...importedFiles.map((f) => f.fileName), ...typeReferenceDirectives.map((f) => f.fileName)];
    for (const name of new Set(names)) {
      if (/^[.#/]/.test(name) || packageOf(name) === pkg.name || ambientExternalModules.includes(name)) continue;
      const of = isBuiltin(name) || name === 'node' ? 'node' : packageOf(name);
      const own = of === 'node' || !(of in declared) ? undefined : installed(of, source);
      if (typesOf(of) in declared || (own && hasTypes(own))) continue;
      if (of in declared && !own) { console.error(`${of} is not installed, so nobody knows if it has types: npm ci`); process.exitCode = 2; continue; }
      say(where, 'type-not-installed', `${name}: put ${own || of === 'node' ? typesOf(of) : `${of}, or ${typesOf(of)},`} in dependencies or peerDependencies`);
    }
  }
}

/** An empty project with the package and what it declares, and nothing of what this repository happens to have. */
function compilesForAUser(pkg, scratch, unpacked, files) {
  for (const name of Object.keys({ ...pkg.dependencies, ...pkg.peerDependencies, ...pkg.optionalDependencies })) {
    const dir = installed(name, source);
    const link = path.join(scratch, 'node_modules', name);
    if (!dir || existsSync(link)) continue;
    mkdirSync(path.dirname(link), { recursive: true });
    symlinkSync(dir, link, 'junction');
  }
  const types = typesOf('node') in { ...pkg.dependencies, ...pkg.peerDependencies } ? ['node'] : [];
  const options = { strict: true, skipLibCheck: false, noEmit: true, types, lib: libs.map((l) => `lib.${l}.d.ts`), target: ts.ScriptTarget.ESNext, module: ts.ModuleKind.NodeNext, moduleResolution: ts.ModuleResolutionKind.NodeNext };
  const seen = new Set();
  for (const d of ts.getPreEmitDiagnostics(ts.createProgram(files, options, ts.createCompilerHost({ ...options })))) {
    const file = d.file && path.relative(unpacked, d.file.fileName).replaceAll('\\', '/');
    if (!file || file.startsWith('..')) continue; // the declarations of another package are its own business
    const line = `${file}:${d.file.getLineAndCharacterOfPosition(d.start).line + 1}`;
    const text = ts.flattenDiagnosticMessageText(d.messageText, ' ').split('. ')[0];
    if (!seen.has(line + text)) say(line, `user-build:TS${d.code}`, text);
    seen.add(line + text);
  }
}

const scratch = realpathSync(mkdtempSync(path.join(tmpdir(), 'types-')));
try {
  const pkg = read(path.join(source, 'package.json'));
  const said = execSync(`npm pack --silent --ignore-scripts --pack-destination ${JSON.stringify(scratch)}`, { cwd: source, encoding: 'utf8', stdio: ['ignore', 'pipe', 'pipe'] });
  const tarball = path.join(scratch, said.trim().split(/\s+/).at(-1));
  const unpacked = path.join(scratch, 'node_modules', pkg.name);
  mkdirSync(unpacked, { recursive: true });
  execFileSync('tar', ['-xzf', path.basename(tarball), '--strip-components=1', '-C', path.relative(scratch, unpacked).replaceAll('\\', '/')], { cwd: scratch });
  const files = readdirSync(unpacked, { recursive: true, withFileTypes: true }).filter((e) => e.isFile() && /\.d\.[cm]?ts$/.test(e.name)).map((e) => path.join(e.parentPath, e.name));
  await exportsHaveTypes(pkg, tarball, unpacked);
  declarationsNameWhatIsInstalled(pkg, unpacked, files);
  compilesForAUser(pkg, scratch, unpacked, files);
  for (const f of findings) console.log(f);
  console.log(findings.length === 0 ? `${files.length} declaration files: a user can read them` : `${findings.length} findings`);
  process.exitCode ||= findings.length === 0 ? 0 : 1;
} catch (error) { console.error(String(error.stderr || error)); process.exitCode = 2; } finally { rmSync(scratch, { recursive: true, force: true, maxRetries: 5 }); }
