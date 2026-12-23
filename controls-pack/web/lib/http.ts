// [R:a-fetch-resolves-on-an-error-status] The one caller of `fetch`: it checks the status and has a time limit.
import { parseJson } from './json.ts';

export class HttpError extends Error {
  override readonly name = 'HttpError';
  readonly status: number;
  constructor(status: number, url: string) {
    super(`${String(status)} from ${url}`);
    this.status = status;
  }
}

export interface Ask extends Omit<RequestInit, 'signal'> {
  /** The caller's own way to give up. The time limit is always there as well. */
  readonly signal?: AbortSignal;
  readonly limitMs?: number;
}

/** A 2xx answer, or it throws: HttpError, TimeoutError, AbortError, or TypeError for the network. */
export async function ask(url: string | URL, { signal, limitMs = 10_000, ...init }: Ask = {}): Promise<Response> {
  // eslint-disable-next-line no-restricted-properties -- one of the two places that make a time limit
  const limit = AbortSignal.timeout(limitMs);
  // eslint-disable-next-line no-restricted-globals -- the one place
  const response = await fetch(url, { ...init, signal: signal === undefined ? limit : AbortSignal.any([signal, limit]) });
  if (!response.ok) throw new HttpError(response.status, String(url));
  return response;
}

/** The body as `unknown`: give it to a schema. */
export const askJson = async (url: string | URL, init?: Ask): Promise<unknown> => parseJson(await (await ask(url, init)).text());
