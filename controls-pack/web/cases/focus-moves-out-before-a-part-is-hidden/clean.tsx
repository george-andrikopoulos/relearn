import { openLayer } from '../../lib/layer.ts';
export function open(layer: HTMLElement, button: HTMLElement): () => void { return openLayer(layer, button); }
export function icon(): Element { const star = document.createElement('span'); star.setAttribute('aria-hidden', 'true'); return star; }
export const Star = (): React.JSX.Element => <span aria-hidden="true">*</span>;
