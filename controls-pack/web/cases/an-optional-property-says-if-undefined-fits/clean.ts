export interface FetchOptions { timeout?: number | undefined; label?: string | undefined; onDone?: ((ok: boolean) => void) | undefined }
export function start({ timeout = 30, label = '' }: FetchOptions): string { return `${label}${timeout.toFixed(0)}`; }
declare const given: number | undefined;
export const caller: FetchOptions = { timeout: given };
/** A patch: missing means "leave it". */
export interface UserPatch { name?: string }
interface Inner { retries?: number }
export const kept = (o: Inner): Inner => ({ ...(o.retries !== undefined && { retries: o.retries }) });
