import { safeUrl } from '../../lib/safe-url.ts';
export function a(row: HTMLElement, name: string): void {
  const cell = document.createElement('td');
  cell.textContent = name;
  row.append(cell);
}
export function b(given: string): void {
  const link = document.createElement('a');
  const url = safeUrl(given, document.baseURI);
  if (url !== undefined) link.href = url;
}
export const c = (name: string): unknown => <p>{name}</p>;
export const d = (id: string): unknown => <a href={`/orders/${encodeURIComponent(id)}`}>Order</a>;
