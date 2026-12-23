// [R:a-page-states-what-it-may-load] Reads a Content-Security-Policy header and says what it still lets in.
// In a test: `assert.deepEqual(weaknesses(response.headers.get('content-security-policy')), [])`, for every kind of page.

/** @param {string | null | undefined} header */
export function weaknesses(header) {
  if (!header) return ['csp/no-policy'];
  const directives = new Map(header.split(';').map((d) => d.trim().split(/\s+/)).filter(([name]) => name).map(([name, ...sources]) => [name.toLowerCase(), sources]));
  const scripts = directives.get('script-src') ?? directives.get('default-src') ?? ['*'];
  const isStrict = scripts.some((s) => /^'(nonce-|sha\d+-|strict-dynamic)/.test(s));
  const found = [];
  if (scripts.includes("'unsafe-inline'") && !isStrict) found.push('csp/inline-script');
  if (scripts.includes("'unsafe-eval'")) found.push('csp/eval');
  if (!isStrict && scripts.some((s) => /^(\*|https?:|data:|blob:|https?:\/\/\*.*)$/.test(s))) found.push('csp/script-from-anywhere');
  const plugins = directives.get('object-src') ?? directives.get('default-src') ?? ['*'];
  if (plugins.join() !== "'none'" && plugins.join() !== "'self'") found.push('csp/object-src');
  // These three do not fall back to default-src.
  for (const name of ['base-uri', 'form-action', 'frame-ancestors']) if (!directives.has(name)) found.push(`csp/${name}`);
  // [R:text-never-becomes-html] The browser then refuses text at innerHTML and its like.
  if (!directives.get('require-trusted-types-for')?.includes("'script'")) found.push('csp/trusted-types');
  return found;
}
