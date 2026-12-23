const keys = new Map<string, () => void>();
const onKey = (e: { key: string }): void => { keys.get(e.key)?.(); };
export function wire(input: HTMLInputElement, send: () => void, signal: AbortSignal): void {
  input.addEventListener('keydown', (e) => { if (e.key === 'Enter') send(); }, { signal }); // want relearn/keys-through-own-key
  input.onkeyup = onKey; // want relearn/keys-through-own-key
  document.addEventListener('keydown', onKey, { signal }); // want relearn/keys-through-own-key
}
export const field = <input aria-label="Tag" onKeyDown={onKey} />; // want relearn/keys-through-own-key
export const props = { onKeyDown(e: { key: string }): void { onKey(e); } }; // want relearn/keys-through-own-key
