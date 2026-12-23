// [R:a-key-press-may-belong-to-the-input-method] `relearn/keys-through-own-key` asks for this around every handler.
interface KeyLike { readonly isComposing?: boolean; readonly keyCode: number; readonly nativeEvent?: { readonly isComposing: boolean } }

/** Calls `handler` only for keys that are not picking a word. Works for the DOM and for React's own event. */
export function ownKey<E extends KeyLike>(handler: (event: E) => void): (event: E) => void {
  return (event) => {
    // Safari sends the key after the composition has ended: only the 229 is left.
    if (event.isComposing === true || event.nativeEvent?.isComposing === true || event.keyCode === 229) return;
    handler(event);
  };
}
