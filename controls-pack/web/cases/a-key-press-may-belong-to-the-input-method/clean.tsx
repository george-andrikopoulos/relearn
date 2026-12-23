import { ownKey } from '../../lib/own-key.ts';
export function wire(input: HTMLInputElement, send: () => void, signal: AbortSignal): void {
  const onKey = ownKey((e: KeyboardEvent) => { if (e.key === 'Enter') send(); });
  input.addEventListener('keydown', onKey, { signal });
}
export const field = <input aria-label="Tag" onKeyDown={ownKey(() => { console.log('send'); })} />;
