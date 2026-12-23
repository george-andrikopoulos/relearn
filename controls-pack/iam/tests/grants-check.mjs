// node grants-check.mjs export.json [YYYY-MM-DD]
// Reads who holds what, exported from the identity provider and the cloud, and reports what the four rules forbid.
//   people:      [{ id, left? }]
//   credentials: [{ id, kind, owner, purpose, created, expires, rotated, held_by: "human" | "workload", used_by: [names] }]
//   grants:      [{ id, principal, role, reason, until, last_used, privileged, break_glass, alerted }]
// Exit 0: nothing. 1: a finding. 2: the file is missing, empty or lacks a list. Dates are YYYY-MM-DD.
import { readFileSync } from 'node:fs';
import { pathToFileURL } from 'node:url';

const DAY = 86_400_000;
const LIMITS = { keyDays: 90, dormantDays: 90, elevationHours: 24 };
const isDate = (d) => typeof d === 'string' && !Number.isNaN(Date.parse(d));

export function review({ people, credentials, grants }, now) {
  const found = [];
  const say = (tag, id, what) => found.push({ tag, id, what });
  const here = new Map(people.map((p) => [p.id, !(isDate(p.left) && Date.parse(p.left) <= now)]));
  const days = (d) => (now - Date.parse(d)) / DAY;
  for (const c of credentials) {
    const tag = 'a-credential-expires-and-has-an-owner';
    if (!isDate(c.expires)) say(tag, c.id, 'has no end');
    else if (isDate(c.created) && (Date.parse(c.expires) - Date.parse(c.created)) / DAY > LIMITS.keyDays) say(tag, c.id, `lives longer than ${LIMITS.keyDays} days`);
    if (!c.owner) say(tag, c.id, 'has no owner');
    else if (!here.get(c.owner)) say(tag, c.id, 'is owned by somebody who is not here');
    if (!c.purpose) say(tag, c.id, 'does not say what it is for');
    if (!isDate(c.rotated)) say(tag, c.id, 'was never rotated, so nobody knows what breaks');
    const by = c.used_by ?? [];
    if (by.length > 1) say('a-principal-is-one-human-or-one-workload', c.id, `is used by ${by.length}`);
    if (c.held_by === 'workload' && by.some((b) => here.has(b))) say('a-principal-is-one-human-or-one-workload', c.id, 'belongs to a workload and is used by a person');
    if (c.held_by === 'human' && by.some((b) => !here.has(b))) say('a-principal-is-one-human-or-one-workload', c.id, 'belongs to a person and is used by a workload');
  }
  for (const g of grants) {
    const tag = 'a-grant-ends-when-its-reason-ends';
    if (!g.reason) say(tag, g.id, 'does not say why');
    if (here.get(g.principal) === false) say(tag, g.id, 'belongs to somebody who left');
    if (isDate(g.until) && Date.parse(g.until) <= now) say(tag, g.id, 'is over and still there');
    if (!g.break_glass && (!isDate(g.last_used) || days(g.last_used) > LIMITS.dormantDays)) say(tag, g.id, `was not used in ${LIMITS.dormantDays} days`);
    const standing = 'standing-privilege-is-elevation-that-expires';
    if (g.privileged && !g.break_glass && (!isDate(g.until) || (Date.parse(g.until) - now) / 3_600_000 > LIMITS.elevationHours)) say(standing, g.id, 'is privileged and does not end within a day');
    if (g.break_glass && !g.alerted) say(standing, g.id, 'is the emergency access, and no alarm watches it');
  }
  if (!grants.some((g) => g.break_glass)) say('standing-privilege-is-elevation-that-expires', '-', 'there is no emergency access');
  return found;
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  let all;
  try { all = JSON.parse(readFileSync(process.argv[2], 'utf8')); } catch { all = {}; }
  if (![all.people, all.credentials, all.grants].every((l) => Array.isArray(l) && l.length > 0)) { console.error('the export lacks people, credentials or grants'); process.exit(2); }
  const found = review(all, Date.parse(process.argv[3] ?? new Date().toISOString().slice(0, 10)));
  for (const f of found) console.log(`FOUND ${f.tag}: ${f.id} ${f.what}`);
  process.exit(found.length > 0 ? 1 : 0);
}
