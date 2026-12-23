// [R:text-never-becomes-html] An address from outside, or nothing. `relearn/address-is-safe` asks for this type.
import type { Brand } from './brand.ts';

export type SafeUrl = Brand<string, 'SafeUrl'>;
const ALLOWED = new Set(['https:', 'http:', 'mailto:']);

/** `base` is where a relative address starts: `document.baseURI`, or your own origin on a server. */
export function safeUrl(text: string, base: string): SafeUrl | undefined {
  const url = URL.parse(text, base);
  // eslint-disable-next-line @typescript-eslint/no-unsafe-type-assertion -- the scheme was checked
  return url !== null && ALLOWED.has(url.protocol) ? (url.href as SafeUrl) : undefined;
}
