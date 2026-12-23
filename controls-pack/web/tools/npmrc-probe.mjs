// [R:an-install-runs-other-peoples-code] What strange code runs under a given .npmrc? Makes a package with an install
// script and a command, installs it in an empty project, calls it with npx, and says which of the two ran. No network.
import { spawnSync } from 'node:child_process';
import { existsSync, mkdirSync, mkdtempSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import path from 'node:path';

/** @param {string} npmrc the text of the file */
export function ranWith(npmrc) {
  const root = mkdtempSync(path.join(tmpdir(), 'npmrc-'));
  const npm = (command, cwd) => spawnSync(command, { cwd, shell: true, encoding: 'utf8', input: '', env: { ...process.env, npm_config_cache: path.join(root, 'cache'), CI: 'true' } });
  try {
    const [strange, project] = [path.join(root, 'strange'), path.join(root, 'project')];
    for (const d of [strange, project]) mkdirSync(d);
    const mark = (name) => `require('node:fs').writeFileSync(${JSON.stringify(path.join(root, name))}, '')`;
    writeFileSync(path.join(strange, 'package.json'), JSON.stringify({ name: 'strange', version: '1.0.0', bin: 'cli.js', scripts: { postinstall: 'node install.js' } }));
    writeFileSync(path.join(strange, 'install.js'), mark('install-script'));
    writeFileSync(path.join(strange, 'cli.js'), `#!/usr/bin/env node\n${mark('npx')}`);
    if (npm('npm pack --ignore-scripts', strange).status !== 0) throw new Error('npm pack does not work here');
    writeFileSync(path.join(project, 'package.json'), '{ "private": true }');
    writeFileSync(path.join(project, '.npmrc'), npmrc);
    // npx first: once the package is installed, npx has nothing to fetch.
    npm('npx --offline --package=../strange/strange-1.0.0.tgz strange', project);
    const added = npm('npm install --offline --no-audit --no-fund ../strange/strange-1.0.0.tgz', project);
    if (added.status !== 0) throw new Error(`npm install does not work here: ${added.stderr.slice(0, 300)}`);
    return ['install-script', 'npx'].filter((name) => existsSync(path.join(root, name)));
  } finally { rmSync(root, { recursive: true, force: true, maxRetries: 5 }); }
}
