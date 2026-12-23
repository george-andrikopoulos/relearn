export interface FetchOptions { timeout?: number; label?: string | undefined } // want relearn/optional-takes-undefined
export type PanelProps = { open?: boolean }; // want relearn/optional-takes-undefined
export interface DialogProps { onClose?(): void } // want relearn/optional-takes-undefined
export function start(options: { retries?: number }): number { return options.retries ?? 3; } // want relearn/optional-takes-undefined

interface Settled { timeout: number; label: string }
const DEFAULTS: Settled = { timeout: 30, label: '' };
interface Given { timeout?: number | undefined }
export const settle = (given: Given): object => ({ ...DEFAULTS, ...given }); // want relearn/defaults-by-spread
declare const given: number | undefined;
export const caller: FetchOptions = { timeout: given }; // want TS2375
