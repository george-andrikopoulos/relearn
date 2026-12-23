// [R:focus-moves-out-before-a-part-is-hidden] A dialog that cannot be a <dialog>: the page behind it goes away and comes back.
/* eslint-disable relearn/hidden-by-hand, no-param-reassign -- this file is the one door to them */

/** `firstStop` is not in the layer, is hidden, or cannot take the focus. */
export class FocusStayedOutside extends Error {
  override readonly name = 'FocusStayedOutside';
}

const open: HTMLElement[] = []; // the last one is on top
const held = new Set<HTMLElement>(); // what this file made inert, and nothing that was inert before

/** Everything on the page that is not `layer`, not around it, and not a message. */
function behind(layer: HTMLElement): Set<HTMLElement> {
  const found = new Set<HTMLElement>();
  for (let at: HTMLElement | null = layer; at !== null && at !== document.body; at = at.parentElement) {
    for (const e of at.parentElement?.children ?? []) {
      if (e !== at && e instanceof HTMLElement && !/^(SCRIPT|STYLE|TEMPLATE)$/.test(e.tagName) && !e.matches('[role=status], [role=alert], [role=log], [aria-live]')) found.add(e);
    }
  }
  return found;
}

/** Makes inert what is behind `top`, and gives the rest back. */
function settle(top: HTMLElement | undefined): void {
  const wanted = top === undefined ? new Set<HTMLElement>() : behind(top);
  for (const e of held) if (!wanted.has(e)) { held.delete(e); e.inert = false; }
  for (const e of wanted) if (!e.inert) { held.add(e); e.inert = true; }
}

/**
 * Shows `layer`, moves the focus to `firstStop` inside it, and then makes the rest of the page inert. The answer closes
 * it: call it on every way out; a second call does nothing. The page comes back with the last layer, in whatever order
 * they close, and a part that was inert before stays so.
 */
export function openLayer(layer: HTMLElement, firstStop: HTMLElement): () => void {
  const opener = document.activeElement;
  layer.hidden = false;
  for (const e of held) if (e.contains(layer)) { held.delete(e); e.inert = false; } // a layer over a layer
  firstStop.focus();
  if (!layer.contains(document.activeElement)) {
    layer.hidden = true;
    settle(open.at(-1));
    throw new FocusStayedOutside('is firstStop in the layer, focusable and visible?');
  }
  open.push(layer);
  settle(layer);
  return () => {
    const at = open.indexOf(layer);
    if (at === -1) return;
    open.splice(at, 1);
    settle(open.at(-1));
    if (opener instanceof HTMLElement) opener.focus(); // while another layer is open this does nothing
    layer.hidden = true;
  };
}
