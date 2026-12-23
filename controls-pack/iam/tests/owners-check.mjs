// [R:an-iam-change-is-reviewed-as-code] node owners-check.mjs [REPOSITORY]
// Every tracked file that grants something has an owner in CODEOWNERS, and so has CODEOWNERS itself. Turn on "require
// review from code owners" for the branch, or an owner is only a name.
// Exit 0: all owned. 1: a file without an owner. 2: no repository, or no file that grants anything.
import { spawnSync } from 'node:child_process';
import { existsSync, readFileSync } from 'node:fs';
import path from 'node:path';
import { pathToFileURL } from 'node:url';

const GRANTS = [
  [/\.tf(\.json)?$/, /"(aws_iam_|aws_ssoadmin_|aws_\w+_policy"|google_\w*iam_|google_service_account|azurerm_role_|azurerm_user_assigned_identity|azuread_\w*(role|app)|vault_policy|kubernetes_(cluster_)?role)/],
  [/\.(ya?ml|json|template)$/, /AWS::IAM::|["']?AssumeRolePolicyDocument|"Effect"\s*:\s*"Allow"|^\s*Effect:\s*Allow|^kind:\s*(Cluster)?Role(Binding)?\s*$/m],
  [/\.(ts|py|go|cs|java)$/, /\baws-cdk-lib\/aws-iam\b|\baws_cdk(\.| import )aws_iam|pulumi[/_]aws\W.*\biam\b|\bPolicyStatement\(/],
];
const PLACES = ['.github/CODEOWNERS', 'CODEOWNERS', 'docs/CODEOWNERS', '.gitlab/CODEOWNERS'];

export function review(root) {
  const git = (...args) => spawnSync('git', ['-C', root, '-c', 'core.quotePath=false', ...args], { encoding: 'utf8', maxBuffer: 1 << 28 });
  const listed = git('ls-files', '-z');
  if (listed.status !== 0) return null;
  const grants = listed.stdout.split('\0').filter((f) => GRANTS.some(([name, text]) => name.test(f) && existsSync(path.join(root, f)) && text.test(readFileSync(path.join(root, f), 'utf8'))));
  if (grants.length === 0) return null;
  const place = PLACES.find((p) => existsSync(path.join(root, p)));
  const say = (what) => ({ tag: 'an-iam-change-is-reviewed-as-code', what });
  if (!place) return [say(`${grants.length} files grant something, and there is no CODEOWNERS`)];
  const owned = new Map();
  for (const line of readFileSync(path.join(root, place), 'utf8').split(/\r?\n/)) {
    const [pattern, ...owners] = line.replace(/(^|\s)#.*$/, '').trim().split(/(?<!\\)\s+/);
    if (!pattern || /^\^?\[/.test(pattern)) continue; // a section of GitLab
    // git reads the same patterns as .gitignore, and the last line that fits a file decides.
    for (const f of git('ls-files', '-z', '-c', '-i', `--exclude=${pattern}`).stdout.split('\0').filter(Boolean)) owned.set(f, owners.length > 0);
  }
  return [...grants, place].filter((f) => !owned.get(f)).map((f) => say(`${f} has no owner in ${place}`));
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  const found = review(path.resolve(process.argv[2] ?? '.'));
  if (found === null) { console.error('owners-check: no git repository, or no file in it that grants anything'); process.exit(2); }
  for (const f of found) console.log(`FOUND ${f.tag}: ${f.what}`);
  process.exit(found.length > 0 ? 1 : 0);
}
