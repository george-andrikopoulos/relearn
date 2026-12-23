// [R:an-install-runs-other-peoples-code] A gate: node tools/check-install.mjs [DIR]. 0 clean / 1 findings / 2 could not check.
import { existsSync, readFileSync, readdirSync } from 'node:fs';
import path from 'node:path';

const root = path.resolve(process.argv[2] ?? '.');
if (!existsSync(root)) { console.error('no such directory'); process.exit(2); }
const files = [];
(function walk(dir) {
  for (const e of readdirSync(dir, { withFileTypes: true })) {
    if (e.name === 'node_modules' || e.name === '.git') continue;
    const file = path.join(dir, e.name);
    if (e.isDirectory()) walk(file);
    else if (/^((Dockerfile|Containerfile).*|.*\.Dockerfile|\.gitlab-ci\.yml|package\.json)$/.test(e.name) || (/\.ya?ml$/.test(e.name) && /[\\/]\.(github|circleci|forgejo|gitea)[\\/]/.test(file))) files.push(file);
  }
})(root);

const START = String.raw`(?:^|[;&|"'\s])`;
const CHECKS = [
  ['ci-install', new RegExp(`${START}npm\\s+(install|i|add)(?![\\w-])(?!\\s+(-g|--global)\\b)`), 'npm ci: it installs exactly the lockfile'],
  ['ci-install', new RegExp(`${START}pnpm\\s+(install|i)(?![\\w-])(?!.*--frozen-lockfile)`), 'pnpm install --frozen-lockfile'],
  ['ci-install', new RegExp(`${START}yarn(\\s+install)?\\s*(?=["'\\s]*(#|$|&&|;))(?!.*(--immutable|--frozen-lockfile))`), 'yarn install --immutable'],
  ['npx-fetches', new RegExp(`${START}(npx|npm\\s+exec|pnpm\\s+dlx|yarn\\s+dlx)\\s(?!.*--no(-install)?\\b)`), 'npx --no-install: otherwise it fetches whatever has that name'],
];
let count = 0;
const say = (file, line, id, message) => { count += 1; console.log(`${path.relative(root, file).replaceAll('\\', '/')}:${line}: ${id} ${message}`); };
for (const file of files) {
  const isPackage = path.basename(file) === 'package.json';
  readFileSync(file, 'utf8').split(/\r?\n/).forEach((raw, i) => {
    const line = raw.replace(/(^|\s)#.*$/, '$1');
    for (const [id, pattern, message] of CHECKS) if (!(isPackage && id === 'ci-install') && pattern.test(line)) say(file, i + 1, id, message);
  });
}
const npmrc = path.join(root, '.npmrc');
if (existsSync(path.join(root, 'package.json'))) {
  const settings = existsSync(npmrc) ? readFileSync(npmrc, 'utf8') : '';
  if (!/^ignore-scripts\s*=\s*true\s*$/m.test(settings)) say(npmrc, 1, 'npmrc', 'ignore-scripts=true: every package in the tree runs its own install script otherwise');
  if (!/^yes\s*=\s*false\s*$/m.test(settings)) say(npmrc, 1, 'npmrc', 'yes=false: npx then refuses a package that is not installed');
}
console.log(`${files.length} files, ${count} findings`);
process.exit(count === 0 ? 0 : 1);
