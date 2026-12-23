// The part that both suites share: a raw request, a list of probes, and a verdict that is never green for a probe that did not run.
import http from 'node:http';
import https from 'node:https';

/** Sends exactly what it is given: a path as written, any Host, no cookies of its own, and follows nothing. */
export function send(base, method, path, { headers = {}, body, leaveAfter, timeout = 10_000 } = {}) {
  const to = new URL(base);
  const text = body === undefined || typeof body === 'string' || Buffer.isBuffer(body) ? body : JSON.stringify(body);
  const all = { ...(text === undefined ? {} : { 'content-type': 'application/json', 'content-length': Buffer.byteLength(text) }), ...headers };
  return new Promise((resolve, reject) => {
    const req = (to.protocol === 'https:' ? https : http).request({ host: to.hostname.replace(/^\[|\]$/g, ''), port: to.port, method, path, headers: all, agent: false }, (res) => {
      const parts = [];
      res.on('data', (d) => parts.push(d));
      const end = () => resolve({ status: res.statusCode, headers: res.headers, text: Buffer.concat(parts).toString('utf8'), json() { try { return JSON.parse(this.text); } catch { return undefined; } } });
      res.on('end', end);
      res.on('error', reject);
    });
    req.on('error', (e) => (leaveAfter === undefined ? reject(e) : resolve(undefined)));
    req.setTimeout(timeout, () => req.destroy(new Error(`no answer in ${timeout} ms`)));
    if (leaveAfter !== undefined) setTimeout(() => req.destroy(), leaveAfter);
    req.end(text);
  });
}

/**
 * Runs each probe against `target`. A probe is { tag, needs: [names in target], run(target, found) }.
 * Exit 0: every probe ran and found nothing. 1: a finding. 2: a probe could not run. `target.absent` names, with a
 * reason, what the service does not have: { redirect: 'no page takes a return address' }.
 */
export async function runProbes(probes, target) {
  const findings = [];
  const notRun = [];
  for (const p of probes) {
    const missing = p.needs.filter((n) => target[n] === undefined);
    if (missing.length > 0) {
      const without = missing.filter((n) => !target.absent?.[n]);
      if (without.length > 0) notRun.push({ tag: p.tag, why: `the target does not say: ${without.join(', ')}` });
      continue;
    }
    let ran = 0;
    try {
      ran = await p.run(target, (what) => findings.push({ tag: p.tag, what }));
    } catch (e) {
      notRun.push({ tag: p.tag, why: String(e) });
      continue;
    }
    if (!ran) notRun.push({ tag: p.tag, why: 'it sent nothing' });
  }
  return { findings, notRun };
}

export async function main(probes) {
  const { pathToFileURL } = await import('node:url');
  const { default: make } = await import(pathToFileURL(process.argv[2] ?? 'target.mjs'));
  const target = await make();
  const { findings, notRun } = await runProbes(probes, target);
  await target.close?.();
  for (const f of findings) console.log(`FOUND ${f.tag}: ${f.what}`);
  for (const n of notRun) console.log(`NOT RUN ${n.tag}: ${n.why}`);
  for (const [what, why] of Object.entries(target.absent ?? {})) console.log(`absent: ${what}: ${why}`);
  console.log(`${probes.length} probes, ${findings.length} findings, ${notRun.length} not run`);
  process.exit(findings.length > 0 ? 1 : notRun.length > 0 ? 2 : 0);
}
